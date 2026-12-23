#!/bin/bash
# aib preview.27(68167a1f):引擎暫存夾裡沒改時必紅的那幾把,直接在乾淨的原始碼夾裡補跑。只在第 1 台跑。2026-12-23。
#   這台的大跑停著、別的都跑完以後才開始;還沒 clean(要用 ~/aib27k 的原始碼和引擎)
#   開始 bash aib27-park-run.sh start 清單.json 清單的sha256       看 look       停 stop
#   收結果 pack       清編譯 clean
# 每一組:先原樣跑一次,整段輸出存檔,要親眼看到指定的測試「ok」;再用同一支引擎(743dd662f2)下刀。
# 有一把沒咬到、或一組沒改時不是綠的,照寫,不重跑。不用 sudo、不改設定、不停別人的程式。
# 維護者這次的例外(Andy 12-23 00:17「可以,換版後再跑」),安全席不同意先換版。
set -u
F=68167a1f2823292ea7acaaa8d7278bca0df49e15
REAL=$HOME; W="$REAL/aib27k"; O="$W/park22"
TC="${RUSTUP_HOME:-$REAL/.rustup}/toolchains/1.99.1-aarch64-apple-darwin/bin"
RP="$TC:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
no() { echo "沒有開始:$1"; exit 1; }
say() { echo "$(date '+%m-%d %H:%M:%S')  $*" >> "$O/log.txt"; }
sha() { shasum -a 256 "$1" | awk '{print $1}'; }
on() { [ -f "$1" ] && ps -ww -o args= -p "$(cat "$1")" 2>/dev/null | grep -qF "$2"; }
drop() {  # 只刪這支自己建的:名字要對、是真的夾、不是連結、是自己的
  case "$1" in "$REAL/aib27k/park22/target"|/*/tmp.??????*) ;; *) say "不刪 ${1}"; return;; esac
  [ -d "$1" ] && [ ! -L "$1" ] && [ -O "$1" ] && [ ! -L "$O" ] && [ ! -L "$W" ] && rm -rf -- "${1:?}"
}
clean_src() { [ "$(git -C "$W/src" rev-parse HEAD 2>/dev/null)" = "$F" ] && [ -z "$(git -C "$W/src" status --porcelain 2>&1)" ]; }
iso() {  # 和大跑同一套乾淨環境
  env -i PATH="$RP" HOME="$T" USERPROFILE="$T" USER="$(id -un)" LOGNAME="$(id -un)" SHELL=/bin/zsh LANG=en_US.UTF-8 \
    ${TMPDIR:+TMPDIR="$TMPDIR"} CARGO_HOME="$W/cargo" RUSTUP_HOME="${RUSTUP_HOME:-$REAL/.rustup}" CARGO_BUILD_JOBS=4 CARGO_TERM_COLOR=never \
    GIT_TERMINAL_PROMPT=0 PYTHONDONTWRITEBYTECODE=1 AIB27K_REAL="$REAL" CARGO_TARGET_DIR="$O/target" RUSTFLAGS="-D warnings" "$@"
}
start() {
  [ "$(cat "$W/.mine" 2>/dev/null)" = aib27-knives-68167a1f ] && [ "$(cat "$W/lane")" = 1 ] || no "這台不是第 1 台"
  if on "$W/pid" "$W/knives.sh"; then no "大跑還在跑"; fi
  if on "$O/pid" "$O/run.sh"; then no "這個已經在跑"; fi
  if [ -f "$O/not-started" ]; then mv "$O" "${O}-沒跑-$(date +%m%d%H%M%S)" || no "移不開上一次沒跑成的夾"; fi   # 一把都沒下過,才准再來
  [ ! -e "$O" ] || no "已經有 ${O}。先看 look,不要重跑蓋掉"
  [ -f "${1:-}" ] && [ "$(sha "$1")" = "${2:-}" ] || no "清單的 sha256 不對"
  [ -x "$W/bin/aib-knife" ] && ( cd "$W/bin" && shasum -a 256 -c SHA256SUMS >/dev/null 2>&1 ) || no "引擎不在或對不上"
  clean_src || no "原始碼夾不是乾淨的 68167a1f"
  mkdir "$O" && cp "$1" "$O/list.json" && cp "$0" "$O/run.sh" || no "建不了 ${O}"
  nohup /usr/bin/caffeinate -i -m -s /bin/bash "$O/run.sh" __run >> "$O/run.out" 2>&1 < /dev/null &
  echo "開跑了。看進度:bash \"$O/run.sh\" look"
}
limit() {  # 秒數 指令…,在乾淨環境裡跑:時間到,連它開的程式一起停,回 124
  iso python3 -I -c '
import os,signal,subprocess,sys
p=subprocess.Popen(sys.argv[2:],start_new_session=True)
try: r=p.wait(int(sys.argv[1]))
except subprocess.TimeoutExpired: r=124; print("時間到,停掉")
try: os.killpg(p.pid,signal.SIGKILL)
except OSError: pass
p.wait(); sys.exit(r if 0<=r<256 else 1)' "$@"
}
group() {  # 組號 → 0 好、1 這組不算
  python3 -I - "$O/list.json" "$O" "$1" <<'P' || return 1
import json,shlex,sys
f,o,n=sys.argv[1:]; g=json.load(open(f))['groups'][int(n)]
json.dump({'noop':True,'knives':g['knives']},open('%s/%s.spec.json'%(o,n),'w'),ensure_ascii=False)
open('%s/%s.cmd'%(o,n),'w').write(' '.join(shlex.quote(x) for x in g['cmd']))
open('%s/%s.expect'%(o,n),'w').write(''.join(x+'\n' for x in g['expect']))
open('%s/%s.ids'%(o,n),'w').write(''.join(k['name']+'\n' for k in g['knives']))
P
  ! on "$W/pid" "$W/knives.sh" || { say "第 $1 組:大跑又開了,停"; touch "$O/stop"; return 1; }
  ( cd "$W/src" && eval "limit 3600 $(cat "$O/$1.cmd")" ) > "$O/$1.base.txt" 2>&1 < /dev/null; r=$?   # 沒改的那一次,整段留著
  [ "$r" = 0 ] || { say "第 $1 組:沒改時就紅(代碼 ${r}),看 $1.base.txt,不下刀"; return 1; }
  while read -r t; do   # 名字要完全相同,或只差前面的模組
    awk -v t="$t" '$1=="test"&&$3=="..."&&$4=="ok"&&NF==4{n=$2; if(n==t||(length(n)>length(t)+2&&substr(n,length(n)-length(t)-1)==("::" t)))f=1} END{exit !f}' "$O/$1.base.txt" \
      || { say "第 $1 組:結束碼 0,但沒看到 ${t} 過,不下刀"; return 1; }
  done < "$O/$1.expect"
  clean_src || { say "第 $1 組:原始碼夾有變,停"; touch "$O/dirty"; return 1; }
  s=$(date +%s)
  ( cd "$W/src" && iso "$W/bin/aib-knife" --repo "$W/src" --in-place --workers 1 --spec "$O/$1.spec.json" ) > "$O/$1.knife.txt" 2>&1 < /dev/null; r=$?
  s=$(( $(date +%s) - s ))
  clean_src || { say "第 $1 組:下完刀原始碼夾沒還原,停"; touch "$O/dirty"; return 1; }
  [ "$s" -le 600 ] || { say "第 $1 組:跑了 ${s} 秒,離沒改的那次超過 10 分鐘,不算"; sed 's/$/ 超過 10 分鐘,不算/' "$O/$1.ids" >> "$O/bad.txt"; return 1; }
  b=0; while read -r k; do
    if grep -q "^BIT $k " "$O/$1.knife.txt"; then echo "$k" >> "$O/bit.txt"; b=$((b+1)); else echo "$k $(grep -m1 -E "^[A-Z-]+ $k( |\$)" "$O/$1.knife.txt" | cut -c1-120)" >> "$O/bad.txt"; fi
  done < "$O/$1.ids"
  say "第 $1 組:沒改時綠,咬到 ${b} / $(wc -l < "$O/$1.ids" | tr -d ' '),${s} 秒,代碼 ${r}"; [ "$r" = 0 ]
}
run() {
  echo $$ > "$O/pid"; ulimit -S -n 4096 2>/dev/null; T=$(t=$(mktemp -d) && [ -n "$t" ] && [ -d "$t" ] && [ ! -L "$t" ] && [ -O "$t" ] && [ -z "$(ls -A "$t")" ] && cd "$t" && pwd -P) || T=""
  case "$T" in /*/tmp.??????*) ;; *) say "開不了暫存夾,停"; touch "$O/not-started"; exit 1;; esac
  up=$T; while [ "$up" != / ]; do up=$(dirname "$up"); [ ! -e "$up/.git" ] && [ ! -e "$up/.agents" ] || { say "暫存夾上面有 ${up} 的 .git 或 .agents,停"; drop "$T"; touch "$O/not-started"; exit 1; }; done
  : > "$O/bit.txt"; : > "$O/bad.txt"; say "開始"
  iso /bin/bash "$W/knives.sh" __hook before "$O" > "$O/hook-before.txt" 2>&1 || { say "有人在用或檢查沒過,沒有跑,看 hook-before.txt;之後可以再 start"; drop "$T"; touch "$O/not-started"; exit 1; }
  n=$(python3 -I -c 'import json,sys;print(len(json.load(open(sys.argv[1]))["groups"]))' "$O/list.json"); i=0
  while [ "$i" -lt "$n" ] && [ ! -f "$O/stop" ] && [ ! -f "$O/dirty" ]; do group "$i"; i=$((i+1)); done
  if iso /bin/bash "$W/knives.sh" __hook after "$O" > "$O/hook-after.txt" 2>&1; then h=過; else h="沒過,整份不收"; fi
  all=$(python3 -I -c 'import json,sys;print(sum(len(g["knives"]) for g in json.load(open(sys.argv[1]))["groups"]))' "$O/list.json"); b=$(sort -u "$O/bit.txt" | wc -l | tr -d ' ')
  { echo "提交 ${F} | 引擎 743dd662f2 | aib-knife sha256 $(sha "$W/bin/aib-knife")"
    echo "做法:直接在原始碼夾裡下刀(--in-place),不經過引擎的暫存夾;沒改的那次整段輸出在 *.base.txt"
    echo "清單 sha256 $(sha "$O/list.json") | 程式 sha256 $(sha "$O/run.sh")"
    echo "咬到 ${b} / ${all};跑了 ${i} / ${n} 組;跑後的檢查:${h}"
    [ "$b" = "$all" ] && [ "$h" = 過 ] || echo "沒有全部算數:"; cat "$O/bad.txt"; grep '不下刀\|不算\|停' "$O/log.txt"
    cat "$O/hook-before.txt" "$O/hook-after.txt"
    echo "維護者這次的例外,安全席不同意;AI 自己跑的,不算放行"; } > "$O/receipt.txt"
  [ -f "$O/dirty" ] || drop "$O/target"; drop "$T"
  say "跑完:咬到 ${b} / ${all},跑後的檢查 ${h}"
}
case "${1:-}" in
  start) shift; start "$@";; __run) run;;
  look) on "$O/pid" "$O/run.sh" && echo 在跑 || echo 沒在跑; tail -n 15 "$O/log.txt" 2>/dev/null; [ ! -f "$O/receipt.txt" ] || head -n 6 "$O/receipt.txt";;
  stop) [ -d "$O" ] && touch "$O/stop" && echo "這一組跑完就停,不會停在下刀的中間";;
  pack) [ -d "$O" ] || exit 1; P="$REAL/aib27k-park22-$(date +%m%d%H%M).tgz"; tar czf "$P" -C "$W" --exclude 'park22/target' --exclude 'park22/before.json' --exclude 'park22/after.json' park22 && echo "$P sha256 $(sha "$P")";;
  clean) [ -d "$O/target" ] || { echo "沒有東西要清"; exit 0; }; if on "$O/pid" "$O/run.sh"; then echo "還在跑,先不清"; exit 1; fi; drop "$O/target"; [ ! -e "$O/target" ] || { echo "沒有清掉,看 log.txt"; exit 1; }; echo "清好了,紀錄和收據留著";;
  *) sed -n 2,8p "$0"; exit 2;;
esac
