#!/bin/bash
# aib preview.27 大跑:24 把刀在引擎 743dd662f2 的暫存夾裡,沒改時一定紅(夾的最上層有 .git)。2026-12-23。
# 只在「停著、而且最後一次就是因為這台的這幾把之一停的」時候用:把這台的那幾把記成要人看,其他接著跑。
#   bash aib27-park.sh          不是這種停法就什麼都不做,印出原因
#   bash aib27-park.sh hands    只給第 3 台:the_hands_hold 那 9 把(連同原來的 1 把)。要先用 aib27-hands-check.py 看到它在這台每次都過不了,而且 Andy 同意
# 不改程式、不改刀單、不刪東西。這幾把不算咬到,最後要另外補跑。
set -u
W=$HOME/aib27k; R=$W/run
LIST='1 H-03 k096e95971b18d0f4 k13616b7f4b057ad3 k40a77c73a07a8968 k84ed8abb98cdaedc kc8ea5d879ce8565c
2 G-02 kb342fd445a71ec30 kcbab74821bd41453 kf47b667f054054aa
2 G-04 k7bc4be9f3d786789 k81b1db80594c9179
2 G-05 ke0a5c441fd4f8c40
2 G-12 k06d51419389a37ee k5766a3b9bda1806f k8943d3e808a7b5f4 kaa0e86705a57cf79 kbabe817a77510834 kd0461ec62383c9a8
2 H-07 k24cf0284b11d9586 k2a0b86ed138dd230 k516ed59a7b659140 k5e54cf9cb14cdbfe ka4f27dab2ea3ff95 kf3a85be55d973f87
3 H-02 k17167767e34c8c51'
X=引擎的夾讓基準必紅
case "${1:-}" in "") ;; hands) X=這台跑不成這支測試,基準必紅
  LIST='3 H-02 k0ace60892b4eb86e k0f7cfb17723c7036 k1de0954a224c0900 k3372f031d1cc6750 k3397b0513cdfc510 k4257794b6d7d89c3 k9e5921bfed88f0d1 kd3ecc39f5606c968 ke5a85c51d7a86327
3 H-02 k17167767e34c8c51';;
  *) echo "不認得 $1"; exit 2;; esac
no() { echo "沒有記、沒有接:$1"; [ ! -f "$R/STOPPED" ] || tail -n 1 "$R/STOPPED"; exit 2; }
[ "$(cat "$W/.mine" 2>/dev/null)" = aib27-knives-68167a1f ] && [ "$(cat "$W/phase" 2>/dev/null)" = full ] || no "這台不是在全跑"
if ps -ww -o args= -p "$(cat "$W/pid" 2>/dev/null)" 2>/dev/null | grep -qF "$W/knives.sh"; then no "還在跑"; fi
n=$(cat "$W/lane"); L=$(printf '%s\n' "$LIST" | grep "^$n ") || no "不認得第 ${n} 台"
k=$(tail -n 1 "$R/STOPPED" 2>/dev/null | LC_ALL=C sed -nE 's/^.* [A-Z]+-[0-9]+:(k[0-9a-f]{16}) 的基準紅了$/\1/p')
[ -n "$k" ] || no "停的原因不是沒改時就紅,要人看"
case " $(printf '%s' "$L" | tr '\n' ' ') " in *" $k "*) ;; *) no "${k} 不在這台的名單裡,要人看";; esac
parked() { cut -f1 "$R/parked.tsv" 2>/dev/null | grep -qx "$1"; }
if parked "$k"; then no "${k} 已經記過了還停,要人看"; fi
if [ -s "$R/parked.tsv" ] && [ -n "$(tail -c 1 "$R/parked.tsv")" ]; then echo >> "$R/parked.tsv"; fi
c=0
for w in $L; do
  case "$w" in
    [0-9]) ;;
    [A-Z]-[0-9]*) b=$w;;
    k*) x=$X; [ "$w" != k17167767e34c8c51 ] || x=引擎的夾讓基準必紅
      parked "$w" || { printf '%s\t%s\t%s\t手動\n' "$w" "$b" "$x" >> "$R/parked.tsv" && c=$((c+1)); };;
  esac
done
echo "$(date '+%m-%d %H:%M:%S')  記成要人看 ${c} 把(${X}),其他接著跑" >> "$W/log.txt"
echo "第 ${n} 台:記了 ${c} 把"
exec bash "$W/knives.sh" go-on
