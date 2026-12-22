#!/bin/bash
# launchd 換版／退回步驟：preview.25 -> preview.27 (68167a1f)
# 說明與每步的原始碼出處：同資料夾 launchd-換版退回步驟-68167a1f.md
# 一次只跑一步：  bash 本檔 <步驟>
#   演練（測試機）：check install25 backup-projects stop backup swap start verify-run rollback verify-run25 uninstall-list uninstall
#   真換版：        check backup-projects stop backup swap start verify-run   （要退回時：rollback，再 verify-run25）
#   中途壞掉：      recover（和 rollback 同一段，容許半套狀態）
# 任何一個條件不對：印 STOP 原因、回傳 9。做完以前不要登出、不要重開機。
# 只用 macOS 內建 bash 3.2 有的寫法。
set -u
umask 077

# ===================== 只有這一段在兩台機器上不同 =====================
MODE="${MODE:-}"                         # rehearsal 或 real
EXPECT_MACHINE_ID="${EXPECT_MACHINE_ID:-}" # 目標機器的 IOPlatformUUID
V25_SHA="${V25_SHA:-}"                   # 要換掉的那台裝著的 25 aibd 的 sha256
V25_CAPTURE_SHA="${V25_CAPTURE_SHA:-}"   # 同一台旁邊的 aib-capture 的 sha256
V25_SRC_DIR="${V25_SRC_DIR:-}"           # 只有演練用：從要換掉的那台複製來的 25 aibd + aib-capture 放的資料夾
V27_DIR="${V27_DIR:-}"                   # 27 的 aibd + aib-capture 放的資料夾
V27_SHA="${V27_SHA:-}"
V27_CAPTURE_SHA="${V27_CAPTURE_SHA:-}"
NO_PAIR_KEY="${NO_PAIR_KEY:-}"           # 演練填 1（測試機不做配對鑰匙）；真換版留空
BACKUP_ROOT="${BACKUP_ROOT:-$HOME/aib-swap-backup}"
# 租約（只在演練有效）：先看 AIB_SWAP_LEASE_RUN_ID，沒有再看 LEASE_RUN_ID；兩個都有但不同就停
# =====================================================================

LABEL="app.ez2.aibd"                                        # install.rs:22
PLIST="$HOME/Library/LaunchAgents/$LABEL.plist"             # install.rs:900、:907
DATA="$HOME/Library/Application Support/app.Ez2.AIB"        # platform/mod.rs:161
OLDHOME="$HOME/.ez2-aib"
OLDHOME_STRICT="state/accounts state/aib-plugin identity plugins"   # 備份嚴格比對、restore-data 只放回這四處
LEASE_REL="state/host-lease.json"
CLAUDE_PROJ="$HOME/.claude/projects"
DEF_DIR="$HOME/.local/bin"                                  # install.rs:904
LOGF="$HOME/Library/Logs/ez2-aibd.log"                      # install.rs:909
APPS="$HOME/Applications/AIB.app"                           # macapp.rs:20
PARENTS="$DEF_DIR $HOME/.local $HOME/Library/LaunchAgents $HOME/Library/Logs $HOME/Applications"   # 由內往外
RECORD="$DATA/install/record.json"                          # install.rs:26-27、:924
SHA_CMD="${SHA_CMD:-shasum -a 256}"
CUR="$BACKUP_ROOT/current"
VARS="MODE EXPECT_MACHINE_ID V25_SHA V25_CAPTURE_SHA V25_SRC_DIR V27_DIR V27_SHA V27_CAPTURE_SHA NO_PAIR_KEY"
RUN=""

ok()   { echo "OK $*"; }
warn() { echo "WARN $*"; }
sha()  { $SHA_CMD "$1" 2>/dev/null | awk '{print $1}'; }
aibd_env() { env -u AIBD_PREVIEW -u AIBD_DATA_DIR "$@"; }   # main.rs:211、install.rs:285
rec_field() { [ -f "$RECORD" ] && grep -o "\"$1\": *\"[^\"]*\"" "$RECORD" | head -1 | sed 's/.*: *"\(.*\)"/\1/'; }
exe_now() { local e; e=$(rec_field exe); [ -n "$e" ] && echo "$e" || echo "$DEF_DIR/aibd"; }
status_json() { aibd_env "$1" status --json 2>/dev/null; }
aib_running() {
  local e; e=$(exe_now)
  [ -x "$e" ] || { [ -n "$RUN" ] && e="$RUN/backup/bin/aibd"; }
  [ -x "$e" ] && status_json "$e" | grep -q '"running":true'
}
die() {
  echo "STOP $*"
  if [ -n "$RUN" ] && [ -f "$RUN/.done-stop" ] && ! aib_running; then
    echo "aib 現在是關的；要開回原本的版本，請照單子貼「退回」那一行。"
  fi
  exit 9
}

get_run() {  # 在主殼層取值並檢查（不放在 $(...) 裡，die 才停得了）
  [ -f "$CUR" ] || die "沒有這次的執行資料夾（先跑 check）"
  RUN=$(cat "$CUR")
  [ -n "$RUN" ] && [ -d "$RUN" ] || { RUN=""; die "執行資料夾不在"; }
  case "$RUN" in "$BACKUP_ROOT"/run-*) ;; *) RUN=""; die "執行資料夾不在 $BACKUP_ROOT 底下";; esac
}
load_vars() {  # check 存下的變數：視窗關掉、重開機後也能用；畫面上給的值優先
  local k v l
  [ -f "$RUN/vars.txt" ] || return 0
  while IFS= read -r l || [ -n "$l" ]; do
    k=${l%%=*}; v=${l#*=}
    case " $VARS " in *" $k "*) [ -n "${!k}" ] || printf -v "$k" '%s' "$v" ;; esac
  done < "$RUN/vars.txt"
}
need() { [ -n "$RUN" ] || get_run; [ -f "$RUN/.done-$1" ] || die "上一步 $1 還沒做完"; }
mark() { [ -n "$RUN" ] || get_run; date -u +%Y-%m-%dT%H:%M:%SZ > "$RUN/.done-$1" || die "寫不了 $RUN/.done-$1"; }

manifest() {  # 每個檔一行：路徑 大小 sha256；連結記指向；插座等特殊檔不算
  local root="$1"
  if [ ! -e "$root" ] && [ ! -L "$root" ]; then echo "ABSENT"; return; fi
  if [ -f "$root" ]; then echo ". $(wc -c <"$root" | tr -d ' ') $(sha "$root")"; return; fi
  (cd "$root" && find . \( -type f -o -type l \) -print | LC_ALL=C sort | while IFS= read -r f; do
    if [ -L "$f" ]; then echo "$f -> $(readlink "$f")"; else echo "$f $(wc -c <"$f" | tr -d ' ') $(sha "$f")"; fi
  done)
}
copy_tree() {  # 來源 目的：夾用 tar 搬（不帶插座等特殊檔），檔用 cp -p；來源不在就寫 .ABSENT
  local src="$1" dst="$2"
  mkdir -p "$(dirname "$dst")" || return 1
  if [ ! -e "$src" ] && [ ! -L "$src" ]; then : > "$dst.ABSENT"; return 0; fi
  if [ -d "$src" ] && [ ! -L "$src" ]; then
    mkdir -p "$dst" || return 1
    ( set -o pipefail; cd "$src" && find . ! -type s -print0 | tar --null --no-recursion -T - -cf - ) | ( cd "$dst" && tar -xpf - ) || return 1
  else
    cp -pP "$src" "$dst" || return 1
  fi
}
dir_private() {  # 夾是自己的、別人不能寫（install.rs:1789-1796 的 aib-capture 會照這個拒放）
  local d="$1"
  [ -d "$d" ] && [ ! -L "$d" ] || return 1
  [ -O "$d" ] || return 1
  [ -z "$(find "$d" -maxdepth 0 \( -perm -020 -o -perm -002 \) -print)" ]
}

# 誰在用：只看程式名字，和直譯器後面第一個刀檔、測試檔的路徑，不比整行字
in_use() {
  ps -axo pid=,comm= 2>/dev/null | awk '{p=$1;c=$0;sub(/^ *[0-9]+ +/,"",c);n=split(c,a,"/");if(a[n]~/^(cargo|cargo-clippy|cargo-nextest|clippy-driver|rustc|rustdoc|aib-knife|aib-xtask|aib-lease|aib-accept.*|knife-watch|chromedriver)$/||c~/\/target\/.*\/deps\/[A-Za-z0-9_-]+-[0-9a-f]+$/)print "  "p" "a[n]}'
  ps -axo pid=,args= 2>/dev/null | awk '{p=$1;$1="";sub(/^ +/,"");if($0~/^[^ ]*(python3|bash|sh)( -I| -u)? [^ ]*(scripts\/knife\.py|knives-[^ \/]*\.sh|aib27-suite[^ ]*\/suite\.sh __run|aib27-release[^ ]*\/release\.sh __run|aib27-night[^ ]*\/night\.sh __run)/)print "  "p" "substr($0,1,90)}'
}

lease_names_ok() {  # 在主殼層核：兩個名字都有但不同就停
  if [ -n "${AIB_SWAP_LEASE_RUN_ID:-}" ] && [ -n "${LEASE_RUN_ID:-}" ] && [ "$AIB_SWAP_LEASE_RUN_ID" != "$LEASE_RUN_ID" ]; then die "AIB_SWAP_LEASE_RUN_ID 和 LEASE_RUN_ID 不同"; fi
}
lease_id() { local a="${AIB_SWAP_LEASE_RUN_ID:-}"; echo "${a:-${LEASE_RUN_ID:-}}"; }  # 演練才有效
lease_owner_id() { grep -o '"run_id": *"[^"]*"' "$1" 2>/dev/null | head -1 | sed 's/.*: *"\(.*\)"/\1/'; }
lease_ok() {  # 租約：帶了編號，檔要在而且是自己的；沒帶，檔在就是有人占
  local id f="$OLDHOME/$LEASE_REL"; id=$(lease_id)
  if [ -n "$id" ]; then
    [ -f "$f" ] || die "帶了租約編號，但 $f 不在"
    [ "$(lease_owner_id "$f")" = "$id" ] || die "租約不是這次的（$f）"
  else
    [ ! -e "$f" ] || die "有人占著租約（$f）"
  fi
}
oldhome_lease_only() {  # 演練機的 ~/.ez2-aib 只准有租約留下的這幾樣
  local d="$OLDHOME" p
  [ -d "$d" ] && [ ! -L "$d" ] && [ -O "$d" ] || die "$d 不是自己的一般夾"
  while IFS= read -r p; do
    case "$p" in
      "$d/state") [ -d "$p" ] && [ ! -L "$p" ] || die "$p 不是一般夾" ;;
      "$d/$LEASE_REL.lock") [ -f "$p" ] && [ ! -L "$p" ] && [ ! -s "$p" ] || die "$p 不是空的一般檔" ;;
      "$d/$LEASE_REL.log") [ -f "$p" ] && [ ! -L "$p" ] || die "$p 不是一般檔" ;;
      "$d/$LEASE_REL") [ -n "$(lease_id)" ] && [ -f "$p" ] && [ ! -L "$p" ] || die "有人占著租約（$p）" ;;
      *) die "測試機的 $d 裡有不認得的：$p（演練機必須沒裝過 aib、沒有使用者的資料）" ;;
    esac
  done < <(find "$d" -mindepth 1 -print)
  lease_ok
}

# 救援的路（rollback、recover、restore-data、start、verify-run、verify-run25）只核這些
guard_base() {
  case "$MODE" in rehearsal|real) ;; *) die "MODE 要填 rehearsal 或 real";; esac
  [ "$(uname -s)" = "Darwin" ] || die "不是 macOS"
  [ "$(id -u)" != "0" ] || die "不要用 sudo（install.rs:1113 aibd 是使用者自己的 launchd 服務）"
  [ -n "$EXPECT_MACHINE_ID" ] || die "EXPECT_MACHINE_ID 沒填"
  local mid
  mid=$(ioreg -rd1 -c IOPlatformExpertDevice 2>/dev/null | awk -F'"' '/IOPlatformUUID/{print $4}')
  [ "$mid" = "$EXPECT_MACHINE_ID" ] || die "不是目標機器（看到 ${mid:-空}）"
  for v in V25_SHA V25_CAPTURE_SHA; do [ -n "${!v}" ] || die "$v 沒填"; done
  lease_names_ok
  if [ "$MODE" = real ] && [ -n "${AIB_SWAP_LEASE_RUN_ID:-}${LEASE_RUN_ID:-}" ]; then die "真換版不用租約編號"; fi
}
guard_rescue() {
  guard_base
  local k; k=$(in_use)
  [ -z "$k" ] || warn "有刀、測試或編譯在跑（救援照做，不擋）：$k"
}
# 往前走的路（check 到 swap、演練的拆除）：另外要 27 的兩支在、沒有刀或編譯在跑
guard_common() {
  guard_base
  for v in V27_DIR V27_SHA V27_CAPTURE_SHA; do [ -n "${!v}" ] || die "$v 沒填"; done
  [ "$(sha "$V27_DIR/aibd")" = "$V27_SHA" ] || die "27 的 aibd 雜湊不對"
  [ "$(sha "$V27_DIR/aib-capture")" = "$V27_CAPTURE_SHA" ] || die "27 的 aib-capture 雜湊不對"
  local k; k=$(in_use)
  [ -z "$k" ] || die "有刀、測試或編譯在跑：$k"
}

no_seats_running() {  # ctl.rs:4318-4331 在跑／排隊中／停不確定（寫死的中文）
  local exe="$1" rows pid kids
  rows=$(aibd_env "$exe" ctl seats 2>&1) || die "讀不到席位清單：$rows"
  echo "$rows" | grep -E "在跑|排隊中|停不確定" && die "還有席在跑或沒停乾淨"
  pid=$(status_json "$exe" | grep -o '"launchd_pid":[0-9]*' | cut -d: -f2)
  if [ -n "$pid" ]; then
    kids=$(pgrep -P "$pid" 2>/dev/null || true)
    [ -z "$kids" ] || die "aibd 底下還有子程式：$kids（先停下來問）"
  fi
  ok "沒有席在跑"
}

pair_key_probe() {  # 不動任何東西，先試配對鑰匙（install.rs:1503-1527 在 :1611-1627 之前）
  # 裝著的是別的版本，27 的 install 檢查完鑰匙後會在「is another build」那裡停下，什麼都沒寫
  local out rc
  out=$(aibd_env "$V27_DIR/aibd" install --no-start ${NO_PAIR_KEY:+--no-pair-key} 2>&1); rc=$?
  case "$out" in
    *"pairing key:"*) echo "$out"; die "配對鑰匙檢查沒過（還沒停、沒換任何東西）" ;;
    *"is another build"*) [ $rc = 3 ] || die "試配對鑰匙時 rc=$rc：$out"; ok "配對鑰匙檢查過了（只試，沒裝）" ;;
    *) echo "$out"; die "試配對鑰匙時看到沒想到的結果 rc=$rc" ;;
  esac
}

measure() {  # 大小、檔數、插座、讀不到的檔：在停 aibd 以前先量
  local need_k free_k n bad
  need_k=$(du -sk "$OLDHOME" "$DATA" 2>/dev/null | awk '{s+=$1} END{print s+0}')
  free_k=$(df -k "$BACKUP_ROOT" 2>/dev/null | awk 'NR==2{print $4}')
  [ -n "$free_k" ] || free_k=$(df -k "$HOME" | awk 'NR==2{print $4}')
  n=$(find "$OLDHOME" "$DATA" -type f 2>/dev/null | wc -l | tr -d ' ')
  echo "兩個資料夾共 ${need_k} KB、${n} 個檔；可用 ${free_k} KB"
  [ "$free_k" -gt $((need_k * 2)) ] || die "空間不到要備份的兩倍"
  bad=$(find "$OLDHOME" "$DATA" -type s 2>/dev/null | grep -v "^$DATA/run/" | head -20)
  [ -z "$bad" ] || die "有插座檔（備份不會帶）：$bad"
  bad=$(find "$OLDHOME" "$DATA" \( -type f -o -type d \) ! -user "$(id -u)" 2>/dev/null | head -20)
  [ -z "$bad" ] || die "有不是自己的檔或夾：$bad"
  bad=$(find "$OLDHOME" "$DATA" -type f ! -perm -u+r 2>/dev/null | head -20)
  [ -z "$bad" ] || die "有讀不到的檔：$bad"
}

step_check() {
  guard_common
  local stamp run exe p
  stamp=$(date +%Y%m%d-%H%M%S)
  if [ "$MODE" = rehearsal ]; then
    [ -n "$V25_SRC_DIR" ] || die "演練要 V25_SRC_DIR"
    [ "$(sha "$V25_SRC_DIR/aibd")" = "$V25_SHA" ] || die "25 的 aibd 和要換掉的那台裝著的雜湊不同"
    [ "$(sha "$V25_SRC_DIR/aib-capture")" = "$V25_CAPTURE_SHA" ] || die "25 的 aib-capture 雜湊不同"
    [ "$NO_PAIR_KEY" = 1 ] || die "演練要 NO_PAIR_KEY=1"
    for p in "$PLIST" "$DATA" "$DEF_DIR/aibd" "$DEF_DIR/aib-capture" "$DEF_DIR/aib" "$APPS"; do
      [ ! -e "$p" ] || die "測試機上已經有 $p（演練機必須沒裝過 aib、沒有使用者的資料）"
    done
    if [ -e "$OLDHOME" ] || [ -L "$OLDHOME" ]; then oldhome_lease_only; else lease_ok; fi
    launchctl print "gui/$(id -u)/$LABEL" >/dev/null 2>&1 && die "launchd 裡已經有 $LABEL"
    if [ -e "$DEF_DIR" ]; then dir_private "$DEF_DIR" || die "$DEF_DIR 不是自己的、或別人也能寫"; fi
  else
    [ -z "$V25_SRC_DIR" ] || die "真換版不用 V25_SRC_DIR"
    [ -z "$NO_PAIR_KEY" ] || die "真換版 NO_PAIR_KEY 要留空"
    [ -f "$RECORD" ] || die "沒有安裝紀錄 $RECORD"
    exe=$(exe_now)
    [ "$exe" = "$DEF_DIR/aibd" ] || die "安裝紀錄的程式位置是 $exe，不是 $DEF_DIR/aibd（27 只會裝到那裡）"
    [ "$(rec_field build_sha256)" = "$V25_SHA" ] || die "安裝紀錄的雜湊不是 25"
    [ "$(sha "$exe")" = "$V25_SHA" ] || die "裝著的 $exe 不是 25"
    [ "$(sha "$DEF_DIR/aib-capture")" = "$V25_CAPTURE_SHA" ] || die "裝著的 aib-capture 不是 25 那顆"
    dir_private "$DEF_DIR" || die "$DEF_DIR 不是自己的、或別人也能寫（aib-capture 會放不進去）"
    no_seats_running "$exe"
    measure
    pair_key_probe
  fi
  mkdir -p "$BACKUP_ROOT" || die "建不了 $BACKUP_ROOT"
  run="$BACKUP_ROOT/run-$stamp"
  [ ! -e "$run" ] || die "$run 已經在"
  mkdir -p "$run" || die "建不了 $run"
  chmod 700 "$BACKUP_ROOT" "$run"
  RUN="$run"
  for p in "$PLIST" "$DATA" "$OLDHOME" "$DEF_DIR/aibd" "$DEF_DIR/aib-capture" "$DEF_DIR/aib" "$APPS" "$LOGF" "$CLAUDE_PROJ" $PARENTS; do
    if [ -e "$p" ] || [ -L "$p" ]; then echo "$p"; fi
  done > "$run/preexisting.txt" || die "寫不了 preexisting.txt"
  if [ "$MODE" = rehearsal ] && [ -d "$OLDHOME" ]; then
    find "$OLDHOME" -mindepth 1 -print | LC_ALL=C sort > "$run/preexisting-oldhome.txt" || die "寫不了 preexisting-oldhome.txt"
    while IFS= read -r p; do
      if [ -f "$p" ] && [ ! -L "$p" ]; then printf '%s  %s\n' "$(sha "$p")" "$p"; fi
    done < "$run/preexisting-oldhome.txt" > "$run/preexisting-oldhome.sha"
    copy_tree "$OLDHOME" "$run/oldhome-before" || die "複製不了原本的 $OLDHOME"
  fi
  for k in $VARS; do printf '%s=%s\n' "$k" "${!k}"; done > "$run/vars.txt" || die "寫不了 vars.txt"
  cp -p "$0" "$run/" 2>/dev/null || warn "沒能把步驟程式抄進 $run"
  echo "$MODE" > "$run/mode" || die "寫不了 mode"
  echo "$run" > "$CUR" || die "寫不了 $CUR"
  mark check
  echo "做完以前不要登出、不要重開機。"
  ok "check 通過，執行資料夾 $run"
}

step_install25() {  # 只有演練
  guard_common; [ "$MODE" = rehearsal ] || die "install25 只在演練"; need check
  local out rc
  out=$(aibd_env "$V25_SRC_DIR/aibd" install --no-pair-key 2>&1); rc=$?
  echo "$out"
  [ $rc = 0 ] || die "25 安裝失敗 rc=$rc"
  echo "$out" | grep -q "^COPIED $DEF_DIR/aibd" || die "沒看到 COPIED"
  echo "$out" | grep -q "^CAPTURE $DEF_DIR/aib-capture" || die "沒看到 CAPTURE"
  echo "$out" | grep -q "^STARTED instance " || die "沒看到 STARTED"
  dir_private "$DEF_DIR" || die "$DEF_DIR 不是自己的、或別人也能寫"
  mark install25
  ok "25 已裝好並在跑"
}

# ~/.claude/projects：換版和退回都不碰它，只是保險。aibd 不用停，stop 之前先複製。
step_backup_projects() {
  guard_common
  if [ "$MODE" = rehearsal ]; then need install25; else need check; fi
  local p="$RUN/projects" need_k free_k diffs
  [ ! -e "$p" ] || die "$p 已經有東西，不覆寫"
  mkdir -p "$p"
  if [ ! -e "$CLAUDE_PROJ" ]; then : > "$p/claude-projects.ABSENT"; mark backup-projects; ok "沒有 $CLAUDE_PROJ"; return; fi
  need_k=$(du -sk "$CLAUDE_PROJ" 2>/dev/null | awk '{print $1+0}')
  free_k=$(df -k "$BACKUP_ROOT" | awk 'NR==2{print $4}')
  echo "$CLAUDE_PROJ 有 ${need_k} KB，剩 ${free_k} KB"
  if [ "$free_k" -le $((need_k * 2)) ]; then
    warn "空間不到兩倍，只記清單和大小"; manifest "$CLAUDE_PROJ" > "$p/claude-projects.list"
  else
    copy_tree "$CLAUDE_PROJ" "$p/claude-projects" || warn "複製 $CLAUDE_PROJ 有錯（不擋）"
    diffs=$(diff <(manifest "$CLAUDE_PROJ") <(manifest "$p/claude-projects") | grep "^[<>]" | head -50)
    [ -z "$diffs" ] || { warn "讀回和原本不同的檔（有程式在寫，不擋）："; echo "$diffs"; }
  fi
  chmod -R go-rwx "$p"
  mark backup-projects
  ok "$CLAUDE_PROJ 已備份到 $p"
}

step_stop() {
  guard_common
  need backup-projects
  local exe out rc j
  exe=$(exe_now)
  [ "$(sha "$exe")" = "$V25_SHA" ] || die "裝著的不是 25"
  no_seats_running "$exe"
  echo "做完以前不要登出、不要重開機（登入時 aib 會自己開起來）。"
  out=$(aibd_env "$exe" stop 2>&1); rc=$?          # install.rs:1292-1303、unload :1151-1193
  echo "$out"
  [ $rc = 0 ] || die "aibd stop rc=$rc（4=還握著鎖，3=被拒）"
  echo "$out" | grep -q "^STOPPED" || die "沒看到 STOPPED"
  mark stop
  j=$(status_json "$exe")
  echo "$j" | grep -q '"running":false' || die "鎖還被握著：$j"
  echo "$j" | grep -q '"launchd":"not-loaded"' || die "launchd 還載著：$j"
  ok "aibd 已停，launchd 已卸下"
}

step_backup() {
  guard_common; need stop
  local run exe b j pair src dst bad=0 sub diffs
  run=$RUN; exe=$(exe_now); b="$run/backup"
  [ ! -e "$b" ] || die "$b 已經有東西，不覆寫"
  j=$(status_json "$exe"); echo "$j" | grep -q '"running":false' || die "aibd 又在跑了"
  measure
  copy_tree "$OLDHOME" "$b/ez2-aib" || die "複製 $OLDHOME 失敗"
  copy_tree "$DATA" "$b/app.Ez2.AIB" || die "複製 $DATA 失敗"
  copy_tree "$PLIST" "$b/LaunchAgents/$LABEL.plist" || die "複製 plist 失敗"
  copy_tree "$exe" "$b/bin/aibd" || die "複製 aibd 失敗"
  copy_tree "$(dirname "$exe")/aib-capture" "$b/bin/aib-capture" || die "複製 aib-capture 失敗"
  copy_tree "$(dirname "$exe")/aib" "$b/bin/aib" || die "複製 aib 失敗"
  copy_tree "$APPS" "$b/Applications/AIB.app" || die "複製 AIB.app 失敗"
  # 讀回比對：資料夾、plist、程式嚴格；~/.ez2-aib 只有四處嚴格，其他不同只列出
  for pair in "$DATA|$b/app.Ez2.AIB" "$PLIST|$b/LaunchAgents/$LABEL.plist" \
              "$exe|$b/bin/aibd" "$(dirname "$exe")/aib-capture|$b/bin/aib-capture" "$APPS|$b/Applications/AIB.app" \
              "$(dirname "$exe")/aib|$b/bin/aib"; do
    src=${pair%%|*}; dst=${pair#*|}
    if [ ! -e "$src" ]; then [ -e "$dst.ABSENT" ] || { bad=1; echo "DIFF $src"; }; continue; fi
    [ "$(manifest "$src")" = "$(manifest "$dst")" ] || { bad=1; echo "DIFF $src"; }
  done
  for sub in $OLDHOME_STRICT; do
    [ "$(manifest "$OLDHOME/$sub")" = "$(manifest "$b/ez2-aib/$sub")" ] || { bad=1; echo "DIFF $OLDHOME/$sub"; }
  done
  [ $bad = 0 ] || die "備份讀回和原本不同"
  diffs=$(diff <(manifest "$OLDHOME") <(manifest "$b/ez2-aib") | grep "^[<>]" | head -50)
  [ -z "$diffs" ] || { warn "$OLDHOME 其他地方讀回不同（有程式在寫，不擋）："; echo "$diffs"; }
  [ "$(sha "$b/bin/aibd")" = "$V25_SHA" ] || die "備份裡的 aibd 不是 25"
  manifest "$b/app.Ez2.AIB" > "$run/manifest-data.txt"
  manifest "$b/ez2-aib" > "$run/manifest-ez2-aib.txt"
  chmod -R go-rwx "$run"
  mark backup
  ok "兩個資料夾、plist、程式都已備份並讀回比對相同：$b"
}

step_swap() {
  guard_common; need backup
  local run exe out rc j
  run=$RUN; exe=$(exe_now)
  [ "$exe" = "$DEF_DIR/aibd" ] || die "安裝紀錄的程式位置是 $exe，不是 $DEF_DIR/aibd"
  j=$(status_json "$exe"); echo "$j" | grep -q '"running":false' || die "aibd 又在跑了"
  [ "$(sha "$exe")" = "$V25_SHA" ] || die "要移開的不是 25"
  dir_private "$DEF_DIR" || die "$DEF_DIR 不是自己的、或別人也能寫"
  pair_key_probe
  mkdir -p "$run/moved"
  mv "$exe" "$run/moved/aibd-25" || die "移不開 $exe"      # install.rs:1611-1627：同路徑放著別的版本會被拒，所以先移開
  out=$(aibd_env "$V27_DIR/aibd" install --no-start ${NO_PAIR_KEY:+--no-pair-key} 2>&1); rc=$?
  echo "$out"
  [ $rc = 0 ] || die "27 安裝失敗 rc=$rc"
  for want in "^COPIED $exe" "^CAPTURE $DEF_DIR/aib-capture" "^PLIST $PLIST" "^RECORD " "^NOT-STARTED"; do
    echo "$out" | grep -q "$want" || die "沒看到 $want"
  done
  [ "$(sha "$exe")" = "$V27_SHA" ] || die "放進去的不是 27"
  [ "$(rec_field build_sha256)" = "$V27_SHA" ] || die "安裝紀錄沒寫成 27"
  mark swap
  ok "已換成 27（還沒開）"
}

step_start() {
  guard_rescue; need swap
  local exe out rc; exe=$(exe_now)
  [ -n "$V27_SHA" ] || die "V27_SHA 沒填"
  [ "$(sha "$exe")" = "$V27_SHA" ] || die "裝著的不是 27"
  out=$(aibd_env "$exe" start 2>&1); rc=$?           # install.rs:1240-1278、register :1196
  echo "$out"
  [ $rc = 0 ] || die "start rc=$rc"
  echo "$out" | grep -qE "^STARTED instance |^ALREADY-RUNNING" || die "沒看到 STARTED"
  mark start
  ok "27 已開"
}

verify_running() {  # $1=想要的 sha  $2=版本字
  local exe j pid txt ver
  exe=$(exe_now)
  j=$(status_json "$exe"); echo "$j"
  for want in '"installed":true' '"exe_ok":true' '"plist_ok":true' '"running":true' '"launchd":"running"' '"mismatch":\[\]'; do
    echo "$j" | grep -q "$want" || die "status 沒有 $want"
  done
  pid=$(echo "$j" | grep -o '"launchd_pid":[0-9]*' | cut -d: -f2)
  [ -n "$pid" ] || die "沒有 pid"
  txt=$(lsof -a -p "$pid" -d txt -Fn 2>/dev/null | sed -n 's/^n//p' | head -1)
  [ "$txt" = "$exe" ] || die "pid $pid 跑的程式是 ${txt:-讀不到}，不是 $exe"
  [ "$(sha "$exe")" = "$1" ] || die "$exe 的雜湊不對"
  ver=$("$exe" --version)
  case "$ver" in "aibd $2 macos-"*) ;; *) die "版本是 $ver";; esac
  ok "pid $pid 正在跑 $exe（$ver）"
}

step_verify_run()   { guard_rescue; need start; [ -n "$V27_SHA" ] || die "V27_SHA 沒填"; verify_running "$V27_SHA" "0.2.0-preview.27"; mark verify-run; }
step_verify_run25() { guard_rescue; need rollback; verify_running "$V25_SHA" "0.2.0-preview.25"; mark verify-run25; }

restore_tree() {  # 現在的移到 after/，備份的放回，讀回比對
  local cur="$1" bk="$2" name="$3"
  mkdir -p "$RUN/after"
  if [ -e "$cur" ] || [ -L "$cur" ]; then
    [ ! -e "$RUN/after/$name" ] || die "$RUN/after/$name 已存在"
    mkdir -p "$(dirname "$RUN/after/$name")"
    mv "$cur" "$RUN/after/$name" || die "移不開 $cur"
  fi
  if [ -e "$bk.ABSENT" ] || [ ! -e "$bk" ]; then return 0; fi
  mkdir -p "$(dirname "$cur")"
  copy_tree "$bk" "$cur" || die "放回 $cur 失敗"
  [ "$(manifest "$cur")" = "$(manifest "$bk")" ] || die "$cur 放回後和備份不同"
}

plugin_state() {  # 外掛開關在 ~/.ez2-aib/state/aib-plugin/switches.json（aib-plugin/src/lib.rs:7、:119）
  local f="$1"
  if [ -f "$f" ]; then echo "$(grep -o '"account-relay"[^,}]*' "$f" || echo '沒有 account-relay 這一欄') ($f)"; else echo "沒有 $f"; fi
}

# 平常退回：只放回舊程式（aibd 和 aib-capture 同一版），不還原資料。
# 依據：資料庫格式 25 到 27 沒改（migrations、aib-store、aib-core 沒有差異）；book.json 27 多的兩欄 25 會略過。
step_rollback() {
  guard_rescue
  local b exe out rc j need_install=0 flag
  b="$RUN/backup"
  [ -f "$RUN/.done-backup" ] || die "沒有完整備份，不能退回（還沒換檔的話：直接用裝著的 aibd start）"
  [ "$(sha "$b/bin/aibd")" = "$V25_SHA" ] || die "備份裡的 aibd 不是 25"
  [ "$(sha "$b/bin/aib-capture")" = "$V25_CAPTURE_SHA" ] || warn "備份裡的 aib-capture 不是 25 那顆（截圖可能不能用）"
  exe="$DEF_DIR/aibd"
  # 1. 停：用備份裡的 25 指令（它只認安裝紀錄的標籤和 plist，install.rs:1229-1238、:1292-1303）
  out=$(aibd_env "$b/bin/aibd" stop 2>&1); rc=$?; echo "$out"
  if [ $rc != 0 ]; then
    echo "$out" | grep -q "not installed" || die "停不下來 rc=$rc"
    launchctl print "gui/$(id -u)/$LABEL" >/dev/null 2>&1 && die "沒有安裝紀錄但 launchd 還載著 $LABEL，先停下來問"
  fi
  [ -f "$RUN/.done-stop" ] || mark stop
  j=$(status_json "$b/bin/aibd"); echo "$j"
  echo "$j" | grep -q '"running":false' || die "沒看到 aibd 已停（讀不到狀態，或還握著鎖）"
  # 2. 裝回以前先確認
  echo "外掛開關，備份裡：$(plugin_state "$b/ez2-aib/state/aib-plugin/switches.json")"
  echo "外掛開關，現在：$(plugin_state "$OLDHOME/state/aib-plugin/switches.json")"
  if [ "${PLUGIN_CHECKED:-}" != yes ]; then
    mark rollback-wait
    echo "現在 aibd 是停的，還沒放回舊版。"
    echo "先照換版單確認開之前要確認的事（上面兩行是外掛開關）。確認後，下一行貼這個："
    echo "  PLUGIN_CHECKED=yes bash $0 rollback"
    exit 9
  fi
  # 3. 安裝紀錄或 plist 不見了（換到一半壞掉）才從備份放回那一個檔；其他資料一律不動
  if [ ! -f "$RECORD" ]; then
    mkdir -p "$(dirname "$RECORD")"
    cp -p "$b/app.Ez2.AIB/install/record.json" "$RECORD" || die "放不回安裝紀錄"
    echo "RESTORED $RECORD（只有這個檔）"
  fi
  [ -f "$PLIST" ] || { mkdir -p "$(dirname "$PLIST")"; cp -p "$b/LaunchAgents/$LABEL.plist" "$PLIST" || die "放不回 plist"; echo "RESTORED $PLIST"; }
  # 4. 移開不是 25 的程式（install.rs:1620-1627：同路徑放著別的版本，安裝會被拒）
  if [ -e "$exe" ] && [ "$(sha "$exe")" != "$V25_SHA" ]; then
    mkdir -p "$RUN/moved"; mv "$exe" "$RUN/moved/aibd-27.$(date +%s)" || die "移不開 $exe"
  fi
  # 5. 程式不在、紀錄不是 25、aib-capture 不是 25，有一樣就用備份的 25 重裝（install.rs:1611-1700、:1732）
  [ -e "$exe" ] || need_install=1
  [ "$(rec_field build_sha256)" = "$V25_SHA" ] || need_install=1
  [ "$(sha "$DEF_DIR/aib-capture")" = "$V25_CAPTURE_SHA" ] || need_install=1
  if [ $need_install = 1 ]; then
    flag=${NO_PAIR_KEY:+--no-pair-key}
    out=$(aibd_env "$b/bin/aibd" install --no-start $flag 2>&1); rc=$?; echo "$out"
    if [ $rc != 0 ] && [ -z "$flag" ] && echo "$out" | grep -q "pairing key:"; then
      warn "配對鑰匙檢查沒過，改成不檢查鑰匙再裝一次（只跳過檢查，原本的鑰匙不動；之後要再處理配對）"
      out=$(aibd_env "$b/bin/aibd" install --no-start --no-pair-key 2>&1); rc=$?; echo "$out"
    fi
    [ $rc = 0 ] || die "25 裝回失敗 rc=$rc"
    echo "$out" | grep -qE "^(COPIED|SAME) $exe" || die "沒看到 COPIED 或 SAME"
    echo "$out" | grep -q "^CAPTURE $DEF_DIR/aib-capture" || warn "aib-capture 沒放好（截圖可能不能用，aibd 照常開）"
  fi
  [ "$(sha "$exe")" = "$V25_SHA" ] || die "放回的不是 25"
  [ "$(rec_field build_sha256)" = "$V25_SHA" ] || die "安裝紀錄不是 25"
  [ "$(sha "$DEF_DIR/aib-capture")" = "$V25_CAPTURE_SHA" ] || warn "aib-capture 不是 25 那顆（截圖可能不能用）"
  # 6. 開
  out=$(aibd_env "$exe" start 2>&1); rc=$?; echo "$out"
  [ $rc = 0 ] || die "25 開不起來 rc=$rc"
  echo "$out" | grep -qE "^STARTED instance |^ALREADY-RUNNING" || die "沒看到 STARTED"
  mark rollback
  ok "已退回 25；資料沒有還原"
}
step_recover() { step_rollback; }

# 還原資料：只有使用者本人說可以才做（RESTORE_DATA_OK=yes）。
# app.Ez2.AIB 整夾換回；~/.ez2-aib 只放回四處（帳號本、外掛開關、身分卡、自己裝的外掛），其他地方不動。
step_restore_data() {
  guard_rescue; need rollback
  [ "${RESTORE_DATA_OK:-}" = yes ] || die "還原資料要先問使用者本人；本人說可以才用 RESTORE_DATA_OK=yes 跑"
  local b exe out rc j sub stamp
  b="$RUN/backup"; exe=$(exe_now); stamp=$(date +%s)
  [ "$(sha "$exe")" = "$V25_SHA" ] || die "裝著的不是 25；先 rollback"
  out=$(aibd_env "$exe" stop 2>&1); rc=$?; echo "$out"; [ $rc = 0 ] || die "停不下來 rc=$rc"
  j=$(status_json "$exe"); echo "$j" | grep -q '"running":false' || die "aibd 還在跑"
  restore_tree "$DATA" "$b/app.Ez2.AIB" "app.Ez2.AIB.$stamp"
  for sub in $OLDHOME_STRICT; do
    restore_tree "$OLDHOME/$sub" "$b/ez2-aib/$sub" "ez2-aib.$stamp/$sub"
  done
  [ "$(rec_field build_sha256)" = "$V25_SHA" ] || die "放回的安裝紀錄不是 25"
  out=$(aibd_env "$exe" start 2>&1); rc=$?; echo "$out"; [ $rc = 0 ] || die "開不起來 rc=$rc"
  mark restore-data
  ok "資料已放回；換下來的在 $RUN/after"
}

rehearsal_run_only() {  # 拆除前：這次執行資料夾一定是演練的
  [ "$MODE" = rehearsal ] || die "只在演練"
  [ "$(cat "$RUN/mode" 2>/dev/null)" = rehearsal ] || die "$RUN/mode 不是 rehearsal"
}

is_lease_file() { case "$1" in "$OLDHOME/$LEASE_REL"|"$OLDHOME/$LEASE_REL.lock"|"$OLDHOME/$LEASE_REL.log") return 0;; esac; return 1; }

created_by_run() {  # 這次演練新增、check 時不在的；一行一個「動作 路徑」，寫在 $1
  local out="$1" p
  [ -f "$RUN/preexisting.txt" ] || die "$RUN/preexisting.txt 不在，不知道哪些是本來就有的，什麼都不刪"
  : > "$out" || die "寫不了 $out"
  for p in "$PLIST" "$DATA" "$DEF_DIR/aibd" "$DEF_DIR/aib-capture" "$DEF_DIR/aib" "$APPS" "$LOGF"; do
    [ -e "$p" ] || [ -L "$p" ] || continue
    grep -qxF -- "$p" "$RUN/preexisting.txt" && continue
    echo "RMRF $p" >> "$out"
  done
  if [ -e "$OLDHOME" ]; then
    if grep -qxF -- "$OLDHOME" "$RUN/preexisting.txt"; then
      [ -f "$RUN/preexisting-oldhome.txt" ] || die "$RUN/preexisting-oldhome.txt 不在，什麼都不刪"
      while IFS= read -r p; do
        grep -qxF -- "$p" "$RUN/preexisting-oldhome.txt" && continue
        is_lease_file "$p" && continue
        if [ -d "$p" ] && [ ! -L "$p" ]; then echo "RMDIR $p" >> "$out"; else echo "RM $p" >> "$out"; fi
      done < <(find "$OLDHOME" -mindepth 1 -depth -print)
    else
      echo "RMRF $OLDHOME" >> "$out"
    fi
  fi
  for p in $PARENTS; do
    [ -d "$p" ] || continue
    grep -qxF -- "$p" "$RUN/preexisting.txt" && continue
    echo "RMDIR-IF-EMPTY $p" >> "$out"
  done
}

step_uninstall_list() {
  guard_common; rehearsal_run_only; need verify-run25
  local exe; exe=$(exe_now)
  aibd_env "$exe" uninstall                             # install.rs:1854-1866 WOULD-REMOVE
  created_by_run "$RUN/uninstall-list.txt"
  echo "--- 這次演練新增、會一起刪的（逐項）："
  cat "$RUN/uninstall-list.txt"
  echo "--- 不會動：$CLAUDE_PROJ、原本就在的檔、租約的三個檔"
  mark uninstall-list
}

step_uninstall() {
  guard_common; rehearsal_run_only; need uninstall-list
  local exe out rc act p l id f="$OLDHOME/$LEASE_REL"
  exe=$(exe_now)
  [ -f "$RUN/uninstall-list.txt" ] || die "沒有 uninstall-list 存下的清單"
  id=$(lease_id)
  if [ -f "$f" ] && [ "$(lease_owner_id "$f")" != "$id" ]; then die "租約是別人的（$f），什麼都沒刪"; fi
  created_by_run "$RUN/uninstall-now.txt"
  cmp -s "$RUN/uninstall-list.txt" "$RUN/uninstall-now.txt" || die "要刪的和 uninstall-list 印的不一樣，什麼都沒刪"
  while IFS= read -r l; do
    p=${l#* }
    case "$p" in "$HOME"/?*) ;; *) die "不在家目錄底下：$p，什麼都沒刪";; esac
  done < "$RUN/uninstall-now.txt"
  out=$(aibd_env "$exe" uninstall --yes 2>&1); rc=$?; echo "$out"   # install.rs:1867-1907
  [ $rc = 0 ] || die "uninstall rc=$rc"
  echo "$out" | grep -q "^DATA-KEPT" || die "沒看到 DATA-KEPT"
  while IFS= read -r l; do
    act=${l%% *}; p=${l#* }
    case "$act" in
      RMRF) if [ -e "$p" ] || [ -L "$p" ]; then rm -rf -- "$p" || die "刪不掉 $p"; echo "REMOVED $p"; fi ;;
      RM) if [ -e "$p" ] || [ -L "$p" ]; then rm -f -- "$p" || die "刪不掉 $p"; echo "REMOVED $p"; fi ;;
      RMDIR) if [ -d "$p" ]; then rmdir -- "$p" || die "刪不掉 $p（裡面還有東西）"; echo "REMOVED $p/"; fi ;;
      RMDIR-IF-EMPTY) if [ -d "$p" ] && rmdir -- "$p" 2>/dev/null; then echo "REMOVED $p/"; fi ;;
      *) die "看不懂的清單行：$l" ;;
    esac
  done < "$RUN/uninstall-now.txt"
  if [ -f "$RUN/preexisting-oldhome.sha" ]; then
    while IFS= read -r l; do
      p=${l#*  }
      if [ ! -e "$p" ]; then warn "原本就有的 $p 不見了"; elif [ "$(sha "$p")" != "${l%%  *}" ]; then warn "原本就有的 $p 內容變了（租約記錄檔會變，列出就好）"; fi
    done < "$RUN/preexisting-oldhome.sha"
  fi
  launchctl print "gui/$(id -u)/$LABEL" >/dev/null 2>&1 && die "launchd 還有 $LABEL"
  mark uninstall
  ok "演練裝的都清掉了；備份在 $RUN（要清請另外說）"
}

case "${1:-}" in
  ""|check) ;;
  *) get_run; load_vars ;;
esac
case "${1:-}" in
  check) step_check;; install25) step_install25;; backup-projects) step_backup_projects;; stop) step_stop;; backup) step_backup;;
  swap) step_swap;; start) step_start;; verify-run) step_verify_run;; rollback) step_rollback;;
  verify-run25) step_verify_run25;; recover) step_recover;; restore-data) step_restore_data;;
  uninstall-list) step_uninstall_list;; uninstall) step_uninstall;;
  *) echo "用法：bash $0 check|install25|backup-projects|stop|backup|swap|start|verify-run|rollback|verify-run25|restore-data|recover|uninstall-list|uninstall"; exit 2;;
esac
