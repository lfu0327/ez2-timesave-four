#!/bin/bash
# 28 整包紅了 8 支:在原來那台測試 Mac 上單獨重驗,全綠才接著編正式版。2026-12-23。這不是整包過,也不是換版許可。
#   開跑   bash aib28-diag.sh start <整包的40碼> <只改考題的40碼> <包的完整路徑,有兩包就用逗號> <包的sha256,同順序> <檔數/加/減> <要寫進收據的字.txt>
#          (同一夾要有 aib28-release.sh)
#   看進度 bash ~/aib28-diag3-<整包前10碼>/diag.sh look     (只讀;正式版的進度也在這裡)
#   停     同上 stop     (只停重驗;正式版開始編以後不歸這裡停)
#   清     同上 clean    (收據收走以後;只清這支自己建的編譯夾和那個包;紀錄、來源留著)
# 甲:原來編好的 aib-xtask,suite_run 五支在乾淨環境跑一輪(原環境會紅的對照在雲端 Linux 做過,收據引用)。
# 乙:只改考題的那一版,自己編紅的那三支,perm_raise 5 次、另外兩支各 1 次。紅的名字從整包的收據讀,不寫在這裡。
# 丙:八支全綠、家目錄沒變,才用 aib28-release.sh 編整包那個提交(不是只改考題的)的正式版。有一支不綠就停,不編。
# 整包的夾只讀:來源、紀錄、收據不動,也不重編。不改設定、不裝東西、不用 sudo、不停別人的程式。
set -u; export LC_ALL=C GIT_OPTIONAL_LOCKS=0   # 紀錄裡可能有被切斷的中文字;看原來的來源時不寫它的索引
D=$(cd "$(dirname "$0")" 2>/dev/null && pwd -P)
if [ -f "$D/want" ]; then { read -r F; read -r N; read -r BF; read -r BS; read -r ST; } < "$D/want"; else F=${2:-}; N=${3:-}; BF=${4:-}; BS=${5:-}; ST=${6:-}; fi; NT=${7:-}
hex() { [ "${#1}" = "$2" ] && case "$1" in *[!0-9a-f]*) return 1;; esac; }
hex "$F" 40 || { sed -n 2,7p "$0"; exit 2; }
S10=$(printf %.10s "$F"); NOFILE=4096
RS=2fdf3b8910689ef1a34881aac0dcbfbed3d6bceb3ec5e82143006b18837afe88   # 同一夾的 aib28-release.sh 要是這一份
MODEL="Mac mini"; LOW_GB=8; JOBS=3; STUCK=1500
REAL=$HOME
O="$REAL/aib28-suite-$S10"; W="$REAL/aib28-diag3-$S10"; R="$REAL/aib28-release-$S10"
TC="${RUSTUP_HOME:-$REAL/.rustup}/toolchains/1.99.1-aarch64-apple-darwin/bin"
RP="$TC:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
LEASE="$REAL/.ez2-aib/state/host-lease.json"
RID=aib28-diag3-$S10
now() { date '+%m-%d %H:%M:%S'; }
reds() {  # 整包收據「紅的名單」:「程式<TAB>名字」
  sed -n '/^紅的名單:$/,/^跑前跑後/p' "$O/receipt.txt" | awk '/^  .* :: /{sub(/^  /,"");sub(/ :: /,"\t");print}' | sort -u
}
packs() {  # 每一包都在、都是完整路徑、sha256 都對;不對就印原因
  local i=1 b h; case ",$BF,$BS," in *,,*|*[!A-Za-z0-9_./,-]*) echo "包的路徑或 sha256 有空欄、空白或怪字"; return 1;; */aib28-dg/*|*/aib28-dg2/*|*/aib28-diag*) echo "包要先複製到這一輪的新夾,不能直接用舊夾裡的"; return 1;; esac
  [ "$(echo "$BF" | tr -cd ,)" = "$(echo "$BS" | tr -cd ,)" ] || { echo "包和 sha256 的個數不一樣"; return 1; }
  while b=$(echo "$BF," | cut -d, -f$i); [ -n "$b" ]; do h=$(echo "$BS," | cut -d, -f$i); i=$((i+1))
    case "$b" in /*) ;; *) echo "包要給完整路徑:${b}"; return 1;; esac
    hex "$h" 64 && [ -f "$b" ] && [ ! -L "$b" ] && [ "$(shasum -a 256 "$b" | cut -c1-64)" = "$h" ] || { echo "包不在,或 sha256 不對(${b})"; return 1; }
  done
}
times() { [ "$1" = perm_raise ] && echo 5 || echo 1; }
drop() {  # 只刪這支自己建的:名字要對、是真的夾、不是連結
  for x in "$@"; do
    case "$x" in "$W/target"|"$W/src"|/*/tmp.??????*) ;; *) echo "不刪 ${x}"; continue;; esac
    [ -d "$x" ] && [ ! -L "$x" ] && [ -O "$x" ] && rm -rf -- "${x:?}"
  done
}
gb() { df -g "$REAL" | awk 'NR==2{print $4}'; }
busy() {  # 有刀、測試、編譯、走查在跑就印出來
  ps -axwwo pid=,etime=,comm= | awk '{c=$0;sub(/^ *[0-9]+ +[^ ]+ +/,"",c);n=split(c,a,"/");if(a[n]~/^(cargo|cargo-clippy|clippy-driver|rustc|rustdoc|aib-knife|aib-xtask|aib-lease|aib-accept.*|Google Chrome for Testing|chromedriver)$/)print "  "$1" 已跑 "$2" "a[n]}'
  ps -axwwo pid=,etime=,args= | awk '/(knife\.py|knives[^ ]*\.sh|\/deps\/[a-z_]+-[0-9a-f]+)/&&!/awk/{print "  "$1" 已跑 "$2" 刀檔或測試"}'
}
look() {
  [ -d "$W" ] || { echo "還沒開跑過。"; return 0; }
  tail -n 3 "$W/progress.txt" 2>/dev/null
  if [ -f "$W/receipt.txt" ]; then echo; cat "$W/receipt.txt"; [ ! -f "$W/rel.txt" ] || { echo; if [ -d "$R" ]; then bash "$W/rel/release.sh" look "$F"; else cat "$W/rel.txt"; fi; }
  elif [ -f "$W/pid" ] && kill -0 "$(cat "$W/pid")" 2>/dev/null; then echo "(還在跑)"
  else echo "沒在跑,也沒有收據:中途斷了。把上面和 ${W}/run.out 最後幾行貼回來。"; fi
}

start() {
  stop() { echo "沒有開跑:$1"; exit 1; }
  [ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || stop "不是 Apple 晶片的 Mac"
  M=$(system_profiler -json SPHardwareDataType 2>/dev/null | sed -n 's/.*"machine_name" *: *"\([^"]*\)".*/\1/p')
  [ "$M" = "$MODEL" ] || stop "這台是「${M}」,不是定好的 ${MODEL}"
  [ "$(id -u)" != 0 ] || stop "不要用 sudo"
  [ -f "$0" ] || stop "請先把檔存到那台,再用 bash 檔名 跑"
  [ ! -e "$W" ] || stop "已經有 ${W}。看進度用 look;不重跑"
  [ "$(cat "$O/.mine" 2>/dev/null)" = "aib28-suite-$S10" ] && [ -f "$O/receipt.txt" ] && [ -d "$O/target/debug/deps" ] || stop "整包那個夾不在,或編好的程式清掉了(${O})"
  [ "$(git -C "$O/src" rev-parse HEAD 2>/dev/null)" = "$F" ] && [ -z "$(git -C "$O/src" status --porcelain 2>&1)" ] || stop "整包的來源不是 ${F},或有改過"
  hex "$N" 40 && [ -n "$BF" ] || stop "只改考題的那一版要給 40 碼、包的路徑、包的 sha256"
  X=$(packs) || stop "$X"
  case "$ST" in *[!0-9/]*|"") stop "少了檔數/加/減,例如 5/37/7";; esac
  [ -s "$NT" ] || stop "少了要寫進收據的那個文字檔"
  [ "$(shasum -a 256 "$D/aib28-release.sh" 2>/dev/null | cut -c1-64)" = "$RS" ] || stop "同一夾的 aib28-release.sh 不在,或不是這一份"
  X=$(bash "$D/aib28-release.sh" suite-ok "$F"); [ "$X" = 對 ] || stop "$X"
  [ ! -e "$R" ] || stop "已經有 ${R},正式版編過或編到一半"
  xcrun --show-sdk-version >/dev/null 2>&1 || stop "少 Command Line Tools"
  grep -q '^結論:沒過$' "$O/receipt.txt" || stop "整包收據的結論不是「沒過」"
  [ "$(reds | awk -F'\t' '$2~/^suite_run::tests::/{a++;next} $1~/^tests\/[a-z_]+\.rs$/{b++;next} {c++} END{print a+0"/"b+0"/"c+0}')" = 5/3/0 ] || { reds; stop "整包紅的不是 suite_run 五支加三支測試"; }
  (ulimit -S -n "$NOFILE") 2>/dev/null || stop "開檔上限調不到 ${NOFILE}"
  B=$(busy); [ -z "$B" ] || { echo "$B"; stop "有人在用,等它跑完再來,不要關它"; }
  if ps -axwwo comm= | awk -F/ '$NF=="aibd"' | grep -q .; then stop "這台有 aibd 在跑,跑前跑後會比不出來。先不要關,告訴我們"; fi
  G=$(gb); [ "$G" -ge 35 ] || stop "只剩 ${G} GB,要 35 GB"
  [ "$(ps -o pri= -p $$ | tr -d ' ')" -gt 4 ] || stop "這個視窗在背景層級。請在一般終端機開"
  mkdir "$W" && mkdir "$W/log" "$W/keep" "$W/rel" || stop "建不了 ${W}"
  echo "$RID" > "$W/.mine"; printf '%s\n' "$F" "$N" "$BF" "$BS" "$ST" > "$W/want"; cp "$0" "$W/diag.sh"; cp "$NT" "$W/note.txt"; cp "$D/aib28-release.sh" "$W/rel/release.sh"; reds > "$W/reds.tsv"; : > "$W/progress.txt"; : > "$W/runs.tsv"
  nohup /usr/bin/caffeinate -i -m -s /bin/bash "$W/diag.sh" __run > "$W/run.out" 2>&1 < /dev/null &
  sleep 2; echo "開跑了(剩 ${G} GB)。關掉視窗、斷線都會繼續。看進度:bash \"$W/diag.sh\" look"
}

# ---------------------------------------------------------------- 背景真正在跑的
say() { echo "$(now)  $*" >> "$W/progress.txt"; }
iso() {  # 和整包那次一樣的乾淨環境;編譯夾由 $TD 指
  env -i PATH="$RP" HOME="$T" USERPROFILE="$T" USER="$(id -un)" LOGNAME="$(id -un)" SHELL=/bin/zsh LANG=en_US.UTF-8 \
    ${TMPDIR:+TMPDIR="$TMPDIR"} CARGO_HOME="$O/cargo" RUSTUP_HOME="${RUSTUP_HOME:-$REAL/.rustup}" \
    CARGO_TARGET_DIR="$TD" CARGO_BUILD_JOBS="$JOBS" CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never \
    CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTFLAGS="-D warnings" GIT_TERMINAL_PROMPT=0 "$@"
}
stage() {  # 名字 紀錄檔 上限秒 指令…:自己一組;空間不夠、太久、要求停就只停這一組
  local name=$1 log=$2 max=$3 t0 t1 k=0 why="" rc; shift 3
  t0=$(date +%s); : > "$log"
  set -m; "$@" > "$log" 2>&1 < /dev/null & local p=$!; set +m; CUR=$p
  while kill -0 "$p" 2>/dev/null; do
    sleep 1; k=$((k+1)); t1=$(date +%s)
    if [ -e "$W/stop" ]; then why="有人要求停"
    elif [ $((k%10)) = 0 ] && [ "$(gb)" -lt "$LOW_GB" ]; then why="空間剩不到 ${LOW_GB} GB"
    elif [ $((t1-t0)) -gt "$max" ]; then why="超過 ${max} 秒"
    fi
    if [ -n "$why" ]; then kill -TERM -- "-$p" 2>/dev/null; sleep 3; kill -KILL -- "-$p" 2>/dev/null; wait "$p" 2>/dev/null; CUR=""; say "停下 ${name}:${why}"; WHY="${name}:${why}"; return 99; fi
    [ $((k%60)) != 0 ] || say "${name}:$(( (t1-t0)/60 )) 分,剩 $(gb) GB"
  done
  wait "$p"; rc=$?; CUR=""; return $rc
}
snap() {  # 記檔名、大小、雜湊,不記內容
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
  python3 -I - "$W/before.json" "$W/after.json" "$W/changed.txt" "$1" <<'P'
import json,sys
a,b=(json.load(open(x)) for x in sys.argv[1:3]); A,B=a['rows'],b['rows']
ch=[k for k in sorted(set(A)|set(B)) if A.get(k)!=B.get(k)]
lease=[k for k in ch if k in('.ez2-aib','.ez2-aib/state') or k.startswith(('.ez2-aib/state/host-lease.json','.ez2-aib/state/lease'))]
rest=[k for k in ch if k not in lease]; 
hourly=('.ez2-aib/logs/entry-probe.jsonl','.ez2-aib/logs/entry-probe.launchd.log','.ez2-aib/state/entry-probe/state.json')   # 每小時的開機項目自己寫的;這段時間裡真的跑過、而且只是改過,才不算
old=('.ez2-aib/logs/auto-update.log','.ez2-aib/state/auto-update-status.json')   # 這台原本就有的舊 aib 每 30 分鐘自己寫的
skip=[k for k in rest if len(A.get(k,''))==64==len(B.get(k,'')) and (k in old or (sys.argv[4]=='1' and k in hourly))]
mine=[k for k in rest if k not in skip and k.startswith(('.ez2-aib','Library/'))]
open(sys.argv[3],'w').write(''.join('%s\t%s\n'%('新增' if k not in A else '不見' if k not in B else '改過',k) for k in rest))
print('%d %d %d %d'%(len(mine),len(rest)-len(mine)-len(skip),a['bad']+b['bad'],len(skip)))
P
}
hourly() { { launchctl print "gui/$(id -u)/com.ez2.aib-entry-probe" 2>/dev/null || launchctl print "user/$(id -u)/com.ez2.aib-entry-probe" 2>/dev/null; } | awk '$1=="runs"&&$2=="="&&r==""{r=$3} $1=="pid"&&$2=="="&&p==""{p=$3} END{if(r~/^[0-9]+$/)print r,(p~/^[0-9]+$/?p:0)}'; }   # 只看:跑過幾次、現在的編號(0 = 沒在跑)
hourly_ran() {  # 次數變多,或開始時就正在跑,才印 1
  local a=$1 b=$2; [ -n "$a" ] && [ -n "$b" ] || { echo 0; return; }
  if [ "${b% *}" -gt "${a% *}" ] || { [ "${b% *}" = "${a% *}" ] && [ "${a#* }" != 0 ]; }; then echo 1; else echo 0; fi
}
load() { sysctl -n vm.loadavg 2>/dev/null | tr -d '{}' | awk '{print $1"/"$2"/"$3}'; }
unlease() {
  [ "${GOT:-0}" = 1 ] || return 0
  ( cd "$O/src" && env -i PATH="$RP" HOME="$T" LANG=en_US.UTF-8 PYTHONDONTWRITEBYTECODE=1 AIB_HOST_LEASE_FILE="$LEASE" python3 aib/cli.py lease release --run-id "$RID" ) >> "$W/lease.txt" 2>&1 \
    && echo "租約:還了" || echo "租約:沒還成,這支結束後會自動算失效"
}
keeper() {  # 考題的假資料夾跑完就不見:一邊跑一邊抄一份資料庫,紅的時候才看得到席停著還是在跑
  while :; do
    find "${TMPDIR:-/tmp}" -maxdepth 1 -type d -name '.tmp*' -user "$(id -un)" -newer "$W/mark" 2>/dev/null | while IFS= read -r x; do
      y="$x/Application Support/aibd"; [ -f "$y/aibd.sqlite" ] || continue
      z="$1/$(basename "$x")"; mkdir -p "$z" && for f in aibd.sqlite-wal aibd.sqlite aibd.sqlite-shm; do [ ! -f "$y/$f" ] || cp "$y/$f" "$z/$f" 2>/dev/null; done
    done; sleep 1
  done
}
clue() {  # 抄下來的資料庫裡:每一席最後那次是什麼狀態、提權的事件
  local n=0
  for q in "$1"/.tmp*/aibd.sqlite; do [ -f "$q" ] || continue; n=$((n+1))
    echo "    每席最後一次:$(sqlite3 "$q" "select substr(seat_id,-5)||'='||state from sessions s where rowid=(select max(rowid) from sessions where seat_id=s.seat_id)" 2>&1 | tr '\n' ' ')"
    echo "    提權的事件:$(sqlite3 "$q" "select coalesce(json_extract(payload,'\$.state'),'?')||'('||coalesce(json_extract(payload,'\$.why'),'-')||')' from events where json_extract(payload,'\$.raise_id') is not null order by global_seq" 2>&1 | tr '\n' ' ')"
  done; [ $n -gt 0 ] || echo "    資料庫沒抄到,看不出席停著還是在跑"
}
put() {  # 甲或乙 名字 第幾次 紀錄檔 代碼 前負載 開始秒
  local g=$2 r=綠 p f; p=$(awk '/^test result: /{p=f=0;for(i=1;i<=NF;i++){if($i=="passed;")p+=$(i-1);if($i=="failed;")f+=$(i-1)}} END{print p+0, f+0}' "$4"); f=${p#* }; p=${p% *}
  [ "$5" = 0 ] && [ "$f" = 0 ] && [ "$p" -gt 0 ] || r=紅; [ "$p" != 0 ] || [ "$f" != 0 ] || r=沒跑成
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$1" "$g" "$3" "$r" "$p" "$f" "$(( $(date +%s)-$7 ))" "$6" "$(load)" >> "$W/runs.tsv"; say "$1 ${g} 第 $3 次:${r}(過 ${p},紅 ${f})"
}
round() {  # 甲或乙 測試檔 第幾次:用 cargo 跑,和整包一樣的參數
  local l="$W/log/$1-$2-$3.txt" a t k rc; a=$(load); t=$(date +%s); touch "$W/mark"; mkdir -p "$W/keep/$1-$2-$3"
  k=""; [ "$2" != perm_raise ] || { keeper "$W/keep/$1-$2-$3" & k=$!; KP=$k; }
  cd "$SRC" || { WHY="來源夾不見了"; return 1; }
  stage "$1 $2 第 $3 次" "$l" 600 iso cargo test --workspace --locked --offline --test "$2"; rc=$?
  [ -z "$k" ] || { kill "$k" 2>/dev/null; wait "$k" 2>/dev/null; KP=""; }
  [ $rc != 99 ] || return 1; put "$1" "$2" "$3" "$l" "$rc" "$a" "$t"; same
}
same() {  # 自己這份來源還是那個提交、沒被改過。又重編本身沒關係:有一支編譯腳本盯著 git 的索引檔,索引一被重寫就重編,只是慢
  [ "$(git -C "$W/src" rev-parse HEAD 2>/dev/null)" = "$N" ] && [ -z "$(git -C "$W/src" status --porcelain 2>&1)" ] || { WHY="自己那份來源變了"; return 1; }
}
sr() {  # 直接開編好的那一支,不經 cargo,五支一起。乾淨環境 = 沒有整包腳本設的任何變數,訊號也恢復預設
  local l="$W/log/甲-suite_run-1.txt" a t rc x=""; touch "$W/mark"; for t in $(awk -F'\t' '$2~/^suite_run::/{print $2}' "$W/reds.tsv"); do x="$x $t"; done; a=$(load); t=$(date +%s)
  cd "$O/src/xtask" || { WHY="來源夾不見了"; return 1; }
  stage "甲 suite_run" "$l" 300 env -i PATH="$RP" HOME="$T" USER="$(id -un)" LOGNAME="$(id -un)" SHELL=/bin/zsh LANG=en_US.UTF-8 ${TMPDIR:+TMPDIR="$TMPDIR"}     CARGO_HOME="$O/cargo" RUSTUP_HOME="${RUSTUP_HOME:-$REAL/.rustup}" CARGO_MANIFEST_DIR="$O/src/xtask" /usr/bin/perl -e '$SIG{HUP}=$SIG{INT}=$SIG{QUIT}="DEFAULT"; exec @ARGV' "$XT" $x
  rc=$?; [ $rc != 99 ] || return 1; put 甲 suite_run 1 "$l" "$rc" "$a" "$t"
}
finish() {
  trap - EXIT; local hw="沒比" lz j1 j2 j3 c v; lz=$(unlease)
  if [ -f "$W/before.json" ]; then snap "$W/after.json" && hw=$(cmp_home "$(hourly_ran "${H0:-}" "$(hourly)")"); fi
  n() { awk -F'\t' -v g="$1" -v t="$2" -v r="$3" '$1==g&&$2==t&&($4==r||r==""){n++} END{print n+0}' "$W/runs.tsv"; }
  case "$hw" in "0 "*) j1="aib 的夾和開機項目沒有變";; 沒比) j1="沒比到";; *) j1="停:真的家目錄或帳本有變(${hw%% *} 處),先看 changed.txt";; esac
  j2=$(for t in $TS; do echo "${t} $(n 乙 "$t" 綠)/$(times "$t")"; done | tr '\n' ' ')
  if grep -q '^乙.*沒跑成' "$W/runs.tsv"; then j2="有一次沒跑成,不能下結論(${j2})"
  elif cut -f1-4 "$W/runs.tsv" | grep -q '^乙.*紅'; then j2="有一次沒過:停,28 不換,先查那一次(${j2})"
  elif [ "$(awk -F'\t' '$1=="乙"&&$4=="綠"{n++} END{print n+0}' "$W/runs.tsv")" != 7 ]; then j2="次數不夠,不能下結論(${j2})"
  else j2="7 次全綠(${j2})"; fi
  c=$(awk -F'\t' '$2=="suite_run"{printf "%s過%s紅%s",$4,$5,$6}' "$W/runs.tsv")
  case "$c" in 綠過5紅0) j3="環境:設了 CARGO_TARGET_DIR 就紅,拿掉就全綠(這台一輪、雲端 3 次)。不是產品";; "") j3="沒跑到";; 沒跑成*) j3="沒跑成,不能下結論";; *) j3="乾淨環境還是紅(${c}):不是只有環境,停,28 不換";; esac
  v="沒有全綠,不編正式版"
  case "$j1/$j2/$j3" in "aib 的夾和開機項目沒有變/7 次全綠"*"/環境:"*) [ -n "$WHY" ] || v="八支單獨重驗都綠";; esac
  { echo "== preview.28 八支紅的診斷(不是整包過,不是換版許可) =="
    echo "結論:${v}"
    echo "跑完沒:${WHY:-跑完了}"
    echo "整包的提交:${F};只改考題的提交:${N}"
    echo "差在哪(上面是中間的提交,下面是頭尾的 git diff --stat):"; cat "$W/stat.txt" 2>/dev/null
    echo "Andy 的決定:"; sed 's/^/  /' "$W/note.txt"
    echo "整包紅的八支:"; sed 's/^/  /' "$W/reds.tsv"
    echo "判斷一 家目錄:${j1}"
    echo "判斷二 suite_run:${j3}"
    echo "  雲端 Linux 同一個提交的對照:只設 CARGO_TARGET_DIR 跑 4 次,3 次五支全紅、1 次紅 4 支;只拿掉它跑 3 次,五支全綠"
    echo "判斷三 只改考題的三支:${j2}"
    echo "每次(組、測試、第幾次、結果、過、紅、秒、前負載、後負載):"; sed 's/^/  /' "$W/runs.tsv"
    echo "編好以後 cargo 又重編:編完再叫 $(ls "$W"/log/settle-*.txt 2>/dev/null | grep -c .) 次,有重編的 $(grep -l '^ *Compiling ' "$W"/log/settle-*.txt 2>/dev/null | grep -c .) 次;跑測試前有重編的 $(grep -l '^ *Compiling ' "$W"/log/乙-*.txt 2>/dev/null | grep -c .) 次。每次跑完都核過來源沒變"
    for x in diag diag2; do [ ! -f "$REAL/aib28-$x-$S10/receipt.txt" ] || { echo "前面的一輪(aib28-${x},留著沒動):"; sed -n '/^結論:/p;/^跑完沒:/p;/^整包的提交:/p;/^判斷二/p;/^判斷三/p' "$REAL/aib28-$x-$S10/receipt.txt" | sed 's/^/  /'; }; done
    echo "紅的原文:"
    for l in "$W"/log/*.txt; do [ -f "$l" ] && grep -q ' panicked at ' "$l" || continue; echo "  -- $(basename "$l" .txt)"; grep -A 3 ' panicked at ' "$l" | grep -vE '^(--|note:)' | cut -c1-300 | sed "s#$REAL#~#g;s/^/    /" | head -n 24
      b=$(basename "$l" .txt); case "$b" in *perm_raise*) clue "$W/keep/$b";; esac; done
    echo "跑前跑後(真的家目錄):${hw}(aib 的夾和開機項目、登入的夾、讀不到、舊 aib 自己寫的);檔名在 changed.txt"
    echo "整包的來源改過的檔:$(git -C "$O/src" status --porcelain 2>/dev/null | wc -l | tr -d ' ');整包收據和紀錄:$( ( cd "$O" && shasum -a 256 -c "$W/records.sum" >/dev/null 2>&1 ) && echo 沒動 || echo 有變)"
    echo "launchctl 測試用的小工作:$(launchctl list 2>/dev/null | grep -c 'aibd.agyhands.probe')(要 0)"
    echo "開檔上限 $(ulimit -S -n);$(sw_vers -productVersion) $(uname -m);開始 ${S0};結束 $(now);剩 $(gb) GB"
    echo "$lz"; echo "刀沒跑完就先換版,是維護者這次的例外,安全席不同意(先換版)。28 的內容:安全席 22:04 看過,意見不擋。"
  } > "$W/receipt.tmp"; mv "$W/receipt.tmp" "$W/receipt.txt"; drop "$T"; say "完成:${v}"
  [ "$v" = "八支單獨重驗都綠" ] || return 0
  drop "$W/target"; ( cd "$REAL" && bash "$W/rel/release.sh" diag-ok "$F" ) > "$W/rel.txt" 2>&1; say "正式版:$(tail -n 1 "$W/rel.txt" | cut -c1-200)"
}
run() {
  echo $$ > "$W/pid"; TS=$(awk -F'\t' '$1~/^tests\//{sub(/^tests\//,"",$1);sub(/\.rs$/,"",$1);print $1}' "$W/reds.tsv"); ulimit -S -n "$NOFILE"; S0=$(now); WHY=""; GOT=0; [ "$(ulimit -S -n)" = "$NOFILE" ] || exit 1
  T=$(cd "$(mktemp -d)" && pwd -P) || exit 1; trap finish EXIT; CUR=""; trap 'WHY="被外面停掉"; [ -z "$CUR" ] || kill -TERM -- "-$CUR" 2>/dev/null; [ -z "${KP:-}" ] || kill "$KP" 2>/dev/null; exit 1' TERM INT
  ( cd "$O" && shasum -a 256 receipt.txt test.log build.log clippy.log skipped.txt ) > "$W/records.sum" 2>/dev/null
  env -i PATH="$RP" HOME="$T" AIB_HOST_LEASE_FILE="$LEASE" "$O/target/debug/aib-lease" acquire --owner aib28 --what "preview.28 八支紅的診斷" --run-id "$RID" --pid $$ --ttl 7200 --exclusive >> "$W/lease.txt" 2>&1 || { WHY="租約拿不到,別人在用"; exit 1; }
  GOT=1; H0=$(hourly); snap "$W/before.json" || { WHY="跑前記錄做不出來"; exit 1; }
  TD="$O/target"; SRC="$O/src"; cd "$SRC" || exit 1
  XT=$(sed -n 's/^ *Executable .*(\(.*aib_xtask-[0-9a-f]*\))$/\1/p' "$O/build.log" | head -n 1); [ -f "$XT" ] && [ -x "$XT" ] || { WHY="找不到整包編好的 aib-xtask"; exit 1; }
  sr || exit 1
  WHY="只改考題的那一版接不上"; SRC="$W/src"; TD="$W/target"
  { iso git clone -q --no-hardlinks "$O/src" "$SRC" && cd "$SRC" && packs && for b in $(echo "$BF" | tr , ' '); do iso git fetch -q "$b" '+refs/*:refs/new/*' || exit 1; done && iso git merge-base --is-ancestor "$F" "$N" && iso git checkout -q --detach "$N"; } >> "$W/clone.log" 2>&1 && [ "$(git rev-parse HEAD)" = "$N" ] || exit 1
  git diff --no-renames --name-only "$F" "$N" > "$W/diff.txt"; { git log --reverse --format='  %H %s' "$F..$N"; git diff --no-renames --stat "$F" "$N"; } > "$W/stat.txt"
  [ ! -s "$W/diff.txt" ] || git -c log.diffMerges=separate log -m --no-renames --name-only --format= "$F..$N" >> "$W/diff.txt" || { WHY="列不出每個提交動過的檔"; exit 1; }   # 每一個提交動過的檔都要看,不只看頭尾
  [ -s "$W/diff.txt" ] && ! grep -qvE '^crates/aibd/(tests/.*|knives/[^/]*\.sh)$' "$W/diff.txt" || { WHY="那一版動到考題以外的檔,不跑:$(grep -vE '^crates/aibd/(tests/.*|knives/[^/]*\.sh)$' "$W/diff.txt" | head -n 3 | tr '\n' ' ')"; exit 1; }
  X=$(git diff --no-renames --numstat "$F" "$N" | awk '{n++;a+=$1;d+=$2} END{print n+0"/"a+0"/"d+0}'); [ "$X" = "$ST" ] || { WHY="改動是 ${X},不是說好的 ${ST}"; exit 1; }
  mkdir "$SRC/.cargo" || { WHY="建不了 .cargo"; exit 1; }   # 有一支編譯腳本盯著這個夾,不在的話每次都重編
  sleep 2; git status --porcelain > /dev/null; git update-index -q --refresh   # 先讓索引檔定下來
  WHY=""; x=""; for t in $TS; do x="$x --test $t"; done
  stage "編只改考題的三支" "$W/log/build.txt" 3600 iso cargo test --workspace --locked --offline $x --no-run || { WHY=${WHY:-編不過,看 log/build.txt}; exit 1; }
  same || exit 1; i=0; while [ $i -lt 3 ]; do i=$((i+1))   # 再叫 cargo,到不重編為止(最多 3 次);到了還在重編也照跑,次數寫進收據
    stage "看還會不會重編" "$W/log/settle-$i.txt" 1800 iso cargo test --workspace --locked --offline $x --no-run || { WHY=${WHY:-第二次編不過,看 log/settle-$i.txt}; exit 1; }
    grep -q '^ *Compiling ' "$W/log/settle-$i.txt" || break; done
  same || exit 1; for t in $TS; do i=0; while [ $i -lt "$(times "$t")" ]; do i=$((i+1)); round 乙 "$t" $i || exit 1; done; done
}
mine() { [ -d "$W" ] && [ ! -L "$W" ] && [ "$(cat "$W/.mine" 2>/dev/null)" = "$RID" ]; }
case "${1:-}" in
  start) start;; look) look;; __run) run;;
  stop) mine && : > "$W/stop" && echo "已要求停,幾秒內只停這支自己開的,再用 look 看";;
  clean) mine || { echo "沒有這支建的夾"; exit 1; }
    if [ -f "$W/pid" ] && kill -0 "$(cat "$W/pid")" 2>/dev/null; then echo "還在跑,先不清"; exit 1; fi
    drop "$W/target"; if packs > /dev/null; then for b in $(echo "$BF" | tr , ' '); do rm -f -- "$b"; done; echo "包也清了"; else echo "包沒清(不在,或 sha256 不對)"; fi
    echo "清好了;紀錄和收據留在 ${W}。整包的夾、正式版的夾沒動";;
  *) sed -n 2,7p "$0"; exit 2;;
esac
