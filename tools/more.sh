#!/bin/bash
# 大跑跑完以後的補跑:從各台的帳列名單,再照 aib27-rest.sh 產一支開跑程式。只列、只寫,不跑刀。在 Linux 雲端跑。
#   bash tools/more.sh 名字(例 a,小寫一個字) 版號(27) 提交前8碼 全部的計畫.json knife-watch 各台的run夾… 789把的run夾
# 寫出:lists/after-swap/more-<前8碼>-<名字>.tsv、tools/aib<版號>-more-<名字>.sh。看過、推上 git,才拿去測試 Mac。
# 它在自己的夾 ~/aib<版號>m<名字> 裡跑,和大跑、789 把的不混;最後每個夾一起給 tools/total.sh 對。
# 三台大跑的夾都要給;試過就不用的那台給它的 try;從頭沒開過的:UNUSED=3 bash tools/more.sh …
set -euo pipefail
N=$1; V=$2; S=$3; P=$4; K=$(realpath "$5"); shift 5; D=(); for d in "$@"; do D+=("$(realpath "$d")"); done; P=$(realpath "$P"); cd "$(dirname "$0")/.."
[[ $N =~ ^[a-z]$ && $V =~ ^[0-9]+$ && $S =~ ^[0-9a-f]{8}$ ]] || { echo "名字要一個小寫字母,版號要數字,提交要 8 碼"; exit 2; }
for d in "${D[@]}"; do [ "$(head -c 8 "$d/same.txt" 2>/dev/null)" = "$S" ] || { echo "$d 不是 $S 的夾(要給裡面有 same.txt 的 run)"; exit 2; }; done
L=lists/after-swap/more-$S-$N.tsv; T=tools/aib$V-more-$N.sh; R=tools/aib$V-rest.sh
for f in "$L" "$T"; do [ ! -e "$f" ] || { echo "$f 已經有,不蓋"; exit 1; }; done
"$K" more --unused "${UNUSED:-}" --order "lists/after-swap/order-$S.tsv" --plan "$P" --out "$L" "${D[@]}"
[ -s "$L" ] || { rm -f -- "${L:?}"; echo "沒有要補跑的"; exit 0; }
sed -e "s/aib${V}r/aib${V}m$N/g; s/aib$V-rest/aib$V-more-$N/g" -e "s#^IDS=.*#IDS=$L#" -e "2s|.*|# 大跑的補跑($S,名單 $L):還沒有結果的,和基準紅過的測試咬到的刀。只在一台測試 Mac 跑。|" "$R" > "$T"
bash -n "$T"; grep -q "^IDS=$L\$" "$T" && ! grep -q "aib${V}r[/\"]" "$T" || { echo "換字沒換乾淨"; exit 1; }
echo "好了:$L($(grep -c '^k' "$L") 把)、$T"
