#!/bin/bash
# aib preview.28 換版後的大跑(61d4a436),一台測試 Mac 一份。2026-12-23。28 換好、實測過了才開始。
#   第 1 台先試 20 把       bash aib28-knives.sh start 1 本倉提交        全對才全跑:full
#   第 2、3 台(等 F-01 看過)  start 2 本倉提交 工具包的sha256 F-01單子的sha256   一樣先試 20 把,再 full
#   看     look            停 stop            停了、查完要接著跑 go-on    20 把沒全對,查完要重試 again
#   多拿/少拿幾批  take G-19 G-20 / give G-19 G-20      頁面刀被擋,查完要再放行 pages
#   F-01 單子後來換了、重新看過:第 2、3 台用 f01 新的sha256 換
#   第一次編超過 15 分鐘(基準紅)  jobs 8(同時編幾個,原本 4),再 again 或 go-on
#   收結果 pack            跑完清 clean(只清編譯和下載的;帳本、收據留著)
# 第 1 台自己編引擎,全跑時先跑 F-01(50 把)。look 會印工具包和 F-01 單子的 sha256。
# 另一席逐把看過 F-01、全對,才把兩個 sha256 給第 2、3 台(安全席的條件);工具包要用同一份檔。
# 只在自己新建的夾裡做事。不用 sudo、不改設定、不停別人的程式。有人在用就等,不搶。
# 這一輪的例外和條件看 lists/after-swap/words-61d4a436.txt
case "${1:-}" in start) echo '還不能開跑:刀單還沒審,或這是中間的底'; exit 1;; esac # 鎖
set -u
F=61d4a4363be2271ff4d055f26b295475aef1a062; FB=claude/pv28-1223
E=743dd662f24f129fe24110fcce8733391ca35951; EB=feat/knife-fleet-743dd662f2
AIB=https://github.com/ez2app/ez2-aib.git; TSF=https://github.com/lfu0327/ez2-timesave-four.git; TSB=claude/project-thread-eqqimm
ORDER=lists/after-swap/order-61d4a436.tsv; TRY=lists/after-swap/try-61d4a436.tsv
NEED_GB=45; START_GB=33; LOW_GB=8       # 引擎開一批要 17 GB,再留 15 GB
REAL=$HOME; W="$REAL/aib28k"; RID=aib28-knives-61d4a436; KIT="$REAL/aib28k-kit.tgz"
TC="${RUSTUP_HOME:-$REAL/.rustup}/toolchains/1.99.1-aarch64-apple-darwin/bin"
RP="$TC:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
LEASE="$REAL/.ez2-aib/state/host-lease.json"

gb() { df -g "$REAL" | awk 'NR==2{print $4}'; }
sha() { shasum -a 256 "$1" 2>/dev/null | awk '{print $1}'; }
is64() { [ "${#1}" = 64 ] && case "$1" in *[!0-9a-f]*) false;; esac; }
phase() { cat "$W/phase" 2>/dev/null || echo try; }   # try = 先試 20 把;full = 全跑
at() { [ "$(phase)" = full ] && echo "$W/run" || echo "$W/try"; }   # 這一段的帳本和收據放哪
mine() { [ -d "$W" ] && [ ! -L "$W" ] && [ "$(cat "$W/.mine" 2>/dev/null)" = "$RID" ]; }
alive() {  # 編號在,而且真的是這支(重開機後編號可能換成別人的)
  [ -f "$W/pid" ] && ps -ww -o args= -p "$(cat "$W/pid")" 2>/dev/null | grep -qF "$W/knives.sh"
}
say() { echo "$(date '+%m-%d %H:%M:%S')  $*" >> "$W/log.txt"; }
drop() {  # 只刪這支自己建的
  for x in "$@"; do
    case "$x" in "$REAL/aib28k/src"|"$REAL/aib28k/eng"|"$REAL/aib28k/ts"|"$REAL/aib28k/target"|"$REAL/aib28k/cargo"|/*/tmp.??????*) ;; *) echo "不刪 ${x}"; continue;; esac
    [ -d "$x" ] && [ ! -L "$x" ] && [ -O "$x" ] && rm -rf -- "${x:?}"
  done
}
busy() {  # 有刀、測試、編譯、走查、aibd 在跑就印出來;只看程式名字,不比整行字
  ps -axwwo pid=,etime=,comm= | awk '{p=$1;e=$2;c=$0;sub(/^ *[0-9]+ +[^ ]+ +/,"",c);n=split(c,a,"/");if(a[n]~/^(cargo|cargo-clippy|cargo-nextest|clippy-driver|rustc|rustdoc|aib-knife|aib-xtask|aib-accept.*|aibd|chromedriver|Google Chrome for Testing)$/||c~/\/target\/.*\/deps\/[A-Za-z0-9_-]+-[0-9a-f]+$/)print "  "p" 已跑 "e" "a[n](c~/aib-knife-root-/?"(刀的工作夾裡留下的)":"")}'
  ps -axwwo pid=,args= | awk '{p=$1;$1="";sub(/^ +/,"");if($0~/^[^ ]*(python3|bash|sh)( -I| -u)? [^ ]*(scripts\/knife\.py|knives-[^ \/]*\.sh|aib[0-9]*-suite[^ ]*\/suite\.sh __run|aib[0-9]*-release[^ ]*\/release\.sh __run|aib[0-9]*-night[^ ]*\/night\.sh __run)/)print "  "p" "substr($0,1,80)}'
}
iso() {  # 乾淨環境:只留下面這些
  env -i PATH="$RP" HOME="$T" USERPROFILE="$T" USER="$(id -un)" LOGNAME="$(id -un)" SHELL=/bin/zsh LANG=en_US.UTF-8 \
    ${TMPDIR:+TMPDIR="$TMPDIR"} CARGO_HOME="$W/cargo" RUSTUP_HOME="${RUSTUP_HOME:-$REAL/.rustup}" CARGO_BUILD_JOBS="$(cat "$W/jobs" 2>/dev/null || echo 4)" \
    CARGO_TERM_COLOR=never GIT_TERMINAL_PROMPT=0 PYTHONDONTWRITEBYTECODE=1 AIB27K_REAL="$REAL" "$@"
}
snap() {  # 記檔名、大小、雜湊,不記內容;租約檔本來就會變,不記
  python3 -I - "$1" "$REAL" <<'P'
import hashlib,json,os,stat,sys
out,home=sys.argv[1:]; rows={}; bad=0
for r in ('.ez2-aib','Library/Application Support/app.Ez2.AIB','Library/LaunchAgents','.claude','.codex','.copilot','.gemini','.grok'):
    top=os.path.join(home,r); rows[r]='有' if os.path.isdir(top) else '沒有'
    for d,ds,fs in os.walk(top):
        for n in ds+fs:
            p=os.path.join(d,n); k=os.path.relpath(p,home)
            if k.startswith(('.ez2-aib/state/host-lease.json','.ez2-aib/state/.host-lease.')): continue
            try:
                s=os.lstat(p)
                if stat.S_ISDIR(s.st_mode): rows[k]='夾'
                elif stat.S_ISLNK(s.st_mode): rows[k]='連結 '+os.readlink(p)
                elif not stat.S_ISREG(s.st_mode): rows[k]='其他'
                elif s.st_size>67108864: rows[k]='%d %d'%(s.st_size,s.st_mtime_ns)
                else:
                    with open(p,'rb') as f: rows[k]=hashlib.sha256(f.read()).hexdigest()
            except OSError: bad+=1
json.dump({'rows':rows,'bad':bad},open(out,'w'),ensure_ascii=False,sort_keys=True)
P
}
differ() {
  python3 -I - "$1" "$2" "$3" "$4" <<'P'
import json,sys
a,b=(json.load(open(x)) for x in sys.argv[1:3]); A,B=a['rows'],b['rows']
ch=[k for k in sorted(set(A)|set(B)) if A.get(k)!=B.get(k)]
hourly=('.ez2-aib/logs/entry-probe.jsonl','.ez2-aib/logs/entry-probe.launchd.log','.ez2-aib/state/entry-probe/state.json')  # 每小時的開機項目 com.ez2.aib-entry-probe 自己寫的;它在這一趟裡真的跑過、而且只是改過,才照列、不算
old=('.ez2-aib/logs/auto-update.log','.ez2-aib/state/auto-update-status.json')  # 第 1 台原本就有的舊 aib 自己會寫這兩個;照列,不算
ep=[k for k in ch if sys.argv[4]=='1' and k in hourly and all(len(x.get(k,''))==64 for x in (A,B))]
mine=[k for k in ch if k not in old and k not in ep and (k.startswith(('.ez2-aib/','Library/')) or (k=='.ez2-aib' and A.get(k)=='有'))]
open(sys.argv[3],'w').write(''.join('%s\t%s\n'%('新增' if k not in A else '不見' if k not in B else '改過',k) for k in ch))
o=len([k for k in ch if k in old]); print(len(mine),len(ch)-len(mine)-o-len(ep),a['bad']+b['bad'],o,len(ep))
P
}
hourly() { { launchctl print "gui/$(id -u)/com.ez2.aib-entry-probe" 2>/dev/null || launchctl print "user/$(id -u)/com.ez2.aib-entry-probe" 2>/dev/null; } | awk '$1=="runs"&&$2=="="&&r==""{r=$3} $1=="pid"&&$2=="="&&p==""{p=$3} END{if(r~/^[0-9]+$/)print r,(p~/^[0-9]+$/?p:0)}'; }   # 只看:跑過幾次、現在的編號(0 = 沒在跑)
probe() { launchctl list 2>/dev/null | grep -c 'aibd.agyhands.probe'; }
lease() { env -i PATH="$RP" HOME="$T" LANG=en_US.UTF-8 PYTHONDONTWRITEBYTECODE=1 AIB_HOST_LEASE_FILE="$LEASE" "$@"; }

# ------------------------------------------------ 每一趟前後,由 knife-watch 叫(HOME 已經是乾淨的那個)
hook() {
  REAL=${AIB27K_REAL:?}; W="$REAL/aib28k"; LEASE="$REAL/.ez2-aib/state/host-lease.json"; T=$HOME; d=$2; n=$(basename "$d")
  case "$1" in
    before)
      B=$(busy); [ -z "$B" ] || { echo "有人在用:"; echo "$B"; exit 75; }
      G=$(gb); [ "$G" -ge "$START_GB" ] || { echo "只剩 ${G} GB,要 ${START_GB} GB"; exit 1; }
      [ "$(git -C "$W/src" rev-parse HEAD)" = "$F" ] && [ -z "$(git -C "$W/src" status --porcelain)" ] || { echo "原始碼不是乾淨的 61d4a436"; exit 1; }
      ( cd "$W/src" && lease "$W/bin/aib-lease" acquire --owner aib28 --what "preview.28 大跑 $n" --run-id "$RID" --pid "$PPID" --ttl 43200 --exclusive ); r=$?
      [ "$r" != 4 ] || { echo "租約在別人手上"; exit 75; }
      [ "$r" = 0 ] || { echo "租約拿不到,代碼 $r"; exit 1; }
      hourly > "$d/hourly.txt"; snap "$d/before.json" || exit 1   # 先記次數再記檔:中間才開跑的也算跑過
      echo "跑前:樹 $(git -C "$W/src" rev-parse 'HEAD^{tree}');剩 ${G} GB;launchctl 小工作 $(probe);RUSTFLAGS=-D warnings;EZ2_*、AIB*、TZ 都沒帶;時區 $(readlink /etc/localtime | sed 's/.*zoneinfo\///')";;
    after)
      r=0
      if [ -f "$d/before.json" ] && snap "$d/after.json"; then
        h0=$(cat "$d/hourly.txt" 2>/dev/null); h1=$(hourly); x=0   # 次數變多,或開始時就正在跑,才是真的跑過;看不到就照舊擋
        if [ -n "$h0" ] && [ -n "$h1" ]; then
          if [ "${h1% *}" -gt "${h0% *}" ] || { [ "${h1% *}" = "${h0% *}" ] && [ "${h0#* }" != 0 ]; }; then x=1; fi
        fi
        set -- $(differ "$d/before.json" "$d/after.json" "$d/changed.txt" "$x"); echo "每小時的開機項目 entry-probe:跑前 ${h0:-看不到}、跑後 ${h1:-看不到}(次數 編號),它寫的 ${5:-?} 個檔照列、不算"; echo "跑前跑後(真的家目錄):aib 的夾和開機項目 $1 處不同,登入的夾 $2 處不同,讀不到 $3 個;舊 aib 自動更新寫的 $4 個檔(不算)"
        [ "$1" = 0 ] || r=1
      else echo "跑前跑後沒比成"; r=1; fi
      p=$(probe); echo "launchctl 小工作 $p(要 0)"; [ "$p" = 0 ] || r=1
      [ -z "$(git -C "$W/src" status --porcelain)" ] || { echo "跑完原始碼有變:"; git -C "$W/src" status --porcelain | head -20; r=1; }
      ( cd "$W/src" && lease python3 aib/cli.py lease release --run-id "$RID" ) || echo "租約沒還成,這支結束後會自動失效"
      rm -f -- "${d:?}/before.json" "${d:?}/after.json"; exit $r;;
  esac
}

# ------------------------------------------------ 開始
hw() { system_profiler -json SPHardwareDataType 2>/dev/null | sed -n 's/.*"machine_name" *: *"\([^"]*\)".*/\1/p' | head -1; }
start() {
  no() { echo "沒有開始:$1"; exit 1; }
  N=${1:-}; C=${2:-}; KS=${3:-}; F1=${4:-}
  [ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || no "不是 Apple 晶片的 Mac"
  [ "$(id -u)" != 0 ] || no "不要用 sudo"
  [ -f "$0" ] || no "請先存成檔再跑"
  [ "${#C}" = 40 ] && case "$C" in *[!0-9a-f]*) false;; esac || no "要給本倉的完整提交"
  M=$(hw); I=$(sysctl -n hw.model)
  case "$N" in
    1|2) [ "$M" = "Mac mini" ] || no "第 1、2 台是 Mac mini,這台是「${M}」";;
    3) case "$I" in MacBookPro17,1|Mac14,7) ;; *) no "第 3 台是 13 吋的 MacBook Pro,這台是「${M} ${I}」。不要改檔硬跑,先告訴我們";; esac;;
    *) no "要說第幾台:1、2 或 3";;
  esac
  if [ "$N" != 1 ]; then
    is64 "$KS" && is64 "$F1" || no "第 2、3 台要等另一席逐把看過 F-01,拿到工具包和 F-01 單子兩個 sha256 才開"
    [ "$KS" != "$F1" ] || no "兩個 sha256 一樣,拿錯了"
    [ "$(sha "$KIT")" = "$KS" ] || no "工具包(${KIT})不在,或 sha256 不對"
  fi
  [ ! -e "$W" ] || no "已經有 ${W}。看進度用 look,接著跑用 go-on"
  B=$(busy); [ -z "$B" ] || { echo "$B"; no "有人在用,等它跑完再來,不要關它"; }
  G=$(gb); [ "$G" -ge "$NEED_GB" ] || no "只剩 ${G} GB,要 ${NEED_GB} GB"
  [ -x "$TC/cargo" ] || no "少 Rust 1.99.1"
  xcode-select -p >/dev/null 2>&1 || no "少 Command Line Tools"
  for t in git python3 node; do PATH="$RP" command -v "$t" >/dev/null || no "少 ${t}"; done
  case "$(readlink /etc/localtime)" in */Asia/Taipei) ;; *) no "時區不是台北";; esac
  ( ulimit -S -n 4096 ) 2>/dev/null || no "開檔上限調不到 4096(現在 $(ulimit -n),最高 $(ulimit -H -n))"
  [ "$(ps -o pri= -p $$ | tr -d ' ')" -gt 4 ] || no "這個視窗在背景層級,請在一般終端機開"
  mkdir "$W" "$W/bin" || no "建不了 ${W}"
  echo "$RID" > "$W/.mine"; echo "$N" > "$W/lane"; echo "$C" > "$W/ts-commit"; echo "$F1" > "$W/f01"; echo 4 > "$W/jobs"; echo try > "$W/phase"; cp "$0" "$W/knives.sh"; : > "$W/log.txt"
  spin
}
full() {  # 試的 20 把全部咬到、對照也對,才准全跑
  mine || { echo "還沒試過,先用 start"; exit 1; }; ! alive || { echo "還在跑"; exit 1; }
  [ "$(phase)" = try ] || { echo "已經在全跑了。停著的話用 go-on"; exit 1; }
  [ -f "$W/try-ok" ] || { echo "20 把還沒全對,不能全跑。用 look 看"; exit 1; }
  mkdir -p "$W/run"   # 試的時候沒咬到過的,後來咬到也要人看:帶過去
  [ -f "$W/run/parked.tsv" ] || cat "$W"/try*/parked.tsv 2>/dev/null | grep -E '沒咬到|紅在別處' > "$W/run/parked.new"
  [ ! -f "$W/run/parked.new" ] || mv "$W/run/parked.new" "$W/run/parked.tsv"
  echo full > "$W/phase"; spin
}
spin() {
  nohup /usr/bin/caffeinate -i -m -s /bin/bash "$W/knives.sh" __run >> "$W/run.out" 2>&1 < /dev/null &
  sleep 3; alive || { echo "已經結束,或沒有開起來:用 look 看"; tail -n 2 "$W/log.txt"; return 0; }
  echo "開跑了(第 $(cat "$W/lane") 台,剩 $(gb) GB)。關掉視窗、斷線都會繼續。看進度:bash \"$W/knives.sh\" look"
}
fetch() {  # 倉 分支 提交 夾
  [ -d "$4/.git" ] && [ "$(git -C "$4" rev-parse HEAD 2>/dev/null)" = "$3" ] && [ -z "$(git -C "$4" status --porcelain 2>&1)" ] && return 0   # 下載到一半斷了的不算
  drop "$4"; iso git clone -q --branch "$2" "$1" "$4" && iso git -C "$4" checkout -q --detach "$3" && [ "$(git -C "$4" rev-parse HEAD)" = "$3" ]
}
# 下面兩段由 new-round.sh 放進開跑程式:引擎補丁要對得上、驗過,才拿來跑刀
engine_patch() {
  P="$REAL/aib28-engine.patch"
  rm -f -- "${KIT:?}"   # 上一次打的工具包,引擎可能不同
  [ -f "$P" ] && [ ! -L "$P" ] && [ "$(sha "$P")" = fa5670fcc4733bc0c0ba5d3c770890fab9584b198003b123bed575bd1c68a08a ] || { say "引擎補丁(${P})不在,或 sha256 不對"; return 1; }
  iso git -C "$W/eng" apply --index "$P" && iso git -C "$W/eng" -c user.name=aib -c user.email=aib@invalid commit -q -m "engine patch" \
    && [ "$(git -C "$W/eng" rev-parse 'HEAD^{tree}')" = 9f1e4fcb0566ff97e38b1fd44b781c4fee0978d1 ] || { say "引擎補丁套完不是審過的樣子"; return 1; }
}
engine_check() {  # 全對才用這個引擎;輸出留在 engine-check.txt
  K="$W/engine-check.txt"; H=$(git -C "$W/eng" rev-parse HEAD) || return 1; : > "$K"
  B=$(busy) || { say "量不到有沒有人在用,不驗"; return 1; }; [ -z "$B" ] || { say "有人在用,先不驗引擎;等沒人用再 go-on"; return 1; }
  say "驗引擎:自己的測試、兩個刀檔、產品的兩把"
  ( cd "$W/eng" && iso CARGO_TARGET_DIR="$W/target" cargo test -q --locked -p aib-knife ) >> "$K" 2>&1 < /dev/null || { say "引擎自己的測試沒過,看 engine-check.txt"; return 1; }
  for f in switches tempclean; do
    ( cd "$W/eng" && iso "$W/bin/aib-knife" run --from-commit "$H" "crates/aib-knife/knives/knives-$f-001c4.sh" ) > "$K.1" 2>&1 < /dev/null; r=$?; cat "$K.1" >> "$K"
    [ "$r" = 0 ] && grep -q "^FILE crates/aib-knife/knives/knives-$f-001c4.sh verdict=ALL-BIT " "$K.1" || { say "引擎的刀 ${f} 沒有全部咬到,看 engine-check.txt"; return 1; }
  done
  iso "$W/bin/aib-knife" --repo "$W/src" --from-commit "$F" --workers 1 --spec "$W/ts/lists/after-swap/engine2-61d4a436.json" > "$K.1" 2>&1 < /dev/null; r=$?; cat "$K.1" >> "$K"; n=$(grep -c '^BIT ' "$K.1"); rm -f -- "$K.1"
  [ "$r" = 0 ] && [ "$n" = 2 ] || { say "產品那兩把沒有都咬到(${n}/2),看 engine-check.txt"; return 1; }
  say "引擎驗過:自己的測試、兩個刀檔、產品的兩把都對"
}
tools() {
  if [ -f "$W/bin/SHA256SUMS" ] && ( cd "$W/bin" && shasum -a 256 -c SHA256SUMS >/dev/null 2>&1 ); then
    [ "$(cat "$W/lane")" != 1 ] || [ -f "$KIT" ] || kit; return
  fi
  if [ "$(cat "$W/lane")" != 1 ]; then   # 三台用同一份檔,才會一模一樣
    tar xzf "$KIT" -C "$W/bin" && ( cd "$W/bin" && shasum -a 256 -c SHA256SUMS >/dev/null ); return
  fi
  say "編引擎(743dd662f2 加補丁 fa5670fc)和監看程式"
  fetch "$AIB" "$EB" "$E" "$W/eng" || { say "引擎下載不對"; return 1; }
  engine_patch || return 1
  ( cd "$W/eng" && iso CARGO_TARGET_DIR="$W/target" cargo build -q --locked -p aib-xtask -p aib-knife ) || return 1
  cp "$W/target/debug/aib-xtask" "$W/target/debug/aib-knife" "$W/bin/" || return 1
  ( cd "$W/src" && iso CARGO_TARGET_DIR="$W/target" cargo build -q --locked -p aib-lease ) || return 1
  ( cd "$W/ts/tools/knife-watch" && iso CARGO_TARGET_DIR="$W/target" cargo build -q --locked ) || return 1
  cp "$W/target/debug/aib-lease" "$W/target/debug/knife-watch" "$W/bin/" || return 1
  engine_check || return 1
  drop "$W/target" "$W/eng"
  ( cd "$W/bin" && shasum -a 256 aib-xtask aib-knife aib-lease knife-watch > SHA256SUMS ) && kit
}
kit() {
  ( cd "$W/bin" && tar czf "$KIT.tmp" aib-xtask aib-knife aib-lease knife-watch SHA256SUMS ) && mv "$KIT.tmp" "$KIT" || return 1
  say "工具包:${KIT} sha256 $(sha "$KIT")"
}
unstop() {  # 停的原因看過了,收起來
  if grep -q '趟還有不算的' "$R/STOPPED"; then mv "$R/tries.tsv" "$R/tries.tsv.$(date +%m%d%H%M%S)"; fi
  mv "$R/STOPPED" "$R/STOPPED.$(date +%m%d%H%M%S)"
}
good() {  # 真的算數的有幾把:寫過、沒作廢、不重複
  cat "$R/voided.tsv" 2>/dev/null | awk -F'\t' '!f{v[$1 FS $2]=1;next} !(($1 FS $4) in v)&&!s[$1]++{n++} END{print n+0}' - f=1 "$R/valid.tsv" 2>/dev/null
}
again_red() {  # 沒改時就紅而停的:記下來,自己再接。同一批第 3 次就先放開那批,其他照跑;一直沒進展就停給人看
  [ "$r" = 3 ] && [ "$(phase)" = full ] && [ ! -f "$R/stop" ] || return 1
  b=$(tail -n 1 "$R/STOPPED" | LC_ALL=C sed -nE 's/^.* ([A-Z]+-[0-9]+):(k[0-9a-f]{16}(-[0-9]+)?) 的基準紅了$/\1 \2/p'); [ -n "$b" ] || return 1
  k=${b#* }; b=${b% *}; printf '%s\t%s\t%s\n' "$(date '+%m-%d %H:%M:%S')" "$b" "$k" >> "$R/base-red.tsv"
  y=$(good); if [ "${y:-0}" -gt "$rv" ]; then rv=$y; rc=1; else rc=$((rc+1)); fi
  [ "$rc" -lt 6 ] || { say "沒改時就紅,連 ${rc} 次都沒有新的算數:像是這台的環境,停給人看"; return 1; }
  m=$(cut -f2 "$R/base-red.tsv" | grep -cx "$b")
  if [ "$m" -ge 3 ]; then
    case "$b" in F-*) say "${b} 沒改時就紅第 ${m} 次。這批不能先放開,停給人看"; return 1;; esac
    [ "$(cat "$R/auto-give" 2>/dev/null | wc -l)" -lt 3 ] || { say "${b} 又紅滿 3 次,已經自己放開過 3 批:停給人看"; return 1; }
    ( edit give "$b" ) >/dev/null || return 1; echo "$b" >> "$R/auto-give"
    say "${b} 沒改時就紅第 ${m} 次(${k}):這批先放開,最後要補跑,其他照跑"
  else say "${b} 的 ${k} 沒改時就紅(這批第 ${m} 次),一分鐘後自己再接"; fi
  sleep 60; [ ! -f "$R/stop" ] || return 1
  unstop
}
run() {
  ulimit -S -n 4096 2>/dev/null; L=$(ulimit -n); say "開檔上限 ${L}(要 4096;256 時整包測試會因為開檔不夠而紅)"
  [ "$L" = unlimited ] || [ "$L" -ge 4096 ] || { say "停:開檔上限調不上去"; exit 1; }
  ! alive || { say "已經有一個在跑,這個不開"; exit 1; }
  echo $$ > "$W/pid"; sleep 1; [ "$(cat "$W/pid")" = $$ ] || { say "同時開了兩個,這個退出"; exit 1; }
  T=$(cd "$(mktemp -d)" && pwd -P) || exit 1
  G1=""; trap '[ -z "$G1" ] || kill "$G1" 2>/dev/null; drop "$T"' EXIT
  say "開始"
  fetch "$TSF" "$TSB" "$(cat "$W/ts-commit")" "$W/ts" && fetch "$AIB" "$FB" "$F" "$W/src" || { say "停:原始碼下載不對"; exit 1; }
  tools || { say "停:工具編不過或對不上,看 run.out"; exit 1; }
  R=$(at); mkdir -p "$R"; F1=$(cat "$W/f01"); n=$(cat "$W/lane"); l=$n; o=$ORDER
  [ "$(phase)" = full ] || { l=1; o=$TRY; }   # 試的那 20 把每台都一樣,不分台
  ( while sleep 60 && kill -0 $$ 2>/dev/null; do g=$(gb); [ "$g" -ge "$LOW_GB" ] || echo "空間剩不到 ${LOW_GB} GB" > "$R/stop"; done ) & G1=$!
  rv=$(good); rv=${rv:-0}; rc=0
  while :; do
    iso "$W/bin/knife-watch" go --xtask "$W/bin/aib-xtask" --knife "$W/bin/aib-knife" --repo "$W/src" --commit "$F" --host "Mac-$n" --lane "$l" \
      --order "$W/ts/$o" --controls "$W/ts/lists/after-swap/controls" --out "$R" --words "$W/ts/lists/after-swap/words-61d4a436.txt" --hook "$W/knives.sh" ${F1:+--f01 "$F1"}; r=$?
    again_red || break
  done
  if [ "$r" = 0 ] && [ "$(phase)" = try ]; then touch "$W/try-ok"; say "20 把全部咬到。人看過單子,就可以 full"; return; fi
  [ "$(phase)" = full ] || say "20 把沒有全對。先看原因,不要全跑"
  g=$(sort -u "$R/give" 2>/dev/null | tr '\n' ' ')
  case $r in 0) if [ -z "$g" ]; then say "這台全部算數"; else say "這台剩下的都算數;不在這台裡面、另外要跑的批:${g}"; fi;; 1) say "這台跑完,有要人看的${g:+;不在這台裡面、另外要跑的批:${g}}";; 3) say "停著,原因在下面";; *) say "停:代碼 $r,看 run.out 最後幾行";; esac
}
look() {
  mine || { echo "還沒開跑過。"; return 0; }
  R=$(at); l=$(cat "$W/lane"); u="F-01 單子"; [ "$(phase)" = full ] || { l=1; u="試的 20 把,逐把單子"; }
  echo "第 $(cat "$W/lane") 台,$([ "$(phase)" = full ] && echo 全跑 || echo "先試 20 把"),$(alive && echo 在跑 || echo 沒在跑),剩 $(gb) GB"
  tail -n 2 "$W/log.txt"; tail -n 4 "$R/progress.txt" 2>/dev/null
  [ ! -x "$W/bin/knife-watch" ] || [ ! -f "$R/order.tsv" ] || "$W/bin/knife-watch" status --lane "$l" --order "$R/order.tsv" --out "$R"
  [ ! -f "$R/STOPPED" ] || echo "停的原因:$(cat "$R/STOPPED")"
  [ ! -f "$R/F-01-逐把看.tsv" ] || echo "${u} sha256 $(sha "$R/F-01-逐把看.tsv"),在 ${R}/F-01-逐把看.tsv"
  [ "$(cat "$W/lane")" != 1 ] || [ ! -f "$KIT" ] || echo "工具包 sha256 $(sha "$KIT")"
}
edit() {  # take / give
  mine || exit 1; k=$1; shift
  [ "$(phase)" = full ] || { echo "全跑以後才能多拿、少拿"; exit 1; }
  for b in "$@"; do case "$b" in [A-Z]*-[0-9]*) case "$b" in *[!A-Z0-9-]*) echo "看不懂 $b"; exit 2;; esac;; *) echo "看不懂 $b"; exit 2;; esac; done
  for b in "$@"; do grep -qx "$b" "$W/run/order.batches" 2>/dev/null || cut -f1 "$W/run/order.tsv" | grep -qx "$b" || { echo "單子上沒有 $b"; exit 2; }; done
  o=take; [ "$k" = give ] || o=give   # 拿回來就從「少拿」劃掉,反過來也一樣
  if [ -f "$W/run/$o" ]; then
    { grep -vxF "$(printf '%s\n' "$@")" "$W/run/$o" || true; } > "$W/run/$o.new" && mv "$W/run/$o.new" "$W/run/$o"
  fi
  mkdir -p "$W/run"; printf '%s\n' "$@" >> "$W/run/$k"; echo "記下了,下一批開始前生效"
}
case "${1:-}" in
  start) shift; start "$@";; full) shift; full "$@";; __run) run;; __hook) shift; hook "$@";; look) look;;
  stop) mine || { echo "還沒開跑過"; exit 1; }; R=$(at); mkdir -p "$R" && echo "有人用 stop 按了停" > "$R/stop" && echo "已要求停,只停這支自己開的;幾秒後用 look 看";;
  go-on) mine || { echo "還沒開跑過"; exit 1; }; ! alive || { echo "還在跑"; exit 1; }; R=$(at)
    [ ! -f "$R/STOPPED" ] || { echo "上次停的原因:$(cat "$R/STOPPED")"; 
      # 同一批跑太多趟才停的:看過了、要再試,就重新數
      if grep -q '趟還有不算的' "$R/STOPPED"; then mv "$R/tries.tsv" "$R/tries.tsv.$(date +%m%d%H%M%S)"; fi
      mv "$R/STOPPED" "$R/STOPPED.$(date +%m%d%H%M%S)"; }
    rm -f -- "${R:?}/stop"; spin;;
  again) mine || { echo "還沒開跑過"; exit 1; }; ! alive || { echo "還在跑"; exit 1; }
    [ "$(phase)" = try ] && [ ! -f "$W/try-ok" ] && [ -d "$W/try" ] || { echo "只有 20 把沒全對時才用這個"; exit 1; }
    for x in "$W"/try/passes/*/; do   # 斷在一半的那一趟,沒咬到的還沒記下來:要先收好才能搬走
      [ ! -d "$x" ] || [ -f "${x}closed" ] || { echo "上次斷在一半,先 go-on 讓它收好,停了再 again"; exit 1; }
    done
    mv "$W/try" "$W/try.$(date +%m%d%H%M%S)"; spin;;   # 舊的留著,20 把重新來
  pages) mine || exit 1; ! alive || { echo "還在跑"; exit 1; }; R=$(at); [ -f "$R/pages-blocked" ] || { echo "頁面刀沒有被擋"; exit 1; }
    cat "$R/pages-blocked"; t=$(date +%m%d%H%M%S)   # 重新先試、重新比兩種跑法,不是直接放行
    for x in pages-blocked page-streams page-gate.txt; do [ ! -f "$R/$x" ] || mv "$R/$x" "$R/$x.$t"; done; echo "下次 go-on 會從頭先試一次";;
  f01) mine && ! alive || { echo "還沒開跑過,或還在跑"; exit 1; }; [ "$(cat "$W/lane")" != 1 ] && is64 "${2:-}" && [ "$2" != "$(sha "$KIT")" ] || { echo "只有第 2、3 台能換,要 F-01 新單子的 sha256"; exit 1; }
    say "F-01 單子的值換了:舊 $(cat "$W/f01") 新 $2"; echo "$2" > "$W/f01"; echo "換好了,go-on 後生效";;
  renew) mine || { echo "還沒開跑過"; exit 1; }; ! alive || { echo "還在跑,先 stop"; exit 1; }   # 停著的時候換成這一份;帳本、工具包、刀單都不動
    case "$(cat "$W/lane")" in 1|2) ;; *) echo "這一份不是給第 $(cat "$W/lane") 台的"; exit 1;; esac
    a=$(sha "$W/knives.sh"); b=$(sha "$0"); [ "$a" != "$b" ] || { echo "本來就是這一份 $b"; exit 0; }
    cp "$W/knives.sh" "$W/knives.old-$(date +%m%d%H%M%S).sh" && cp "$0" "$W/knives.new" && mv "$W/knives.new" "$W/knives.sh" && [ "$(sha "$W/knives.sh")" = "$b" ] || { echo "沒換成"; exit 1; }
    say "換程式:舊 $a 新 $b"; echo "換好了:舊 $a 新 ${b}。接著 go-on";;
  jobs) mine || exit 1; case "${2:-}" in [1-9]|1[0-6]) echo "$2" > "$W/jobs"; echo "下次開跑起,同時編 $2 個";; *) echo "要 1 到 16"; exit 2;; esac;;
  take|give) edit "$@";;
  pack) mine || exit 1; P="$REAL/aib28k-mac$(cat "$W/lane")-$(date +%m%d%H%M).tgz"; cd "$W" || exit 1; set -- try* log.txt bin/SHA256SUMS; [ ! -d run ] || set -- run "$@"; [ ! -f engine-check.txt ] || set -- engine-check.txt "$@"
    tar czf "$P" --exclude '*/full' --exclude plan.json "$@" && echo "$P sha256 $(sha "$P")";;
  clean) mine || { echo "沒有這支建的夾"; exit 1; }; ! alive || { echo "還在跑,先不清"; exit 1; }
    drop "$W/target" "$W/cargo" "$W/src" "$W/eng" "$W/ts"; echo "清好了。帳本和收據在 ${W}/run 和 ${W}/try";;
  *) sed -n 2,13p "$0"; exit 2;;
esac
