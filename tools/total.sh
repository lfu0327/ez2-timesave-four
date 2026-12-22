#!/bin/bash
# 最後的總核對:大跑的單子加引擎不排的名單,逐把點名。只讀。回 0 才是全部算數。
#   bash tools/total.sh 提交前8碼 全部的計畫.json knife-watch 每一個夾…
# 每一個夾 = 三台大跑的 run(包整包解開)、789 把的 run、每一次補跑的 run。
# 從頭沒開過的那台:UNUSED=3 bash tools/total.sh …
set -euo pipefail
S=$1; P=$(realpath "$2"); K=$(realpath "$3"); shift 3; D=(); for d in "$@"; do D+=("$(realpath "$d")"); done; cd "$(dirname "$0")/../lists/after-swap"
[[ $S =~ ^[0-9a-f]{8}$ && ${#D[@]} -gt 0 ]] || { echo "提交要 8 碼,後面至少一個夾"; exit 2; }
for d in "${D[@]}"; do [ "$(head -c 8 "$d/same.txt" 2>/dev/null)" = "$S" ] || { echo "$d 不是 $S 的夾(要給裡面有 same.txt 的 run)"; exit 2; }; done
T=$(mktemp); trap 'rm -f -- "${T:?}"' EXIT
cat "order-$S.tsv" "other-$S.tsv" > "$T"
"$K" total --plan "$P" --lists . --unused "${UNUSED:-}" "$T" "${D[@]}"
