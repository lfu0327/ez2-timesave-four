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
# 這一份只給第 2 台:有人正在用那台的舊 aib,.ez2-aib 每分鐘都在變。27 那一輪 Andy 接受過(只限這台),這一輪還沒問,安全席還沒看過。
#   bash aib28-knives2.sh start 2 本倉提交 工具包的sha256 F-01單子的sha256 --in-use      (檔名不要改成 knives-…,會把自己當成有人在用)
# 放寬:.ez2-aib 的變動只列數目,不停、不作廢;收據寫「比不出來」。沒放寬:2.0 自己的資料夾(app.Ez2.AIB)和開機項目有變照舊停。
# 那台原本的程式不停、不動;.ez2-aib 和登入的夾只看檔名、大小、時間,不打開。只有一個例外:照規矩拿、還那台的租約檔,
#   所以跑的時候,那台的舊 aib 會看到有人占用:它的自動更新會先跳過,別的席要編譯、測試會先等。
# 別人用掉兩顆核心以上就先等;跑到一半才忙,忙的那幾十秒裡判的刀作廢、自己重跑。常常太忙:先看 load.txt,問過再 cpu 300(改界線)。
# 自己讓路:優先權調低(nice 5)、同時只編 3 個(jobs 可改)。
case "${1:-}" in start) echo '還不能開跑:刀單還沒審,或這是中間的底'; exit 1;; esac # 鎖2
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

awk() { LC_ALL=C command awk "$@"; }   # 別人的指令列會有被切斷的中文字,macOS 的 awk 照 UTF-8 讀到就死,後面的都看不到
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
cmax() { cat "$W/cpu-max" 2>/dev/null || echo 200; }   # 別人的 CPU 合計,100 = 一顆核心
busy() {  # 有刀、測試、編譯、走查、aibd 在跑就印出來;只看程式名字,不比整行字
  ( set -o pipefail; ps -axwwo pid=,etime=,comm= | awk '{p=$1;e=$2;c=$0;sub(/^ *[0-9]+ +[^ ]+ +/,"",c);n=split(c,a,"/");if(a[n]~/^(cargo|cargo-clippy|cargo-nextest|clippy-driver|rustc|rustdoc|aib-knife|aib-xtask|aib-accept.*|aibd|chromedriver|Google Chrome for Testing)$/||c~/\/target\/.*\/deps\/[A-Za-z0-9_-]+-[0-9a-f]+$/)print "  "p" 已跑 "e" "a[n](c~/aib-knife-root-/?"(刀的工作夾裡留下的)":"")}' ) || echo "  程式清單拿不到"
  ( set -o pipefail; ps -axwwo pid=,args= | awk '{p=$1;$1="";sub(/^ +/,"");if($0~/^[^ ]*(python3|bash|sh)( -I| -u)? [^ ]*(scripts\/knife\.py|knives-[^ \/]*\.sh|aib[0-9]*-suite[^ ]*\/suite\.sh __run|aib[0-9]*-release[^ ]*\/release\.sh __run|aib[0-9]*-night[^ ]*\/night\.sh __run)/)print "  "p" "substr($0,1,80)}' ) || echo "  程式清單拿不到"
}
others() {  # 不是這支開的程式:用掉多少 CPU、有幾個在編譯或跑刀。照父子關係認自己的,掉出去的再照路徑認。量不到就印 ?
  python3 -I - "$(cat "$W/pid" 2>/dev/null)" <<'P' 2>/dev/null || echo "? ?"
import re,subprocess,sys
def ps(f):
    o=subprocess.run(['ps','-axwwo',f],capture_output=True,text=True,errors='replace',timeout=20)
    if o.returncode or not o.stdout.strip(): sys.exit(1)
    return [(x+['']*5)[:5] for x in (l.split(None,4) for l in o.stdout.splitlines()) if len(x)>3]
me=int(sys.argv[1]); C=ps('uid=,pid=,ppid=,pcpu=,comm='); A=ps('uid=,pid=,ppid=,pcpu=,args='); up={}; at={}
for u,p,q,c,n in A: up[p]=q
for u,p,q,c,n in C: up[p]=q; at[p]=n
if str(me) not in up: sys.exit(1)
def ours(p):
    for _ in range(99):
        if p==str(me) or re.search(r'/aib28k/|aib-knife-root-',at.get(p,'')): return True
        if p not in up or int(p)<2: return False
        p=up[p]
    return False
cpu=0.0; sysc=0.0; no=set()
for u,p,q,c,n in C:
    if ours(p): continue
    b=n.split('/')[-1]
    if int(u)>=500 and not b.startswith('mdworker'): cpu+=float(c)
    elif int(u)<500: sysc+=float(c)
    if re.match(r'(cargo|cargo-clippy|cargo-nextest|clippy-driver|rustc|rustdoc|aib-knife|aib-xtask|aib-accept.*|aibd|chromedriver|Google Chrome for Testing)$',b) or re.search(r'/target/.*/deps/[A-Za-z0-9_-]+-[0-9a-f]+$',n): no.add(p)
for u,p,q,c,n in A:
    if re.match(r'[^ ]*(python3|bash|sh)( -I| -u)? [^ ]*(scripts/knife\.py|knives-[^ /]*\.sh|aib[0-9]*-(suite|release|night)[^ ]*/(suite|release|night)\.sh __run)',n) and not ours(p): no.add(p)
print(int(cpu+max(0,sysc-200)),len(no))   # 系統自己的(索引、檢查新程式)多半是這支引起的,超過兩顆核心的部分才算
P
}
look_once() { echo "$(date +%s) $(others)" >> "$W/load.txt"; }
watch_them() {  # 每 15 秒記一行:時間、別人的 CPU、別人在編譯或跑刀的有幾個
  while kill -0 "$1" 2>/dev/null; do look_once; sleep 15; done
}
noisy() {  # 這一趟哪幾把是在忙的時候判的:只作廢那幾把。$1 開始時間 $2 這一趟的夾 $3 作廢寫到哪。最後一行第一個字是「安靜」或「不安靜」
  python3 -I - "$W/load.txt" "$1" "$(date +%s)" "$(cmax)" "$2" "$3" <<'P'
import glob,json,os,re,sys
load,t0,now,M,d,out=sys.argv[1:]; now=int(now); M=int(M); S=[]; why=''; n=h=top=0
try: t0=int(t0)
except ValueError: t0=0; why='不知道哪時候開始'
try: lines=open(load,errors='replace').read().splitlines()
except OSError: lines=[]
for l in lines:
    w=l.split()
    if not w or not w[0].isdigit() or int(w[0])<t0: continue
    good=len(w)==3 and w[1].isdigit() and w[2].isdigit()
    S.append((int(w[0]),not good or int(w[1])>=M or int(w[2])>0))
    if good: n+=1; top=max(top,int(w[1])); h+=S[-1][1]
if not S: why=why or '沒有量到'
elif any(b[0]<a[0]-5 for a,b in zip(S,S[1:])) or now<S[-1][0]-5: why=why or '時鐘往回跳'
S.sort()   # 背景和收尾同時寫,差幾秒不算倒退
# 壞的時段:兩頭有一頭太忙或沒量好,或中間超過 60 秒沒量
P=[(t0,False)]+S+[(now,False)]; bad=[(0,1<<62)] if why else [(a[0],b[0]) for a,b in zip(P,P[1:]) if a[1] or b[1] or b[0]-a[0]>60]
gone=set(); all_=0
for f in glob.glob(os.path.join(glob.escape(d),'*','ledger.jsonl')):
    for l in open(f,errors='replace'):
        if not l.strip(): continue
        all_+=1
        try:
            r=json.loads(l); k=r['knife']; e=float(r['finished_at']); s=e-float(r.get('mutate_secs') or 0)
            if any(s-2<b and e+2>a for a,b in bad) or s<t0-5 or e>now+5: gone.add(k)
        except Exception:   # 看不懂的一列:認得出編號就作廢
            gone.update(re.findall(r'"knife": *"([^"]*)"',l))
if gone:
    with open(out,'a') as f: f.write(''.join('%s\t%s\n'%(k,os.path.basename(d)) for k in sorted(gone))); f.flush(); os.fsync(f.fileno())
s='量了 %d 次,別人最高 %d%%,太忙 %d 次(界線 %d%%)'%(n,top,h,M)
if bad: print('不安靜:%s。%s。%d 列裡作廢 %d 把,會自己重跑'%(why or '有 %d 段太忙、有人在編譯或沒量到'%len(bad),s,all_,len(gone)))
else: print('安靜:'+s)
P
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
                elif s.st_size>67108864 or not k.startswith('Library/'): rows[k]='%d %d'%(s.st_size,s.st_mtime_ns)
                else:
                    with open(p,'rb') as f: rows[k]=hashlib.sha256(f.read()).hexdigest()
            except OSError: bad+=1
json.dump({'rows':rows,'bad':bad},open(out,'w'),ensure_ascii=False,sort_keys=True)
P
}
differ() {  # 印:照舊要擋的幾處、.ez2-aib 幾處、登入的夾幾處、讀不到幾個、.ez2-aib 裡平常不會變的幾個
  python3 -I - "$1" "$2" "$3" <<'P'
import collections,json,sys
a,b=(json.load(open(x)) for x in sys.argv[1:3]); A,B=a['rows'],b['rows']
ch=[(k,'新增' if k not in A else '不見' if k not in B else '改過') for k in sorted(set(A)|set(B)) if A.get(k)!=B.get(k)]
deep=lambda k: k.split('/')[1:2] and k.split('/')[1] in ('identity','cloud','private')   # 只寫數目,不寫檔名
hard=[x for x in ch if x[0].startswith('Library/')]; aib=[x for x in ch if x[0].startswith('.ez2-aib')]
odd=[x for x in aib if x[0].split('/')[1:2] and x[0].split('/')[1] in ('bin','hosts.json','hostguard','identity','cloud','private','receipt-gate.conf','public-denylist') or x[0].startswith(('.ez2-aib/keyguard','.ez2-aib/seathook'))]
n=collections.Counter(('/'.join(k.split('/')[:2]) if k.count('/')>1 else k.split('/')[0],w) for k,w in ch if (k,w) not in hard and ((k,w) not in odd or deep(k)))
open(sys.argv[3],'w').write(''.join('%s\t%s\n'%(w,k) for k,w in hard+odd if not deep(k))+''.join('%s %d 處\t%s/\n'%(w,c,k) for (k,w),c in sorted(n.items())))
print(len(hard),len(aib),len(ch)-len(hard)-len(aib),a['bad']+b['bad'],len(odd))
P
}
probe() { launchctl list 2>/dev/null | grep -c 'aibd.agyhands.probe'; }
lease() { env -i PATH="$RP" HOME="$T" LANG=en_US.UTF-8 PYTHONDONTWRITEBYTECODE=1 AIB_HOST_LEASE_FILE="$LEASE" "$@"; }

# ------------------------------------------------ 每一趟前後,由 knife-watch 叫(HOME 已經是乾淨的那個)
hook() {
  REAL=${AIB27K_REAL:?}; W="$REAL/aib28k"; LEASE="$REAL/.ez2-aib/state/host-lease.json"; T=$HOME; d=$2; n=$(basename "$d")
  rm -f "$W/noisy"
  case "$1" in
    before)
      B=$(busy); [ -z "$B" ] || { echo "有人在用:"; echo "$B"; exit 75; }
      c=$(others); case "${c% *}" in *[!0-9]*|"") echo "量不到別人用了多少 CPU,先等"; exit 75;; esac
      [ "${c% *}" -lt "$(cmax)" ] || { echo "別人正在用 ${c% *}% CPU(要不到 $(cmax)%),先等"; exit 75; }; echo "別人現在用 ${c% *}% CPU"; date +%s > "$d/t0" || exit 1
      G=$(gb); [ "$G" -ge "$START_GB" ] || { echo "只剩 ${G} GB,要 ${START_GB} GB"; exit 1; }
      [ "$(git -C "$W/src" rev-parse HEAD)" = "$F" ] && [ -z "$(git -C "$W/src" status --porcelain)" ] || { echo "原始碼不是乾淨的 61d4a436"; exit 1; }
      ( cd "$W/src" && lease "$W/bin/aib-lease" acquire --owner aib28 --what "preview.28 大跑 $n" --run-id "$RID" --pid "$PPID" --ttl 43200 --exclusive ); r=$?
      [ "$r" != 4 ] || { echo "租約在別人手上"; exit 75; }
      [ "$r" = 0 ] || { echo "租約拿不到,代碼 $r"; exit 1; }
      snap "$d/before.json" || exit 1
      echo "跑前:樹 $(git -C "$W/src" rev-parse 'HEAD^{tree}');剩 ${G} GB;launchctl 小工作 $(probe);RUSTFLAGS=-D warnings;EZ2_*、AIB*、TZ 都沒帶;時區 $(readlink /etc/localtime | sed 's/.*zoneinfo\///')";;
    after)
      r=0
      if [ -f "$d/before.json" ] && snap "$d/after.json"; then
        set -- $(differ "$d/before.json" "$d/after.json" "$d/changed.txt")
        echo "跑前跑後(真的家目錄):.ez2-aib 比不出來。那個夾有人正在用,變了 $2 處,分不出是那個人在用還是測試寫的;平常不會變的 ${5:-?} 處,有就看 changed.txt。這是 27 那一輪 Andy 接受過,這一輪還沒問的放寬,只限這台,安全席還沒看過。上面寫「過」,不包括這個夾"
        [ "${5:-0}" = 0 ] || say "$n .ez2-aib 裡平常不會變的 $5 處變了,看 $n/changed.txt"
        echo "照舊要是 0 才算:2.0 自己的資料夾和開機項目 $1 處不同。只列不擋:登入的夾 $3 處不同;讀不到 $4 個"
        [ "$1" = 0 ] || r=1
      else echo "跑前跑後沒比成"; r=1; fi
      z=0
      if true; then   # 忙的時候測試會自己紅:那幾把作廢,knife-watch 會再排一次
        look_once ; q=$(noisy "$(cat "$d/t0" 2>/dev/null)" "$d" "${d%/passes/*}/voided.tsv") || { q="不安靜:算不出來"; r=1; }
        q=$(echo "$q" | tail -n 1); echo "別人忙不忙:$q"
        case "$q" in 安靜*) ;; *) say "$n $q"; case "$n" in *-control-*|*-probe-*) z=1; echo "這是對照或先試:忙的時候不能算,要重跑";; *) z=2;; esac;; esac
      fi
      p=$(probe); echo "launchctl 小工作 $p(要 0)"; [ "$p" = 0 ] || r=1
      [ -z "$(git -C "$W/src" status --porcelain)" ] || { echo "跑完原始碼有變:"; git -C "$W/src" status --porcelain | head -20; r=1; }
      ( cd "$W/src" && lease python3 aib/cli.py lease release --run-id "$RID" ) || echo "租約沒還成,這支結束後會自動失效"
      rm -f -- "${d:?}/before.json" "${d:?}/after.json"
      if [ "$r" = 0 ] && [ "$z" != 0 ]; then echo "$n" > "$W/noisy"; [ "$z" = 2 ] || r=1; fi   # 只有「忙」這一個原因,run 才會自己再接
      exit $r;;
  esac
}

# ------------------------------------------------ 開始
hw() { system_profiler -json SPHardwareDataType 2>/dev/null | sed -n 's/.*"machine_name" *: *"\([^"]*\)".*/\1/p' | head -1; }
start() {
  no() { echo "沒有開始:$1"; exit 1; }
  N=${1:-}; C=${2:-}; KS=${3:-}; F1=${4:-}; A=""
  [ "$N" = 2 ] || no "這一份只給第 2 台"
  [ $# = 5 ] && [ "$5" = --in-use ] || no "這一份放寬過一道檢查,要明寫 --in-use 才開"
  [ "$(find "$REAL/.ez2-aib" -type f -mmin -10 ! -name 'host-lease*' 2>/dev/null | wc -l)" -ge 5 ] || no "這台的 .ez2-aib 十分鐘內沒什麼人在寫,不用放寬,用原本那一份"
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
  echo "$RID" > "$W/.mine"; echo "$N" > "$W/lane"; echo "$C" > "$W/ts-commit"; echo "$F1" > "$W/f01"; echo 3 > "$W/jobs"; echo try > "$W/phase"; cp "$0" "$W/knives.sh"; : > "$W/log.txt"
  say "第 2 台專用的那一份,sha256 $(sha "$W/knives.sh");.ez2-aib 有人在用,比不出來(27 那一輪 Andy 接受過,這一輪還沒問,只限這台,安全席還沒看過)"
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
  nohup /usr/bin/nice -n 5 /usr/bin/caffeinate -i -m -s /bin/bash "$W/knives.sh" __run >> "$W/run.out" 2>&1 < /dev/null &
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
  G1=""; G2=""; trap '[ -z "$G1$G2" ] || kill $G1 $G2 2>/dev/null; drop "$T"' EXIT
  say "開始"
  fetch "$TSF" "$TSB" "$(cat "$W/ts-commit")" "$W/ts" && fetch "$AIB" "$FB" "$F" "$W/src" || { say "停:原始碼下載不對"; exit 1; }
  tools || { say "停:工具編不過或對不上,看 run.out"; exit 1; }
  R=$(at); mkdir -p "$R"; F1=$(cat "$W/f01"); n=$(cat "$W/lane"); l=$n; o=$ORDER
  [ "$(phase)" = full ] || { l=1; o=$TRY; }   # 試的那 20 把每台都一樣,不分台
  ( while sleep 60 && kill -0 $$ 2>/dev/null; do g=$(gb); [ "$g" -ge "$LOW_GB" ] || echo "空間剩不到 ${LOW_GB} GB" > "$R/stop"; done ) & G1=$!
  watch_them $$ & G2=$!
  c=0; v=0; rv=$(good); rv=${rv:-0}; rc=0   # 有進展就重新數
  while :; do
    iso "$W/bin/knife-watch" go --xtask "$W/bin/aib-xtask" --knife "$W/bin/aib-knife" --repo "$W/src" --commit "$F" --host "Mac-$n" --lane "$l" \
      --order "$W/ts/$o" --controls "$W/ts/lists/after-swap/controls" --out "$R" --words "$W/ts/lists/after-swap/words-61d4a436.txt" --hook "$W/knives.sh" ${F1:+--f01 "$F1"}; r=$?
    x=$(good); [ "${x:-0}" -le "$v" ] || { v=$x; c=0; }
    if again_red; then rm -f "$W/noisy"; continue; fi
    # 那一趟忙過才停的(對照吵到、同一批四趟還有不算的):等五分鐘自己再接,連 12 次沒進展就停;別的原因照舊停給人看
    [ "$r" = 3 ] && [ -f "$W/noisy" ] && [ ! -f "$R/stop" ] && [ "$c" -lt 12 ] && tail -n 1 "$R/STOPPED" | grep -qE '趟還有不算的|(對照|先試).*跑後的檢查沒過' || break
    c=$((c+1)); say "因為忙才停的,五分鐘後自己再接(第 ${c} 次,現在算數 ${x:-0} 把):$(tail -n 1 "$R/STOPPED")"; sleep 300
    [ ! -f "$R/stop" ] || break
    rm -f "$W/noisy"; unstop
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
      unstop; }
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
    case "$(cat "$W/lane")" in 2) ;; *) echo "這一份不是給第 $(cat "$W/lane") 台的"; exit 1;; esac
    if ! grep -q -- "--in-use" "$W/knives.sh"; then   # 從沒放寬的那一份換過來,也要明寫
      [ "${2:-}" = --in-use ] || { echo "這一份放寬過一道檢查,要寫 renew --in-use 才換"; exit 1; }; o=1
    else o=""; fi
    a=$(sha "$W/knives.sh"); b=$(sha "$0"); [ "$a" != "$b" ] || { echo "本來就是這一份 $b"; exit 0; }
    cp "$W/knives.sh" "$W/knives.old-$(date +%m%d%H%M%S).sh" && cp "$0" "$W/knives.new" && mv "$W/knives.new" "$W/knives.sh" && [ "$(sha "$W/knives.sh")" = "$b" ] || { echo "沒換成"; exit 1; }
    say "換程式:舊 $a 新 $b"; [ -z "$o" ] || { echo 3 > "$W/jobs"; say ".ez2-aib 有人在用,比不出來(27 那一輪 Andy 接受過,這一輪還沒問,只限這台,安全席還沒看過)"; }; echo "換好了:舊 $a 新 ${b}。接著 go-on";;
  jobs) mine || exit 1; case "${2:-}" in [1-9]|1[0-6]) echo "$2" > "$W/jobs"; echo "下次開跑起,同時編 $2 個";; *) echo "要 1 到 16"; exit 2;; esac;;
  cpu) mine || exit 1; ! alive || { echo "還在跑,先 stop 再改(跑到一半改會回頭改判)"; exit 1; }; case "${2:-}" in 100|150|200|300|400) echo "$2" > "$W/cpu-max"; say "太忙的界線改成 $2%"; echo "別人用到 $2% 才算太忙";; *) echo "要 100、150、200、300 或 400"; exit 2;; esac;;
  take|give) edit "$@";;
  pack) mine || exit 1; P="$REAL/aib28k-mac$(cat "$W/lane")-$(date +%m%d%H%M).tgz"; cd "$W" || exit 1; set -- try* log.txt bin/SHA256SUMS; [ ! -f load.txt ] || set -- load.txt "$@"; [ ! -d run ] || set -- run "$@"; [ ! -f engine-check.txt ] || set -- engine-check.txt "$@"
    tar czf "$P" --exclude '*/full' --exclude plan.json --exclude before.json --exclude after.json "$@" && echo "$P sha256 $(sha "$P")";;
  clean) mine || { echo "沒有這支建的夾"; exit 1; }; ! alive || { echo "還在跑,先不清"; exit 1; }
    drop "$W/target" "$W/cargo" "$W/src" "$W/eng" "$W/ts"; echo "清好了。帳本和收據在 ${W}/run 和 ${W}/try";;
  *) sed -n 2,20p "$0"; exit 2;;
esac
