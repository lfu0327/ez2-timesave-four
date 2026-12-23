#!/bin/bash
# 只讀:大跑刀每一把「紅的那一句」,和「沒改就紅」時的全文。引擎本來就寫在每一趟的 run.out,這支只是抄出來,不碰正在跑的東西。
#   bash reds.sh <跑刀的夾,例如 aib28k> [編號…]     沒給編號 = F-01 那張單子上的;給 all = 全部
# 在那台上跑,或 ssh 那台 'bash -s aib28k' < reds.sh。印出來的家目錄會換成 ~。結束碼 0 都抄到,1 有的沒抄到,2 用法或寫不了暫存檔。
set -u; export LC_ALL=C
d=${1:-}; case "$d" in ''|*[!A-Za-z0-9._-]*) echo "用法:reds.sh <跑刀的夾,例如 aib28k> [編號…|all]"; exit 2;; esac; shift
R="$HOME/$d/run"; [ -d "$R/passes" ] || { echo "沒有 ~/$d/run/passes"; exit 2; }
if [ $# = 0 ]; then set -- $(awk -F'\t' '$1=="F-01"{print $2}' "$R/order.tsv" 2>/dev/null); [ $# != 0 ] || { echo "單子上沒有 F-01,請給編號"; exit 2; }; fi
O=$(mktemp "${TMPDIR:-/tmp}/reds.XXXXXX") || { echo "寫不了暫存檔"; exit 2; }; trap 'rm -f "$O"' EXIT
hide() { sed -E "s#$(printf '%s' "$HOME" | sed 's/[.[*^$()+?{|\\#]/\\&/g')#~#g; s#/(private/)?var/folders/[^ \"']*#(暫存夾)#g"; }
void=$(cat "$R/not-counted.tsv" 2>/dev/null | cut -f1 | tr '\n' ' '); gone=$(awk -F'\t' '{printf "%s@%s ",$1,$2}' "$R/voided.tsv" 2>/dev/null)
find "$R/passes" -type f -name 'run*.out' | sort | while IFS= read -r f; do
  p=${f#"$R/passes/"}; p=${p%/*}; awk -v want=" $* " -v p="$p" -v void=" $void " -v gone=" $gone " '
    function mark(x) { return (index(void, " " p " ") || index(void, " " substr(p, 1, index(p "/", "/") - 1) " ") || index(gone, " " x "@" p " ") || index(gone, " " x "@" substr(p, 1, index(p "/", "/") - 1) " ")) ? "(這一趟後來不算)" : "" }
    function mine(x) { return want == " all " || index(want, " " x " ") }
    function due() { if (k != "") print (at == "" ? "咬到但沒那一句" : "紅") "\t" k "\t" p mark(k) "\t" at "\t" why; k = "" }
    function base_out(x, l,  i) { print "沒改就紅\t" x "\t" p mark(x) "\t" l (x == bk ? "" : " (全文是 " bk " 那一次的)"); for (i = 1; i <= bn; i++) print bt[i] }
    /^(BIT|SURVIVED|NOT-FALLEN|NOT-RUN|CONTROL|SUMMARY|SOURCE|TREE|INPUT)/ { due(); if (hold != "") { base_out(hold, hl); hold = "" }; base = 0 }
    /^BIT / { if (mine($2) && $0 !~ / reused=1 /) { k = $2; at = why = ""; n = 0 }; next }
    /^NOT-RUN .* reason=baseline_spawn_error/ { if (mine($2)) print "沒跑起來\t" $2 "\t" p "\t" $0; next }
    /^NOT-RUN .* reason=baseline\(same command/ { if (mine($2)) base_out($2, $0); next }
    /^NOT-RUN .* reason=baseline\(/ { base = 1; bn = 0; bk = $2; if (mine($2)) { hold = $2; hl = $0 }; next }
    base && /^  \| / { bt[++bn] = "  | " substr($0, 5, 400); next }
    k != "" && /^  PANIC / { n++; if (n <= 3) at = at (at == "" ? "" : " ; ") substr($0, 9, 300) }
    k != "" && /^  REASON / && n <= 3 { why = why (why == "" ? "" : " ; ") substr($0, 10, 300) }
    END { due(); if (hold != "") base_out(hold, hl) }' "$f"
done | tr -d '\r' | hide > "$O" || { echo "寫不了暫存檔"; exit 2; }
cat "$O"; got=$(awk -F'\t' '$1=="紅"' "$O" | wc -l | tr -d ' ')
if [ "$1" = all ]; then echo "抄到 $got 句"; [ "$got" != 0 ]; exit; fi
miss=; red=; for k in "$@"; do awk -F'\t' -v k="$k" '$1=="紅" && $2==k {f=1} END{exit !f}' "$O" && continue
  if awk -F'\t' -v k="$k" '$1=="沒改就紅" && $2==k {f=1} END{exit !f}' "$O"; then red="$red $k"; else miss="$miss $k"; fi; done
echo "要 $# 把;只有沒改就紅的:${red:- 0 把};沒抄到那一句的:${miss:- 0 把}"; [ -z "$miss$red" ]
