#!/bin/bash
# 在有 ssh 的那台放背景,定時看一台測試 Mac 的大跑刀;那台停了或跑完,自己結束並印出原因。
#   bash run-watch.sh <ssh 連線名> [隔幾分鐘,預設 15]                       只看,什麼都不改
#   bash run-watch.sh <ssh 連線名> <分鐘> snap <低於幾GB才刪> <刪到幾GB>      多一件:空間低就刪那台的 Time Machine 本機快照
# 刪快照要本人說過可以才用。只在大跑刀還在跑時刪;從最舊的刪,夠了就停;備份在跑就等下一次。
# 刀沒改就紅而停過的,每次都印「待查至少 N 把」。頁面刀、先試的 20 把不在裡面:要全部,用 reds.sh <夾> check。
# 只認 com.apple.TimeMachine.日期.local;系統更新的快照不碰,備份設定不改,不用 sudo。每刪一份都印出來。
set -u
h=${1:-}; m=${2:-15}; lo=0; hi=0; W=aib28k
num() { case "$1" in ''|*[!0-9]*) return 1;; esac; }
[ -n "$h" ] && num "$m" && [ "$m" -ge 1 ] || { sed -n 2,7p "$0"; exit 2; }
if [ "${3:-}" = snap ]; then lo=${4:-}; hi=${5:-}; num "$lo" && num "$hi" && [ "$hi" -gt "$lo" ] || { echo "snap 後面要兩個數字,第二個比較大"; exit 2; }; elif [ $# -gt 2 ]; then sed -n 2,7p "$0"; exit 2; fi
bad=0
while :; do
  o=$(ssh -o ConnectTimeout=20 -o BatchMode=yes "$h" "bash -s $W $lo $hi" <<'R' 2>&1
W="$HOME/$1"; lo=$2; hi=$3
gb() { df -g "$HOME" | awk 'NR==2{print $4}'; }
snaps() { tmutil listlocalsnapshots / 2>/dev/null | sed -nE 's/^com\.apple\.TimeMachine\.([0-9]{4}-[0-9]{2}-[0-9]{2}-[0-9]{6})\.local$/\1/p' | sort; }
p=$(cat "$W/pid" 2>/dev/null); if [ -n "$p" ] && ps -ww -o args= -p "$p" 2>/dev/null | grep -qF "$W/knives.sh"; then a=在跑; else a=沒在跑; fi
g=$(gb)
if [ "$lo" -gt 0 ] && [ "$a" = 在跑 ] && [ "$g" -lt "$lo" ]; then
  echo "只剩 ${g} GB,不到 ${lo},看快照"
  for d in $(snaps); do
    [ "$(tmutil status 2>/dev/null | sed -nE 's/^ *Running = ([0-9]);.*/\1/p')" = 0 ] || { echo "備份在跑或讀不到,這次不刪"; break; }
    tmutil deletelocalsnapshots "$d" >/dev/null 2>&1 && r=刪了 || r=刪不掉; sleep 20; g=$(gb); echo "$(date +%H:%M:%S) ${r} ${d},現在剩 ${g} GB"
    [ "$g" -lt "$hi" ] || break
  done
  [ "$g" -ge 33 ] || echo "!! 只剩 ${g} GB,不到 33,下一批開不了,要人看"
fi
echo "@@ $a 剩 ${g} GB,快照 $(snaps | grep -c .) 份"
[ "$a" = 在跑 ] || tail -n 2 "$W/log.txt" 2>/dev/null
bash "$W/knives.sh" look 2>/dev/null </dev/null | grep -E '^(這台|停的原因)'
q=$(awk -F'\t' 'NF==3{print $3}' "$W/run/base-red.tsv" 2>/dev/null | sort | uniq -c | awk '{n++; t=t " " $2 "×" $1} END{if(n) print "!! 待查至少 " n " 把(沒改就紅過,之後咬到也先不算,等人判):" t}'); [ -z "$q" ] || echo "$q"
R
); r=$?
  n=$(date '+%m-%d %H:%M'); s=$(printf '%s\n' "$o" | sed -E 's#/Users/[^/ ]+#~#g')
  if [ "$r" != 0 ] || ! printf '%s\n' "$s" | grep -q '^@@ '; then
    bad=$((bad+1)); echo "$n 這次連不上或讀不到(第 ${bad} 次):$(printf '%s\n' "$s" | tail -n 1 | cut -c1-160)"
    [ "$bad" -lt 8 ] || { echo "$n 連續 8 次都看不到,不看了,給人看"; exit 3; }
  else
    bad=0; printf '%s\n' "$s" | sed "s/^@@ //; s/^/$n /"
    ! printf '%s\n' "$s" | grep -q '^@@ 沒在跑' || { echo "$n 那台沒在跑了,不再看"; exit 0; }
  fi
  sleep $((m*60))
done
