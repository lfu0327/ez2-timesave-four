#!/bin/bash
# 引擎不排的刀(61d4a436):工作流程裡的 690 把、指令黏字的 72 把、自己跑的刀檔 27 把,共 789 把。只在一台測試 Mac 跑。
#   那台的大跑(aib28-knives.sh)跑完以後才開始;引擎用大跑那一份,不重編。
#   開始 bash aib28-rest.sh start 本倉提交      看 look      停 stop      停了、查完接著跑 go-on
#   「兩次都沒結果」的,原因修好後 again,再 go-on      第一次編超過 15 分鐘  jobs 8
#   收結果 pack       清 clean(只清編譯和下載的)
# 只在自己新建的夾裡做事。不用 sudo、不改設定、不停別人的程式。有人在用就等,不搶。
# 這一輪的例外和條件看 lists/after-swap/words-61d4a436.txt
case "${1:-}" in start) echo '還不能開跑:刀單還沒審,或這是中間的底'; exit 1;; esac # 鎖
set -u
F=61d4a4363be2271ff4d055f26b295475aef1a062; FB=claude/pv28-1223
AIB=https://github.com/ez2app/ez2-aib.git; TSF=https://github.com/lfu0327/ez2-timesave-four.git; TSB=claude/project-thread-eqqimm
IDS=lists/after-swap/other-61d4a436.tsv
NEED_GB=40; START_GB=33; LOW_GB=8       # 引擎開一批要 17 GB,再留 15 GB
REAL=$HOME; W="$REAL/aib28r"; RID=aib28-rest-61d4a436; BIG="$REAL/aib28k"
TC="${RUSTUP_HOME:-$REAL/.rustup}/toolchains/1.99.1-aarch64-apple-darwin/bin"
RP="$TC:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
LEASE="$REAL/.ez2-aib/state/host-lease.json"

gb() { df -g "$REAL" | awk 'NR==2{print $4}'; }
sha() { shasum -a 256 "$1" 2>/dev/null | awk '{print $1}'; }
is64() { [ "${#1}" = 64 ] && case "$1" in *[!0-9a-f]*) false;; esac; }
mine() { [ -d "$W" ] && [ ! -L "$W" ] && [ "$(cat "$W/.mine" 2>/dev/null)" = "$RID" ]; }
alive() {  # 編號在,而且真的是這支(重開機後編號可能換成別人的)
  [ -f "$W/pid" ] && ps -ww -o args= -p "$(cat "$W/pid")" 2>/dev/null | grep -qF "$W/knives.sh"
}
say() { echo "$(date '+%m-%d %H:%M:%S')  $*" >> "$W/log.txt"; }
drop() {  # 只刪這支自己建的
  for x in "$@"; do
    case "$x" in "$REAL/aib28r/src"|"$REAL/aib28r/ts"|"$REAL/aib28r/target"|"$REAL/aib28r/cargo"|/*/tmp.??????*) ;; *) echo "不刪 ${x}"; continue;; esac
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
  REAL=${AIB27K_REAL:?}; W="$REAL/aib28r"; LEASE="$REAL/.ez2-aib/state/host-lease.json"; T=$HOME; d=$2; n=$(basename "$d")
  case "$1" in
    before)
      B=$(busy); [ -z "$B" ] || { echo "有人在用:"; echo "$B"; exit 75; }
      G=$(gb); [ "$G" -ge "$START_GB" ] || { echo "只剩 ${G} GB,要 ${START_GB} GB"; exit 1; }
      [ "$(git -C "$W/src" rev-parse HEAD)" = "$F" ] && [ -z "$(git -C "$W/src" status --porcelain)" ] || { echo "原始碼不是乾淨的 61d4a436"; exit 1; }
      ( cd "$W/src" && lease "$W/bin/aib-lease" acquire --owner aib28 --what "preview.28 引擎不排的刀 $n" --run-id "$RID" --pid "$PPID" --ttl 43200 --exclusive ); r=$?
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
big() {  # 大跑那一份引擎還在,而且沒被動過
  [ -f "$BIG/bin/SHA256SUMS" ] && ( cd "$BIG/bin" && shasum -a 256 -c SHA256SUMS >/dev/null 2>&1 )
}
start() {
  no() { echo "沒有開始:$1"; exit 1; }
  C=${1:-}
  [ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || no "不是 Apple 晶片的 Mac"
  [ "$(id -u)" != 0 ] || no "不要用 sudo"
  [ -f "$0" ] || no "請先存成檔再跑"
  [ "${#C}" = 40 ] && case "$C" in *[!0-9a-f]*) false;; esac || no "要給本倉的完整提交"
  [ ! -e "$W" ] || no "已經有 ${W}。看進度用 look,接著跑用 go-on"
  if [ -f "$BIG/pid" ] && ps -ww -o args= -p "$(cat "$BIG/pid")" 2>/dev/null | grep -qF "$BIG/knives.sh"; then no "這台的大跑還在(可能在等時段),等它跑完"; fi
  big || no "這台沒有大跑那一份引擎(${BIG}/bin)。先跑大跑,這些刀要用同一份"
  tail -n 1 "$BIG/log.txt" 2>/dev/null | grep -qE '這台全部算數|這台跑完' && [ "$(cat "$BIG/phase" 2>/dev/null)" = full ] || no "這台的大跑還沒跑完(看 bash ${BIG}/knives.sh look)"
  B=$(busy); [ -z "$B" ] || { echo "$B"; no "有人在用,等它跑完再來,不要關它"; }
  G=$(gb); [ "$G" -ge "$NEED_GB" ] || no "只剩 ${G} GB,要 ${NEED_GB} GB"
  [ -x "$TC/cargo" ] || no "少 Rust 1.99.1"
  xcode-select -p >/dev/null 2>&1 || no "少 Command Line Tools"
  for t in git python3 node perl jq; do PATH="$RP" command -v "$t" >/dev/null || no "少 ${t}"; done
  case "$(readlink /etc/localtime)" in */Asia/Taipei) ;; *) no "時區不是台北";; esac
  ( ulimit -S -n 4096 ) 2>/dev/null || no "開檔上限調不到 4096(現在 $(ulimit -n),最高 $(ulimit -H -n))"
  [ "$(ps -o pri= -p $$ | tr -d ' ')" -gt 4 ] || no "這個視窗在背景層級,請在一般終端機開"
  mkdir "$W" "$W/bin" || no "建不了 ${W}"
  echo "$RID" > "$W/.mine"; cat "$BIG/lane" > "$W/lane"; echo "$C" > "$W/ts-commit"; cat "$BIG/jobs" > "$W/jobs" 2>/dev/null || echo 4 > "$W/jobs"; cp "$0" "$W/knives.sh"; : > "$W/log.txt"
  spin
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
tools() {
  [ -f "$W/bin/SHA256SUMS" ] && ( cd "$W/bin" && shasum -a 256 -c SHA256SUMS >/dev/null 2>&1 ) && return 0
  big || { say "大跑那一份引擎不在了,或被動過"; return 1; }
  cp "$BIG/bin/aib-xtask" "$BIG/bin/aib-knife" "$BIG/bin/aib-lease" "$W/bin/" || return 1
  say "編監看程式"
  ( cd "$W/ts/tools/knife-watch" && iso CARGO_TARGET_DIR="$W/target" cargo build -q --locked ) && cp "$W/target/debug/knife-watch" "$W/bin/" || return 1
  drop "$W/target"
  ( cd "$W/bin" && shasum -a 256 aib-xtask aib-knife aib-lease knife-watch > SHA256SUMS )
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
  R="$W/run"; mkdir -p "$R"
  ( while sleep 60 && kill -0 $$ 2>/dev/null; do g=$(gb); [ "$g" -ge "$LOW_GB" ] || echo "空間剩不到 ${LOW_GB} GB" > "$R/stop"; done ) & G1=$!
  iso "$W/bin/knife-watch" rest --xtask "$W/bin/aib-xtask" --knife "$W/bin/aib-knife" --repo "$W/src" --commit "$F" --host "Mac-$(cat "$W/lane")" \
    --ids "$W/ts/$IDS" --controls "$W/ts/lists/after-swap/controls" --out "$R" --words "$W/ts/lists/after-swap/words-61d4a436.txt" --hook "$W/knives.sh"; r=$?
  case $r in 0) say "這支全部算數(還要 knife-watch total 每個夾一起對過才算)";; 1) say "跑完,有要人看的";; 3) say "停著,原因在下面";; *) say "停:代碼 $r,看 run.out 最後幾行";; esac
}
look() {
  mine || { echo "還沒開跑過。"; return 0; }
  R="$W/run"; echo "引擎不排的刀,$(alive && echo 在跑 || echo 沒在跑),剩 $(gb) GB"
  tail -n 2 "$W/log.txt"; tail -n 4 "$R/progress.txt" 2>/dev/null
  if [ -f "$R/order.tsv" ]; then "$W/bin/knife-watch" rest-look "$R"; else echo "還在準備,一把都還沒跑"; fi
  [ ! -f "$R/STOPPED" ] || echo "停的原因:$(cat "$R/STOPPED")"
}
case "${1:-}" in
  start) shift; start "$@";; __run) run;; __hook) shift; hook "$@";; look) look;;
  stop) mine || { echo "還沒開跑過"; exit 1; }; mkdir -p "$W/run" && echo "有人用 stop 按了停" > "$W/run/stop" && echo "已要求停,只停這支自己開的;幾秒後用 look 看";;
  go-on) mine || { echo "還沒開跑過"; exit 1; }; ! alive || { echo "還在跑"; exit 1; }; R="$W/run"
    [ ! -f "$R/STOPPED" ] || { echo "上次停的原因:$(cat "$R/STOPPED")"; mv "$R/STOPPED" "$R/STOPPED.$(date +%m%d%H%M%S)"; }
    rm -f -- "${R:?}/stop"; spin;;
  again) mine || { echo "還沒開跑過"; exit 1; }; ! alive || { echo "還在跑"; exit 1; }; t=$(date +%m%d%H%M%S)   # 沒結果的重數、沒過的刀檔重跑;沒咬到過的不會被放掉
    for x in tries.tsv scripts.tsv; do [ ! -f "$W/run/$x" ] || mv "$W/run/$x" "$W/run/$x.$t"; done; echo "記好了,接著用 go-on";;
  jobs) mine || exit 1; case "${2:-}" in [1-9]|1[0-6]) echo "$2" > "$W/jobs"; echo "下次開跑起,同時編 $2 個";; *) echo "要 1 到 16"; exit 2;; esac;;
  pack) mine || exit 1; P="$REAL/aib28r-$(date +%m%d%H%M).tgz"; tar czf "$P" -C "$W" run log.txt bin/SHA256SUMS && echo "$P sha256 $(sha "$P")";;
  clean) mine || { echo "沒有這支建的夾"; exit 1; }; ! alive || { echo "還在跑,先不清"; exit 1; }
    drop "$W/target" "$W/cargo" "$W/src" "$W/ts"; echo "清好了。帳本和收據在 ${W}/run";;
  *) sed -n 2,8p "$0"; exit 2;;
esac
