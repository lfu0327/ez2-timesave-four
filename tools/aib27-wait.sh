#!/bin/bash
# 等三台大跑(68167a1f):哪一台停了、跑完、90 分鐘沒動、連不上,就印出來並結束。只讀,不停、不接、不改任何東西。2026-12-23。
#   bash aib27-wait.sh 第1台 第2台 第3台(ssh 的名字)          放背景跑,結束就是有事(前面加 caffeinate -i,這台才不會睡著)
#   已經知道停著、不用再等的那台,不要寫在後面
set -u
[ $# -gt 0 ] || { sed -n 2,4p "$0"; exit 2; }
Q='W=$HOME/aib27k; R=$W/run; [ -d "$W" ] || { echo "沒有aib27k"; exit 0; }
n=$(cut -f1 "$R/valid.tsv" 2>/dev/null | sort -u | wc -l | tr -d " ")
if ps -ww -o args= -p "$(cat "$W/pid" 2>/dev/null)" 2>/dev/null | grep -qF "$W/knives.sh"; then
  f=$(find "$R" "$W/log.txt" -type f \( -name run.out -o -name "run-*.out" -o -name progress.txt -o -name log.txt -o -name hook-before.txt \) -mmin -90 2>/dev/null | head -1)
  if [ -n "$f" ]; then echo "在跑 $n$([ ! -s "$R/auto-give" ] || echo "(放開 $(wc -l < "$R/auto-give" | tr -d " ") 批)")"; else echo "沒動 $n"; fi
else echo "停了 $n"; tail -n 1 "$W/log.txt"; tail -n 1 "$R/STOPPED" 2>/dev/null; tail -n 2 "$R/progress.txt" 2>/dev/null; fi; exit 0'
bad=$(mktemp) || exit 1; trap 'rm -f -- "$bad" "$bad.e"' EXIT
while :; do
  hit=0; t=$(TZ=Asia/Taipei date +%H%M); line=""
  for h in "$@"; do
    o=$(printf '%s\n' "$Q" | ssh -o BatchMode=yes -o ConnectTimeout=20 -o ServerAliveInterval=15 -o ServerAliveCountMax=3 "$h" 'bash -s' 2>"$bad.e"); c=$?
    o=$(printf '%s\n' "$o" | LC_ALL=C sed -n '/^在跑 /,$p;/^沒動 /,$p;/^停了 /,$p;/^沒有aib27k/,$p')   # 登入時別的程式印的字不算
    if [ "$c" = 0 ]; then
      grep -vxF "$h" "$bad" > "$bad.n"; cat "$bad.n" > "$bad"; rm -f -- "$bad.n"
      case "$o" in
        "在跑 "*) ;;
        "沒動 "*) if [ "$((10#$t))" -ge 2220 ] || [ "$((10#$t))" -lt 200 ]; then :; else hit=1; echo "!! ${h}:程式還在,但 90 分鐘沒有新的一行"; fi;;   # 22:20 到 00:10 本來就會等
        *) hit=1; echo "!! ${h}:$o";;
      esac
      line="$line ${h}:$(printf '%s\n' "$o" | head -1)"
    else
      echo "$h" >> "$bad"; m=$(grep -cxF "$h" "$bad"); line="$line ${h}:連不上 $m"
      [ "$m" -lt 3 ] || { hit=1; echo "!! ${h}:連 ${m} 次連不上($(tail -n 1 "$bad.e" | cut -c1-120))"; }
    fi
  done
  [ "$hit" = 0 ] || { echo "$(TZ=Asia/Taipei date '+%m-%d %H:%M')$line"; exit 1; }
  sleep "${EVERY:-300}"
done
