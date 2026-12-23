#!/bin/bash
# aib 換版演練的帶路程式:在測試 Mac 上照順序做,一步沒過就不給做下一步。2026-12-23。
#   bash aib28-drill.sh unpack <換版包.zip> <zip的sha256>   從包裡拿出要用的三個檔,逐個核 sha256
#   bash aib28-drill.sh old      只讀:舊版那兩支還在不在(sha256 照包裡的正式設定檔)
#   bash aib28-drill.sh fill <正式版的夾>   只讀正式版收據,寫出演練用的設定檔
#   bash aib28-drill.sh fresh    開一個終端機視窗做新裝演練(aib28-fresh.sh)
#   bash aib28-drill.sh swap     開一個終端機視窗做升級、自動退回、手動退回(swap28.sh drill-all)
#   bash aib28-drill.sh look     看做到哪
# 只寫自己這個夾裡的檔,不碰真的 aib,不刪東西,做過的不重跑。aib28-fresh.sh 要放在同一個夾。
set -u; umask 077
D=$(cd "$(dirname "$0")" && pwd -P) || exit 1; cd "$D" || exit 1
OLD="$HOME/aib27-release-68167a1f-r2/out"; LABEL=app.ez2.aibd.drill28; PORT=47971
no() { echo "停:$*"; exit 1; }
sha() { shasum -a 256 "$1" 2>/dev/null | cut -c1-64; }
v() { sed -n "s/^$1=//p" "$2" | tail -n 1; }   # 設定檔的一格
term() {  # 要在一般終端機視窗跑,背景的不行
  [ ! -e "$1.txt" ] || no "$1 做過了(${D}/$1.txt)。不重跑,先給人看"
  chmod +x "$1.command" && open "$1.command" || no "開不了終端機視窗"
  k=0; while [ ! -f "$1.txt" ] && [ $k -lt 20 ]; do sleep 1; k=$((k+1)); done; [ -f "$1.txt" ] && echo "開始了,用 look 看" || no "20 秒了還沒開始,看那台的螢幕"
}
case "${1:-}" in
  unpack) z=${2:-}; [ "${#3}" = 64 ] 2>/dev/null && [ "$(sha "$z")" = "$3" ] || no "包不在,或 sha256 不對"
    [ ! -e swap28.sh ] || no "已經拿出來過了"
    unzip -p "$z" '*/SHA256SUMS' > sums || no "包裡沒有 SHA256SUMS"
    # 包裡的中文檔名在別台可能變亂碼:用尾巴認,存成英文名
    for p in 'swap28.sh|*/swap28.sh|swap28\.sh$' 'rb27-check.sh|*27-*.sh|27-.*\.sh$' 'base.conf|*/conf-28-*.conf|conf-28-.*\.conf$'; do
      n=${p%%|*}; g=${p#*|}; e=${g#*|}; g=${g%%|*}; w=$(LC_ALL=C grep -E "$e" sums | cut -c1-64)
      [ "${#w}" = 64 ] || no "SHA256SUMS 裡認不出 ${n}"
      unzip -p "$z" "$g" > "$n.new" && [ "$(sha "$n.new")" = "$w" ] || no "${n} 拿不出來,或 sha256 不對"; mv "$n.new" "$n"; echo "OK $w  $n"
    done; for x in swap28.sh rb27-check.sh aib28-fresh.sh; do /bin/bash -n "$x" || no "$x 讀不過"; done; echo "UNPACK-OK";;
  old) [ -f base.conf ] || no "先做 unpack"
    for k in AIBD:aibd CAPTURE:aib-capture; do f="$OLD/${k#*:}"; [ "$(sha "$f")" = "$(v "OLD_${k%:*}_SHA" base.conf)" ] || no "${f} 不在,或 sha256 不對"; echo "OK $(sha "$f")  $f"; done; echo "OLD-OK";;
  fill) [ -f base.conf ] || no "先做 unpack"; R=$(cd "${2:-/x}" 2>/dev/null && pwd -P) || no "沒有正式版的夾 ${2:-}"
    grep -qx '結論:編好了,核對都過' "$R/receipt.txt" 2>/dev/null || no "正式版收據不是「編好了,核對都過」"
    a=$(awk '$2=="aibd"{print $1}' "$R/SHA256SUMS"); c=$(awk '$2=="aib-capture"{print $1}' "$R/SHA256SUMS"); h=$(awk '$2=="aibd"{print $1}' "$R/CDHASHES")
    t=$(sed -n 's/^提交:\([0-9a-f]*\) .*/\1/p' "$R/receipt.txt"); l=$(awk 'NR==1{print $NF}' "$R/version.txt")
    [ "${#a}-${#c}-${#h}-${#t}" = 64-64-40-40 ] && [ "$(sha "$R/out/aibd")" = "$a" ] && [ "$(sha "$R/out/aib-capture")" = "$c" ] || no "正式版的檔和收據對不上"
    # 照正式的設定檔,只換掉演練不一樣的格子。演練時 ~/ 會被解成暫時的家目錄,所以一律寫完整路徑
    { LC_ALL=C grep -vE '^(MODE|LABEL|PORT|HOME_DIR|WORK|PKG_SUMS|PREV_SUFFIX|KEEP_PREV_SUFFIX|RB27_CHECK|OLD_SRC_[A-Z]*|NEW_(AIBD|CAPTURE|AIBD_SHA|CAPTURE_SHA|CDHASH|COMMIT|LABEL))=' base.conf
      printf '%s\n' MODE=drill "LABEL=$LABEL" "PORT=$PORT" "WORK=$D/work" "RB27_CHECK=$D/rb27-check.sh" PREV_SUFFIX=prev-drill28 KEEP_PREV_SUFFIX=prev-none \
        "OLD_SRC_AIBD=$OLD/aibd" "OLD_SRC_CAPTURE=$OLD/aib-capture" "NEW_AIBD=$R/out/aibd" "NEW_CAPTURE=$R/out/aib-capture" \
        "NEW_AIBD_SHA=$a" "NEW_CAPTURE_SHA=$c" "NEW_CDHASH=$h" "NEW_COMMIT=$t" "NEW_LABEL=$l"; } > drill.conf
    tail -n 5 drill.conf; echo "FILL-OK";;
  fresh) [ -f drill.conf ] || no "先做 fill"
    printf 'cd "%s" && { bash aib28-fresh.sh "%s" "%s" %s %s "%s|%s"; echo "結束碼 $?"; } 2>&1 | tee fresh.txt\n' "$D" "$(v NEW_AIBD drill.conf)" "$(v NEW_CAPTURE drill.conf)" \
      "$(v NEW_AIBD_SHA drill.conf)" "$(v NEW_CAPTURE_SHA drill.conf)" "$(v NEW_VERSION drill.conf)" "$(v NEW_LABEL drill.conf)" > fresh.command; term fresh;;
  swap) grep -q 'FRESH-OK' fresh.txt 2>/dev/null && grep -q '^結束碼 0$' fresh.txt || no "新裝那一步還沒過"
    u=$(ps -axwwo pid=,comm= | LC_ALL=C awk '{p=$1;c=$0;sub(/^ *[0-9]+ +/,"",c);n=split(c,a,"/");if(a[n]~/^(cargo|cargo-clippy|clippy-driver|rustc|rustdoc|aib-knife|aib-xtask|aib-lease|knife-watch)$/)print "  "p" "a[n]}'); [ -z "$u" ] || { echo "$u"; no "有刀、測試或編譯在跑,等它完"; }
    printf 'cd "%s" && { bash swap28.sh drill-all drill.conf; echo "結束碼 $?"; } 2>&1 | tee swap.txt\n' "$D" > swap.command; term swap;;
  look) for x in fresh swap; do [ ! -f $x.txt ] || { echo "== $x"; cat $x.txt; }; done
    if grep -q '^結束碼 [1-9]' fresh.txt 2>/dev/null || grep -q '^結束碼 [1-9]' swap.txt 2>/dev/null; then echo "== 沒過,停在這裡"
    elif grep -q '^DRILL-OK' swap.txt 2>/dev/null && grep -q '^結束碼 0$' swap.txt; then   # 收拾也要乾淨:標籤和埠自己再看一次
      if launchctl print "gui/$(id -u)/$LABEL" >/dev/null 2>&1 || [ -n "$(lsof -nP -iTCP:$PORT -sTCP:LISTEN -t 2>/dev/null)" ]; then echo "== 兩輪都過,但演練的標籤或埠還在,停在這裡"; else echo "== 全部過了"; fi
    elif [ -f swap.txt ]; then echo "== 升級和退回還在跑"; elif grep -q FRESH-OK fresh.txt 2>/dev/null; then echo "== 新裝過了,可以做 swap"; elif [ -f fresh.txt ]; then echo "== 新裝還在跑"; else echo "== 還沒開始"; fi;;
  *) sed -n 2,9p "$0"; exit 2;;
esac
