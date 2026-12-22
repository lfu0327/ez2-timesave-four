#!/bin/bash
# aib preview.27 整包測試(68167a1f),在一台測試 Mac 上跑一次。2026-12-23。
#   開跑   bash aib27-suite.sh
#   看進度 bash aib27-suite.sh look     (只讀)
#   停     bash aib27-suite.sh stop     (只停這支自己開的)
#   清     bash aib27-suite.sh clean    (跑完、收據收走以後;只清這支自己建的夾)
# 只在自己新建的夾裡做事。不改設定、不裝東西、不停別人的程式、不用 sudo。
# 這是 Andy 12-23 00:17「可以,換版後再跑」的例外裡「換版前還是要做」的那一項;安全席不同意先換版。
set -u
F=68167a1f2823292ea7acaaa8d7278bca0df49e15
BR=claude/relay-auto-continue-1222-final
URL=https://github.com/ez2app/ez2-aib.git
MODEL="Mac mini"                 # 定好的那台是 Mac mini;不是就不跑(不在 Andy 平常用的 Mac 上編)
NEED_GB=65; LOW_GB=10; JOBS=3    # 16 GB 記憶體:編 aibd 一個就要約 4 GB,同時最多 3 個
STUCK=2400                       # 測試 40 分鐘沒有新的一行就當卡住
REAL=$HOME
W="$REAL/aib27-suite-68167a1f"
TC="${RUSTUP_HOME:-$REAL/.rustup}/toolchains/1.99.1-aarch64-apple-darwin/bin"
RP="$TC:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
LEASE="$REAL/.ez2-aib/state/host-lease.json"
RID=aib27-suite-68167a1f
now() { date '+%m-%d %H:%M:%S'; }
drop() {  # 只刪這支自己建的:名字要對、是真的夾、不是連結
  for x in "$@"; do
    case "$x" in "$REAL/aib27-suite-68167a1f/target"|"$REAL/aib27-suite-68167a1f/cargo"|"$REAL/aib27-suite-68167a1f/src"|/*/tmp.??????*|/*/aibd-harness-home?*) ;; *) echo "不刪 ${x}"; continue;; esac
    [ -d "$x" ] && [ ! -L "$x" ] && [ -O "$x" ] && rm -rf -- "${x:?}"
  done
}
gb() { df -g "$REAL" | awk 'NR==2{print $4}'; }

busy() {  # 有刀、測試、編譯、走查在跑就印出來
  ps -axo pid=,etime=,comm= | awk '{c=$0;sub(/^ *[0-9]+ +[^ ]+ +/,"",c);n=split(c,a,"/");if(a[n]~/^(cargo|cargo-clippy|clippy-driver|rustc|rustdoc|aib-knife|aib-xtask|aib-lease|aib-accept.*|Google Chrome for Testing|chromedriver)$/)print "  "$1" 已跑 "$2" "a[n]}'
  ps -axo pid=,etime=,args= | awk '/(knife\.py|knives-[^ ]*\.sh|\/deps\/[a-z_]+-[0-9a-f]+)/&&!/awk/{print "  "$1" 已跑 "$2" 刀檔或測試"}'
}

look() {
  [ -d "$W" ] || { echo "還沒開跑過。"; return 0; }
  tail -n 3 "$W/progress.txt" 2>/dev/null
  if [ -f "$W/receipt.txt" ]; then echo; cat "$W/receipt.txt"
  elif [ -f "$W/pid" ] && kill -0 "$(cat "$W/pid")" 2>/dev/null; then echo "(還在跑)"
  else echo "沒在跑,也沒有收據:中途斷了。把上面和 ${W}/run.out 最後幾行貼回來。"; fi
}

start() {
  stop() { echo "沒有開跑:$1"; exit 1; }
  [ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || stop "不是 Apple 晶片的 Mac"
  M=$(system_profiler -json SPHardwareDataType 2>/dev/null | sed -n 's/.*"machine_name" *: *"\([^"]*\)".*/\1/p')
  [ "$M" = "$MODEL" ] || stop "這台是「${M}」,不是定好的 ${MODEL}。請確認是不是連到第一台"
  [ "$(id -u)" != 0 ] || stop "不要用 sudo"
  [ -f "$0" ] || stop "請先把檔存到那台,再用 bash 檔名 跑"
  [ ! -e "$W" ] || stop "已經有 ${W}。看進度用 look"
  B=$(busy); [ -z "$B" ] || { echo "$B"; stop "有人在用,等它跑完再來,不要關它"; }
  if ps -axo comm= | awk -F/ '$NF=="aibd"' | grep -q .; then stop "這台有 aibd 在跑,跑前跑後會比不出來。先不要關,告訴我們"; fi
  G=$(gb); [ "$G" -ge "$NEED_GB" ] || stop "只剩 ${G} GB,要 ${NEED_GB} GB"
  [ -x "$TC/cargo" ] && [ -x "$TC/cargo-clippy" ] || stop "少 Rust 1.99.1 或 clippy"
  xcode-select -p >/dev/null 2>&1 || stop "少 Command Line Tools"
  for t in git python3 node curl; do PATH="$RP" command -v "$t" >/dev/null || stop "少 ${t}"; done
  [ "$(ps -o pri= -p $$ | tr -d ' ')" -gt 4 ] || stop "這個視窗在背景層級,有一支測試一定會紅。請在一般終端機開"
  mkdir "$W" || stop "建不了 ${W}"
  echo "$RID" > "$W/.mine"; cp "$0" "$W/suite.sh"; : > "$W/progress.txt"
  nohup /usr/bin/caffeinate -i -m -s /bin/bash "$W/suite.sh" __run > "$W/run.out" 2>&1 < /dev/null &
  sleep 2
  echo "開跑了(${MODEL},剩 ${G} GB)。關掉視窗、斷線都會繼續。"
  echo "看進度:bash \"$W/suite.sh\" look"
}

# ---------------------------------------------------------------- 背景真正在跑的
say() { echo "$(now)  $*" >> "$W/progress.txt"; }
iso() {  # 乾淨環境:只留下面這些,其他變數(含 AIB_COLLAB_REMOTE、EZ2_*、AIBD_*、TZ)一個都不帶
  env -i PATH="$RP" HOME="$T" USERPROFILE="$T" USER="$(id -un)" LOGNAME="$(id -un)" SHELL=/bin/zsh LANG=en_US.UTF-8 \
    ${TMPDIR:+TMPDIR="$TMPDIR"} CARGO_HOME="$W/cargo" RUSTUP_HOME="${RUSTUP_HOME:-$REAL/.rustup}" \
    CARGO_TARGET_DIR="$W/target" CARGO_BUILD_JOBS="$JOBS" CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never \
    CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTFLAGS="-D warnings" GIT_TERMINAL_PROMPT=0 "$@"
}
count() {  # 測試紀錄 → 過 紅 略過 有結果的程式數 開過的程式數
  awk '/^ +(Running|Doc-tests) /{r++} /^test result: /{d++;for(i=1;i<=NF;i++){if($i=="passed;")p+=$(i-1);if($i=="failed;")f+=$(i-1);if($i=="ignored;")g+=$(i-1)}} END{print p+0,f+0,g+0,d+0,r+0}' "$W/test.log" 2>/dev/null || echo 0 0 0 0 0
}
stage() {  # 名字 紀錄檔 上限秒 指令…:自己一組,每分鐘記一行;空間不夠、卡住、要求停就只停這一組
  local name=$1 log=$2 max=$3 t0 t1 k=0 why="" rc; shift 3
  say "開始 ${name}"; t0=$(date +%s); : > "$log"; echo "$(date +%s)" > "$W/t"
  set -m; "$@" > "$log" 2>&1 < /dev/null & local p=$!; set +m
  while kill -0 "$p" 2>/dev/null; do
    sleep 5; k=$((k+1)); t1=$(date +%s)
    if [ -e "$W/stop" ]; then why="有人要求停"
    elif [ "$(gb)" -lt "$LOW_GB" ]; then why="空間剩不到 ${LOW_GB} GB"
    elif [ $((t1-t0)) -gt "$max" ]; then why="超過 $((max/60)) 分鐘"
    elif [ $((t1-$(stat -f %m "$log"))) -gt "$STUCK" ]; then why="$((STUCK/60)) 分鐘沒有新的輸出"; fi
    if [ -n "$why" ]; then say "停下 ${name}:${why}"; kill -TERM -- "-$p" 2>/dev/null; sleep 5; kill -KILL -- "-$p" 2>/dev/null; wait "$p" 2>/dev/null; WHY="${name}:${why}"; return 99; fi
    if [ $((k%12)) = 0 ]; then
      if [ "$name" = "跑整包測試" ]; then set -- $(count); say "${name}:程式 $5 / ${TOTAL:-?},過 $1,紅 $2,剩 $(gb) GB"
      else say "${name}:$(( (t1-t0)/60 )) 分,$(tail -n 1 "$log" | cut -c1-60),剩 $(gb) GB"; fi
    fi
  done
  wait "$p"; rc=$?; say "結束 ${name}:代碼 ${rc},$(( ($(date +%s)-t0)/60 )) 分"; return $rc
}
snap() {  # 記檔名、時間、大小、雜湊,不記內容
  python3 -I - "$1" "$REAL" <<'P'
import hashlib,json,os,stat,sys
out,home=sys.argv[1:]; rows={}; bad=0
for r in ('.ez2-aib','Library/Application Support/app.Ez2.AIB','Library/LaunchAgents','.claude','.codex','.copilot','.gemini','.grok'):
    top=os.path.join(home,r); rows[r]='有' if os.path.isdir(top) else '沒有'
    for d,ds,fs in os.walk(top):
        for n in ds+fs:
            p=os.path.join(d,n); k=os.path.relpath(p,home)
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
cmp_home() {
  python3 -I - "$W/before.json" "$W/after.json" "$W/changed.txt" <<'P'
import json,sys
a,b=(json.load(open(x)) for x in sys.argv[1:3]); A,B=a['rows'],b['rows']
ch=[k for k in sorted(set(A)|set(B)) if A.get(k)!=B.get(k)]
lease=[k for k in ch if k in('.ez2-aib','.ez2-aib/state') or k.startswith(('.ez2-aib/state/host-lease.json','.ez2-aib/state/lease'))]
rest=[k for k in ch if k not in lease]; mine=[k for k in rest if k.startswith(('.ez2-aib','Library/'))]
open(sys.argv[3],'w').write(''.join('%s\t%s\n'%('新增' if k not in A else '不見' if k not in B else '改過',k) for k in rest))
print('%d %d %d'%(len(mine),len(rest)-len(mine),a['bad']+b['bad']))
P
}
probe() { launchctl list 2>/dev/null | grep -c 'aibd.agyhands.probe'; }
unlease() {
  [ "${GOT:-0}" = 1 ] || return 0
  ( cd "$W/src" && env -i PATH="$RP" HOME="$T" LANG=en_US.UTF-8 PYTHONDONTWRITEBYTECODE=1 AIB_HOST_LEASE_FILE="$LEASE" python3 aib/cli.py lease release --run-id "$RID" ) >> "$W/lease.txt" 2>&1 \
    && echo "租約:還了" || echo "租約:沒還成,這支結束後會自動算失效"
}
finish() {
  set -- $(count); local p=$1 f=$2 g=$3 d=$4 r=$5 hw="沒比" v
  if [ -f "$W/before.json" ]; then snap "$W/after.json" && hw=$(cmp_home); fi
  local lz; lz=$(unlease)
  if [ "$hw" = "沒比" ]; then hc="沒比"; else set -- $hw; hc="aib 的夾和開機項目 $1 處不同,登入的夾 $2 處不同,讀不到 $3 個"; HM=$1; fi
  v="沒過"
  if [ -n "${WHY:-}" ]; then v="沒跑完(${WHY})"
  elif [ "${C_RC:-1}" = 0 ] && [ "${T_RC:-1}" = 0 ] && [ "${N_RC:-1}" = 0 ] && [ "$f" = 0 ] && [ "$d" -gt 0 ] && [ "$d" -ge "$r" ] && [ "${HM:-1}" = 0 ] && [ "$(probe)" = 0 ]; then v="全過"; fi
  local left; left=$(find "$T" -name book.json 2>/dev/null | wc -l | tr -d ' ')
  { echo "== preview.27 整包測試收據 =="
    echo "結論:${v}"
    echo "提交:$(git -C "$W/src" rev-parse HEAD 2>/dev/null)  樹:$(git -C "$W/src" rev-parse 'HEAD^{tree}' 2>/dev/null)  改過的檔:$(git -C "$W/src" status --porcelain 2>/dev/null | wc -l | tr -d ' ')"
    echo "clippy:代碼 ${C_RC:-沒跑}"
    echo "整包:代碼 ${T_RC:-沒跑};過 ${p},紅 ${f},標明略過 ${g};開了 ${r} 支程式,有結果 ${d} 支"
    echo "沒有網頁的 static_files:代碼 ${N_RC:-沒跑}"
    echo "紅的名單:"
    awk '/^ +(Running|Doc-tests) /{b=$0;sub(/^ +(Running|Doc-tests) /,"",b);sub(/ \(.*/,"",b)} /^test .* FAILED$/{n=$0;sub(/^test /,"",n);sub(/ \.\.\. FAILED$/,"",n);print "  "b" :: "n}' "$W/test.log" 2>/dev/null | sort -u
    awk '/^error: [0-9]+ targets? failed:/{p=1;next} p&&/^    `/{print "  沒過的程式"$0} p&&!/^    `/{p=0}' "$W/test.log" 2>/dev/null
    echo "跑前跑後(真的家目錄):${hc};檔名在 changed.txt"
    echo "乾淨家目錄裡的帳號簿:${left} 個(要 0)"
    echo "launchctl 測試用的小工作:跑前 ${P0:-?},跑後 $(probe)(要 0)"
    echo "擋不到的:換家目錄擋不到鑰匙圈和 launchctl;the_hands_hold 會真的放一個小工作再移除"
    echo "Homebrew bash:$([ -x /opt/homebrew/bin/bash ] && echo 有 || echo '沒有(ps_eww_reads_no_ticket_from_the_sheet_or_the_client 會紅在環境)')"
    echo "設定:RUSTFLAGS=-D warnings;除錯資訊=0;同時編 ${JOBS};環境只帶必要的"
    echo "$(sw_vers -productVersion) $(uname -m);$("$TC/rustc" --version);clt $(pkgutil --pkg-info=com.apple.pkg.CLTools_Executables 2>/dev/null | awk '/^version/{print $2}');node $(PATH="$RP" node --version)"
    echo "開始 ${S0};結束 $(now);編譯檔最多 ${TMAX:-?} GB;現在剩 $(gb) GB"
    echo "$lz"
    ( cd "$W" && shasum -a 256 clippy.log test.log noweb.log changed.txt 2>/dev/null | cut -c1-16,65- )
    echo "紀錄寫法:維護者這次的例外,安全席不同意;這張只證明這個提交在這台 Mac 的整包測試,不是刀的憑證,也不是換版許可。"
  } > "$W/receipt.tmp"; mv "$W/receipt.tmp" "$W/receipt.txt"
  # 只清自己這次建的:乾淨家目錄、測試留在暫存夾的假家目錄;全過才連編譯檔一起清
  drop "$T"
  find "${TMPDIR:-/tmp}" -maxdepth 1 -type d -user "$(id -un)" -name 'aibd-harness-home*' -newer "$W/.mine" -print 2>/dev/null | while IFS= read -r x; do drop "$x"; done
  [ "$v" != "全過" ] || drop "$W/target" "$W/cargo"
  say "完成:${v}"
}
run() {
  echo $$ > "$W/pid"; S0=$(now); WHY=""; GOT=0
  T=$(cd "$(mktemp -d)" && pwd -P) || exit 1
  trap finish EXIT; trap 'WHY="被外面停掉"; exit 1' TERM INT
  P0=$(probe)
  WHY="下載原始碼沒成"
  say "下載原始碼"
  iso git clone -q --branch "$BR" "$URL" "$W/src" >> "$W/clone.log" 2>&1 || exit 1
  cd "$W/src" && iso git checkout -q --detach "$F" && [ "$(git rev-parse HEAD)" = "$F" ] && [ -z "$(git status --porcelain)" ] || { WHY="提交不對"; exit 1; }
  B=$(busy); [ -z "$B" ] || { echo "$B" >> "$W/progress.txt"; WHY="開跑前有人開始用這台"; exit 1; }
  WHY=""; stage "編租約工具" "$W/lease-build.log" 1200 iso cargo build --locked -p aib-lease || { WHY=${WHY:-租約工具編不過}; exit 1; }
  env -i PATH="$RP" HOME="$T" AIB_HOST_LEASE_FILE="$LEASE" "$W/target/debug/aib-lease" acquire --owner aib27 --what "preview.27 整包測試" --run-id "$RID" --pid $$ --ttl 28800 --exclusive >> "$W/lease.txt" 2>&1 \
    || { WHY="租約拿不到,別人在用"; exit 1; }
  GOT=1; say "租約拿到"
  snap "$W/before.json" || { WHY="跑前記錄做不出來"; exit 1; }
  stage "clippy" "$W/clippy.log" 7200 iso cargo clippy --workspace --all-targets --locked -- -D warnings; C_RC=$?; [ "$C_RC" != 99 ] || exit 1
  stage "編測試" "$W/build.log" 14400 iso cargo test --workspace --locked --no-run; X=$?; [ "$X" != 99 ] || exit 1
  [ "$X" = 0 ] || { WHY="測試編不過,看 build.log"; exit 1; }
  TOTAL=$(grep -c 'Executable ' "$W/build.log"); TMAX=$(du -sk "$W/target" | awk '{printf "%.0f",$1/1048576}'); say "編好 ${TOTAL} 支,編譯檔 ${TMAX} GB"
  stage "跑整包測試" "$W/test.log" 18000 iso cargo test --workspace --locked --no-fail-fast; T_RC=$?; [ "$T_RC" != 99 ] || exit 1
  stage "沒有網頁的 static_files" "$W/noweb.log" 3600 iso cargo test -p aibd --locked --no-default-features --test static_files; N_RC=$?; [ "$N_RC" != 99 ] || exit 1
}
mine() { [ -d "$W" ] && [ ! -L "$W" ] && [ "$(cat "$W/.mine" 2>/dev/null)" = "$RID" ]; }
case "${1:-start}" in
  start) start;; look) look;; __run) run;;
  stop) mine && : > "$W/stop" && echo "已要求停,十幾秒內只停這支自己開的,再用 look 看";;
  clean) mine || { echo "沒有這支建的夾"; exit 1; }
    if [ -f "$W/pid" ] && kill -0 "$(cat "$W/pid")" 2>/dev/null; then echo "還在跑,先不清"; exit 1; fi
    echo "會清:${W} 裡的 target、cargo、src(紀錄和收據留著)"; drop "$W/target" "$W/cargo" "$W/src"
    N="${W}-$(date +%m%d%H%M%S)"; mv "$W" "$N" && echo "清好了,紀錄在 ${N}";;
  *) echo "用法:bash aib27-suite.sh [look|stop|clean]"; exit 2;;
esac
