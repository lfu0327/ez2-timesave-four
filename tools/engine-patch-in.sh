# 下面兩段由 new-round.sh 放進開跑程式:引擎補丁要對得上、驗過,才拿來跑刀
engine_patch() {
  P="$REAL/aib__V__-engine.patch"
  rm -f -- "${KIT:?}"   # 上一次打的工具包,引擎可能不同
  [ -f "$P" ] && [ ! -L "$P" ] && [ "$(sha "$P")" = __ES__ ] || { say "引擎補丁(${P})不在,或 sha256 不對"; return 1; }
  iso git -C "$W/eng" apply --index "$P" && iso git -C "$W/eng" -c user.name=aib -c user.email=aib@invalid commit -q -m "engine patch" \
    && [ "$(git -C "$W/eng" rev-parse 'HEAD^{tree}')" = __ET__ ] || { say "引擎補丁套完不是審過的樣子"; return 1; }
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
  iso "$W/bin/aib-knife" --repo "$W/src" --from-commit "$F" --workers 1 --spec "$W/ts/lists/after-swap/engine2-__S__.json" > "$K.1" 2>&1 < /dev/null; r=$?; cat "$K.1" >> "$K"; n=$(grep -c '^BIT ' "$K.1"); rm -f -- "$K.1"
  [ "$r" = 0 ] && [ "$n" = 2 ] || { say "產品那兩把沒有都咬到(${n}/2),看 engine-check.txt"; return 1; }
  say "引擎驗過:自己的測試、兩個刀檔、產品的兩把都對"
}
