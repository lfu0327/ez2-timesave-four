#!/bin/bash
# aib preview.28 正式檔:編、簽、量雜湊。在跑過整包測試的那台測試 Mac 上做。照 aib27-release-r2.sh 改,2026-12-23。
#   開始   bash aib28-release.sh start <40碼>    (整包收據要是「全過」)
#          bash aib28-release.sh red-ok <40碼>   (整包有紅,但已逐支判過、Andy 說可以)
#          bash aib28-release.sh diag-ok <40碼>  (整包有紅,但紅的每一支都在 aib28-diag.sh 的收據裡綠;名字逐支對)
#   看進度 bash ~/aib28-release-<前10碼>/release.sh look
#   清     同上 clean    (只清編譯夾和下載的套件;兩個正式檔和收據留著)
# 只編、只放在自己新建的夾。不安裝、不換版、不碰鑰匙圈和 launchctl、不用 sudo。要連網:套件從頭下載。
set -u
D=$(cd "$(dirname "$0")" 2>/dev/null && pwd -P); F=${2:-}; [ ! -f "$D/want" ] || read -r F < "$D/want"
[ "${#F}" = 40 ] && case "$F" in *[!0-9a-f]*) false;; esac || { echo "用法:bash aib28-release.sh start <40碼>"; exit 2; }
S10=$(printf %.10s "$F"); L=pv28-r1-$S10; TG=aarch64-apple-darwin
WANT="aibd 0.2.0-preview.28 macos-aarch64 $L"
REAL=$HOME; W="$REAL/aib28-suite-$S10"; S="$W/src"; R="$REAL/aib28-release-$S10"; O="$R/out"
TC="${RUSTUP_HOME:-$REAL/.rustup}/toolchains/1.99.1-aarch64-apple-darwin/bin"
RP="$TC:/usr/bin:/bin:/usr/sbin:/sbin"; LEASE="$REAL/.ez2-aib/state/host-lease.json"; RID=aib28-release-$S10
NEED_GB=20
gb() { df -g "$REAL" | awk 'NR==2{print $4}'; }
drop() {  # 只刪這支自己建的
  for x in "$@"; do
    case "$x" in "$R/target"|"$R/cargo"|"$R/home") ;; *) echo "不刪 ${x}"; continue;; esac
    [ -d "$x" ] && [ ! -L "$x" ] && [ -O "$x" ] && rm -rf -- "${x:?}"
  done
}
awk() { LC_ALL=C command awk "$@"; }   # 行裡有切到一半的字也不會死
busy() { ps -axwwo pid=,comm= | awk '{p=$1;c=$0;sub(/^ *[0-9]+ +/,"",c);n=split(c,a,"/");if(a[n]~/^(cargo|cargo-clippy|clippy-driver|rustc|rustdoc|aib-knife|aib-xtask|aib-lease)$/)print "  "p" "a[n]}'; }
DG="$REAL/aib28-diag3-$S10"
suite_ok() {  # 整包收據除了 8 支紅,其他都要是過的
  local r="$W/receipt.txt"
  grep -q '^clippy:代碼 0$' "$r" && grep -q '^沒有網頁的 static_files:代碼 0$' "$r" && grep -q 'aib 的夾和開機項目 0 處不同' "$r" && grep -Eq '^整包:代碼 [0-9]+;過 [0-9]+,紅 8,' "$r" || { echo "整包收據除了 8 支紅以外還有別的沒過"; return; }
  [ "$(sed -n 's/^整包:.*開了 \([0-9]*\) 支程式,有結果 \([0-9]*\) 支$/\1 \2/p' "$r" | awk 'NF==2&&$1>0&&$2>=$1{print 1}')" = 1 ] && grep -q '^launchctl 測試用的小工作:.*跑後 0(要 0)$' "$r" || { echo "整包有程式沒跑出結果,或小工作沒清掉"; return; }
  [ -z "$(sed -n 's/^單獨跑 .*:代碼 //p' "$r" | grep -v '^0$')" ] || { echo "整包收據裡單獨跑的那支沒過"; return; }
  echo 對
}
diag_ok() {  # 只認「整包沒過的 8 支,每一支都單獨重驗綠」。名字從整包收據讀,綠從每次的原文重算,多一支少一支都不行;對不上就印原因
  local t b n k l i c=0 z=0
  [ "$(cat "$DG/.mine" 2>/dev/null)" = "aib28-diag3-$S10" ] && [ "$(head -n 1 "$DG/want")" = "$F" ] || { echo "找不到這個提交的重驗"; return; }
  grep -q '^結論:八支單獨重驗都綠$' "$DG/receipt.txt" 2>/dev/null || { echo "重驗的收據不是全綠"; return; }
  k=$(suite_ok); [ "$k" = 對 ] || { echo "$k"; return; }
  sed -n '/^紅的名單:$/,/^跑前跑後/p' "$W/receipt.txt" | awk '/^  .* :: /{sub(/^  /,"");sub(/ :: /,"\t");print}' | sort -u > "$DG/reds-again.tsv"
  while IFS='	' read -r b t; do
    c=$((c+1)); b=${b##*/}; b=${b%.rs}
    case "$t" in suite_run::tests::*) k=甲-suite_run; n=1;; *) k=乙-$b; n=1; [ "$b" != perm_raise ] || n=5;; esac
    [ "$(find "$DG/log" -name "$k-*.txt" | wc -l | tr -d ' ')" = "$n" ] || { echo "${t} 的次數不對"; return; }
    i=0; while [ $i -lt $n ]; do i=$((i+1)); l="$DG/log/$k-$i.txt"
      grep -aqF "test $t ... " "$l" && ! grep -aqF "test $t ... ignored" "$l" && grep -Eaq '^test result: ok\. [1-9][0-9]* passed; 0 failed;' "$l" && ! grep -aq '^test result: FAILED' "$l" || { echo "${t} 第 ${i} 次不是綠"; return; }
    done; [ $k != 甲-suite_run ] || z=$((z+1))
  done < "$DG/reds-again.tsv"
  [ $c = 8 ] && [ $z = 5 ] || { echo "整包紅的名字是 ${c} 個,不是 8 個"; return; }
  echo 對
}
src_ok() { [ "$(git -C "$S" rev-parse HEAD 2>/dev/null)" = "$F" ] && [ -z "$(git -C "$S" status --porcelain 2>/dev/null)" ]; }
start() {
  stop() { echo "沒有開始:$1"; exit 1; }
  [ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || stop "不是 Apple 晶片的 Mac"
  [ "$(id -u)" != 0 ] || stop "不要用 sudo"
  [ -f "$0" ] || stop "請先把檔存到那台,再用 bash 檔名 跑"
  [ -f "$W/receipt.txt" ] || stop "找不到整包測試的收據(${W}/receipt.txt)"
  V=$(sed -n 's/^結論://p' "$W/receipt.txt")
  [ "$V" = "全過" ] || [ "$1" = red-ok ] || [ "$1" = diag-ok ] || stop "整包測試是「${V}」。先把收據貼回來判"
  case "$V" in 全過|沒過) ;; *) stop "整包測試「${V}」,沒跑完不能編";; esac
  if [ "$1" = diag-ok ]; then
    [ "$V" = "沒過" ] || stop "diag-ok 只給整包「沒過」用,這張是「${V}」"
    X=$(diag_ok); [ "$X" = 對 ] || stop "重驗對不上:${X}"
    V="整包 8 紅,單獨重驗後綠,考題差 $(grep -cE "^  [0-9a-f]{40} " "$DG/stat.txt") 個只改考題的提交($(sed -n 2p "$DG/want"))。不是全過"
  fi
  [ -x "$TC/cargo" ] && [ -x "$TC/rustc" ] || stop "少 Rust 1.99.1(${TC})。先不要裝,告訴我們"
  xcrun --show-sdk-version >/dev/null 2>&1 || stop "少 Command Line Tools"
  src_ok || stop "原始碼不是乾淨的 ${S10}(${S})"
  [ ! -e "$R" ] || stop "已經有 ${R}。看進度用 look;不補編"
  B=$(busy); [ -z "$B" ] || { echo "$B"; stop "有人在編或在測,等它完"; }
  G=$(gb); [ "$G" -ge "$NEED_GB" ] || stop "只剩 ${G} GB,要 ${NEED_GB} GB"
  mkdir "$R" "$O" "$R/target" "$R/cargo" "$R/home" || stop "建不了 ${R}"
  echo "$RID" > "$R/.mine"; echo "$F" > "$R/want"; echo "$V" > "$R/suite-verdict"; [ "$1" != diag-ok ] || { echo "差在哪:"; cat "$DG/stat.txt"; echo "單獨重驗綠的八支:"; cut -f2 "$DG/reds-again.tsv" | sed 's/^/  /'; echo "Andy 的決定:"; sed 's/^/  /' "$DG/note.txt"; } > "$R/diag.txt"; cp "$0" "$R/release.sh"
  nohup /usr/bin/caffeinate -i -m -s /bin/bash "$R/release.sh" __run > "$R/run.out" 2>&1 < /dev/null &
  echo "開始編了(剩 ${G} GB)。關掉視窗沒關係。看進度:bash \"$R/release.sh\" look"
}
look() {
  [ -d "$R" ] || { echo "還沒開始過。"; return; }
  if [ -f "$R/receipt.txt" ]; then cat "$R/receipt.txt"; return; fi
  tail -n 3 "$R/progress.txt" 2>/dev/null; tail -n 1 "$R/build.log" 2>/dev/null | cut -c1-80
  if [ -f "$R/pid" ] && kill -0 "$(cat "$R/pid")" 2>/dev/null; then echo "(還在編)"; else echo "沒在編,也沒有收據:中途斷了。把上面貼回來。"; fi
}
say() { echo "$(date '+%m-%d %H:%M:%S')  $*" >> "$R/progress.txt"; }
iso() {  # 乾淨環境。路徑對照是後面的贏,所以家目錄放最前面(和 aibd-release.yml 一樣)
  env -i PATH="$RP" HOME="$R/home" USER="$(id -un)" LANG=en_US.UTF-8 ${TMPDIR:+TMPDIR="$TMPDIR"} \
    CARGO_HOME="$R/cargo" CARGO_TARGET_DIR="$R/target" CARGO_BUILD_JOBS=3 CARGO_TERM_COLOR=never GIT_TERMINAL_PROMPT=0 PYTHONDONTWRITEBYTECODE=1 \
    AIBD_LOCAL_LABEL="$L" AIB_CAPTURE_TARGET="$TG" \
    RUSTFLAGS="-D warnings --remap-path-prefix=$REAL=/home --remap-path-prefix=$R/cargo=/cargo --remap-path-prefix=$S=/src" "$@"
}
lease() { ( cd "$S" && env -i PATH="$TC:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin" HOME="$R/home" LANG=en_US.UTF-8 PYTHONDONTWRITEBYTECODE=1 AIB_HOST_LEASE_FILE="$LEASE" python3 aib/cli.py lease "$@" ) >> "$R/lease.txt" 2>&1; }
no_path() { local r=0; grep -a -q -F -e "$REAL" -e "$R" -e "$S" "$1" || r=$?; [ "$r" = 1 ]; }   # 只有「讀得到、而且沒有」才過
nodbg() {  # 有這台的路徑才做:拿掉除錯對照表,再查一次
  no_path "$1" && return 0
  /usr/bin/strip -S "$1" >> "$R/build.log" 2>&1 || return 1
  echo "${1##*/}:拿掉了除錯對照表" >> "$R/stripped.txt"; no_path "$1"
}
cdh() { codesign -dvvv "$1" 2>&1 | sed -n 's/^CDHash=\([0-9a-f]\{40\}\)$/\1/p'; }
finish() {
  [ "${GOT:-0}" = 1 ] && lease release --run-id "$RID"
  { echo "== preview.28 正式檔收據 =="
    echo "結論:${V2}"
    echo "提交:$(git -C "$S" rev-parse HEAD 2>/dev/null)  樹:$(git -C "$S" rev-parse 'HEAD^{tree}' 2>/dev/null)  改過的檔:$(git -C "$S" status --porcelain 2>/dev/null | wc -l | tr -d ' ')"
    echo "整包測試:$(cat "$R/suite-verdict")"
    cat "$R/diag.txt" 2>/dev/null
    echo "版本字:$(cat "$R/version.txt" 2>/dev/null)"
    cat "$R/SHA256SUMS" "$R/CDHASHES" "$R/capture-line.txt" "$R/stripped.txt" 2>/dev/null
    [ "$V2" != "編好了,核對都過" ] || { echo "七個值:"; echo "  aibd 路徑 ~/${O#"$REAL"/}/aibd"; echo "  aib-capture 路徑 ~/${O#"$REAL"/}/aib-capture"
      awk '{print "  "$2" sha256 "$1}' "$R/SHA256SUMS"; echo "  aibd CDHash $(cdh "$O/aibd")"; echo "  提交 ${F}"; echo "  標籤 ${L}"; }
    echo "$("$TC/rustc" -V);$(clang --version 2>/dev/null | head -1);SDK $(xcrun --show-sdk-version 2>/dev/null);macOS $(sw_vers -productVersion)"
    echo "還沒做:預覽、真帳號送一句(要 Andy 同意)、換上和退回演練。這張不是換版許可。"
    echo "這是候選,不是封口的版本:封口公告的 40 碼和上面不一樣,這兩個檔就作廢,要重編。"
    echo "紀錄寫法:刀沒跑完就先換版,是維護者這次的例外,安全席不同意(先換版)。28 的內容:安全席 22:04 看過,意見不擋。"
  } > "$R/receipt.tmp"; mv "$R/receipt.tmp" "$R/receipt.txt"; say "$V2"
}
run() {
  echo $$ > "$R/pid"; V2="中途斷了"; GOT=0; trap finish EXIT; trap 'V2="被外面停掉"; exit 1' TERM INT
  die() { V2="沒成:$1。不補編,整份貼回來"; exit 1; }
  lease acquire --owner aib28 --what "preview.28 正式檔" --run-id "$RID" --pid $$ --ttl 10800 --exclusive || die "租約拿不到,別人在用"
  GOT=1; cd "$S" || die "進不了原始碼夾"
  say "編 aibd"; iso cargo build --release --locked -p aibd --target "$TG" > "$R/build.log" 2>&1 || die "aibd 編不過,看 build.log"
  cp "$R/target/$TG/release/aibd" "$O/aibd" && nodbg "$O/aibd" || die "aibd 裡有這台的路徑"
  codesign -s - -f --options runtime --identifier app.Ez2.AIB.aibd "$O/aibd" >> "$R/build.log" 2>&1 || die "aibd 簽不了"
  say "編 aib-capture"; iso bash scripts/release/aib-capture-mac.sh "$O/aibd" "$O/aib-capture" > "$R/capture.out" 2>> "$R/build.log" || die "aib-capture 沒成"
  if ! no_path "$O/aib-capture"; then   # 拿掉以後要照原本的方式重簽,也重查三件
    chmod u+w "$O/aib-capture"; nodbg "$O/aib-capture" || die "aib-capture 裡有這台的路徑"
    codesign -s - -f --options runtime --identifier app.Ez2.AIB.capture "$O/aib-capture" >> "$R/build.log" 2>&1 || die "aib-capture 簽不了"
  fi
  for f in aibd aib-capture; do
    codesign -dvvv "$O/$f" 2>&1 | grep -Eq '^CodeDirectory .* flags=0x[0-9a-f]*\(.*runtime.*\)' || die "${f} 沒有開強化執行"
    e=$(codesign -d --entitlements - "$O/$f" 2>/dev/null) && [ -z "$e" ] || die "${f} 多了權限,或讀不到"
  done
  echo "aib-capture $(shasum -a 256 "$O/aib-capture" | cut -c1-64) for aibd $(cdh "$O/aibd")" > "$R/capture-line.txt"
  say "核對"
  iso "$O/aibd" --version > "$R/version.txt" 2>&1; [ "$(cat "$R/version.txt")" = "$WANT" ] || die "版本字不對"
  iso "$O/aibd" selfcheck --json > "$R/selfcheck.json" 2> "$R/selfcheck.err" || die "selfcheck 沒過"
  python3 -I -c 'import json,sys
a=[r for r in json.load(open(sys.argv[1])) if r.get("name")=="web_live"]
sys.exit(not(len(a)==1 and a[0].get("web_live")=="false"))' "$R/selfcheck.json" || die "web_live 不是 false,這是開發用的檔"
  for f in aibd aib-capture; do
    codesign -v --strict "$O/$f" 2>> "$R/build.log" || die "${f} 簽章不對"
    no_path "$O/$f" || die "${f} 裡有這台的路徑"
    c=$(cdh "$O/$f"); [ "${#c}" = 40 ] || die "${f} 讀不到 CDHash"; echo "$c  $f" >> "$R/CDHASHES"
  done
  [ "$("$O/aib-capture" expect)" = "$(cdh "$O/aibd")" ] || die "aib-capture 不是配這顆 aibd"
  chmod 555 "$O/aibd" "$O/aib-capture"; ( cd "$O" && shasum -a 256 aibd aib-capture ) > "$R/SHA256SUMS"
  src_ok || die "編完原始碼有變"
  [ "$(LC_ALL=C ls -A "$O" | tr '\n' ' ')" = "aib-capture aibd " ] || die "正式檔的夾裡多了別的"
  V2="編好了,核對都過"
}
case "${1:-}" in
  start|red-ok|diag-ok) start "$1";; suite-ok) suite_ok;; look) look;; __run) run;;
  clean) [ "$(cat "$R/.mine" 2>/dev/null)" = "$RID" ] && [ ! -L "$R" ] || { echo "沒有這支建的夾"; exit 1; }
    if [ -f "$R/pid" ] && kill -0 "$(cat "$R/pid")" 2>/dev/null; then echo "還在編,先不清"; exit 1; fi
    drop "$R/target" "$R/cargo" "$R/home"; echo "清好了。正式檔在 ${O},收據在 ${R}/receipt.txt";;
  *) echo "用法:start <40碼> | red-ok <40碼> | diag-ok <40碼> | look | clean"; exit 2;;
esac
