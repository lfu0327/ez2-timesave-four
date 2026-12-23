#!/bin/bash
# 只讀:大跑刀每一把「紅的那一句」,和「沒改就紅」時的全文。引擎本來就寫在每一趟的 run.out,這支只是抄出來,不碰正在跑的東西。
#   bash reds.sh <跑刀的夾,例如 aib28k> [編號…]     沒給編號 = F-01 那張單子上的;給 all = 全部
# 在那台上跑,或 ssh 那台 'bash -s aib28k' < reds.sh。印出來的家目錄會換成 ~。結束碼 0 都抄到,1 有的沒抄到,2 用法。
set -u; export LC_ALL=C
d=${1:-}; case "$d" in ''|*[!A-Za-z0-9._-]*) sed -n 2,4p "$0" 2>/dev/null; exit 2;; esac; shift
R="$HOME/$d/run"; [ -d "$R/passes" ] || { echo "沒有 ~/$d/run/passes"; exit 2; }
if [ $# = 0 ]; then set -- $(awk -F'\t' '$1=="F-01"{print $2}' "$R/order.tsv" 2>/dev/null); [ $# != 0 ] || { echo "單子上沒有 F-01,請給編號"; exit 2; }; fi
hide() { sed -E "s#$(printf '%s' "$HOME" | sed 's/[.[*^$()+?{|\\#]/\\&/g')#~#g; s#/(private/)?var/folders/[^ \"']*#(暫存夾)#g"; }
find "$R/passes" -type f -name 'run*.out' | sort | while IFS= read -r f; do
  p=${f#"$R/passes/"}; awk -v want=" $* " -v p="${p%/*}" '
    function due() { if (k != "") print "紅\t" k "\t" p "\t" (at == "" ? "(引擎沒抄到 panic)" : at) "\t" why; k = "" }
    /^(BIT|SURVIVED|NOT-FALLEN|NOT-RUN|CONTROL|SUMMARY|SOURCE|TREE|INPUT)/ { due(); base = 0 }
    /^BIT / { if ((want == " all " || index(want, " " $2 " ")) && $0 !~ / reused=1 /) { k = $2; at = why = ""; n = 0 }; next }
    /^NOT-RUN .* reason=baseline/ { if (want == " all " || index(want, " " $2 " ")) { base = 1; print "沒改就紅\t" $2 "\t" p "\t" $0 }; next }
    base && /^  \| / { print "  | " substr($0, 5, 400); next }
    k != "" && /^  PANIC / && n < 3 { n++; at = at (at == "" ? "" : " ; ") substr($0, 9, 300) }
    k != "" && /^  REASON / && n <= 3 { why = why (why == "" ? "" : " ; ") substr($0, 10, 300) }
    END { due() }' "$f"
done | tr -d '\r' | hide > "${TMPDIR:-/tmp}/reds.$$"; trap 'rm -f "${TMPDIR:-/tmp}/reds.$$"' EXIT
cat "${TMPDIR:-/tmp}/reds.$$"; [ "$1" != all ] || exit 0
miss=; for k in "$@"; do awk -F'\t' -v k="$k" '$1=="紅" && $2==k {f=1} END{exit !f}' "${TMPDIR:-/tmp}/reds.$$" || miss="$miss $k"; done
echo "要 $# 把,沒抄到的:${miss:- 0 把}"; [ -z "$miss" ]
