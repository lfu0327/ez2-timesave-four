#!/bin/bash
# aib preview.28 新裝演練:在暫時的家目錄,從沒有到裝好、開起來、開兩席空席、解除安裝。只在測試 Mac 上做。2026-12-23。
#   bash aib28-fresh.sh <aibd> <aib-capture> <aibd的sha256> <aib-capture的sha256> <版本字,例 "0.2.0-preview.28|標籤">
# 另一個標籤、另一個埠、自己建的暫存夾。不碰真的 aib、不碰配對鑰匙(--no-pair-key)、不用 sudo。要在一般終端機視窗跑。
# 任何一步不對就停:先關掉這支自己開的,暫存夾留著給人看,不重試。
set -u; umask 077
LB=app.ez2.aibd.fresh28; PT=47981; DM="gui/$(id -u)"; REAL=$HOME; T=""; UP=0
A=${1:-}; C=${2:-}; AS=${3:-}; CS=${4:-}; V=${5:-}
[ $# = 5 ] || { sed -n 2,5p "$0"; exit 2; }
say() { echo "$(date '+%H:%M:%S')  $*"; }
sha() { shasum -a 256 "$1" 2>/dev/null | cut -c1-64; }
loaded() { launchctl print "$DM/$LB" >/dev/null 2>&1; }
owner() { lsof -nP -iTCP:"$PT" -sTCP:LISTEN -t 2>/dev/null | head -1; }
no() {  # 先關掉自己開的,再說話:視窗沒了,印字會讓整支先死
  trap '' HUP INT TERM; local k=0 m=""
  if [ "$UP" = 1 ]; then launchctl bootout "$DM/$LB" >/dev/null 2>&1; while loaded && [ $k -lt 30 ]; do sleep 1; k=$((k+1)); done; ! loaded || m="關不掉 ${LB},還在跑"; fi
  say "停:$*"; [ -z "$m" ] || say "$m"; [ -z "$T" ] || say "暫存夾留著:$T"; say "FRESH-FAIL"; exit 1
}
trap '' PIPE; trap 'no "被中斷"' HUP INT TERM
real() {  # 真的家目錄只看有沒有多出這次的東西,不讀內容
  ls -1 "$REAL/Library/LaunchAgents" "$REAL/.local/bin" "$REAL/Applications" "$REAL/Library/Application Support/app.Ez2.AIB" "$REAL/.ez2-aib/bin" 2>/dev/null
}
B() { env -u AIBD_PREVIEW -u AIBD_DATA_DIR HOME="$H" AIBD_BIND="127.0.0.1:$PT" "$@"; }
[ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || no "不是 Apple 晶片的 Mac"
[ "$(id -u)" != 0 ] || no "不要用 sudo"
[ -n "$AS" ] && [ "$(sha "$A")" = "$AS" ] && [ -n "$CS" ] && [ "$(sha "$C")" = "$CS" ] || no "兩個檔的 sha256 不對"
! loaded || no "已經有 ${LB}"
[ -z "$(owner)" ] || no "埠 ${PT} 有人在用"
R0=$(real)
T=$(mktemp -d "${TMPDIR:-/tmp}/aib28-fresh.XXXXXX") && T=$(cd "$T" && pwd -P) || no "建不了暫存夾"
H="$T/home"; mkdir -p "$H/Library/Logs" "$T/dl" && cp "$A" "$T/dl/aibd" && cp "$C" "$T/dl/aib-capture" && chmod 755 "$T/dl/aibd" "$T/dl/aib-capture" || no "放不進暫存夾"
say "1 裝(家目錄是空的)"
B "$T/dl/aibd" install --no-start --no-pair-key --label "$LB" --env HOME="$H" --env AIBD_BIND="127.0.0.1:$PT" > "$T/install.txt" 2>&1; r=$?
sed 's/^/    /' "$T/install.txt"
[ "$r" = 0 ] && grep -q '^COPIED ' "$T/install.txt" && grep -q '^PLIST ' "$T/install.txt" || no "安裝沒成(代碼 ${r})"
I="$H/.local/bin/aibd"; P="$H/Library/LaunchAgents/$LB.plist"
[ "$(sha "$I")" = "$AS" ] && [ "$(sha "$H/.local/bin/aib-capture")" = "$CS" ] && [ -f "$P" ] || no "裝好的檔不對"
say "2 開起來"
UP=1; launchctl bootstrap "$DM" "$P" || no "launchctl 開不了"
i=0; h=""
while [ $i -lt 60 ]; do
  p=$(launchctl print "$DM/$LB" 2>/dev/null | awk '/^[ \t]*pid = /{print $3; exit}')
  h=$(curl -s -m 5 "http://127.0.0.1:$PT/api/v1/health" | perl -MJSON::PP -e 'local $/; my $v=eval{decode_json(<STDIN>)} or exit 0; print join("|",map{defined $_?$_:""}@$v{qw(status version local_label)})')
  [ -n "$p" ] && [ "$p" = "$(owner)" ] && [ "$h" = "ok|$V" ] && break; sleep 1; i=$((i+1))
done
[ $i -lt 60 ] || no "60 秒沒起來(health「${h}」)"
say "起來了 pid=${p},health ${h}"
curl -s -m 5 "http://127.0.0.1:$PT/api/version" | grep -q '"code":"unauthorized"' || no "沒登入也進得去"
n=$(curl -s -m 20 "http://127.0.0.1:$PT/ws.js" | wc -c | tr -d ' '); [ "$n" -gt 1000000 ] || no "網頁只有 ${n} 位元組"
say "3 開兩席空席"
B "$I" ctl seat create fresh-a >/dev/null 2>&1 && B "$I" ctl seat create fresh-b >/dev/null 2>&1 || no "開不了席"
n=$(B "$I" ctl seats 2>/dev/null | grep -c '^seat_'); [ "$n" = 2 ] || no "席數是 ${n},要 2"
sleep 30; [ "$(owner)" = "$p" ] || no "30 秒後不是同一個在跑"
G="$H/Library/Application Support/app.Ez2.AIB/aibd.log"; [ -s "$G" ] || no "沒有紀錄檔(${G})"
n=$(cat "$G" "$H/Library/Logs/ez2-aibd.log" 2>/dev/null | grep -c '"level":"ERROR"'); [ "$n" = 0 ] || no "紀錄有 ${n} 行 ERROR(${G})"
say "4 解除安裝"
B "$I" uninstall --yes --label "$LB" > "$T/uninstall.txt" 2>&1; r=$?; sed 's/^/    /' "$T/uninstall.txt"
i=0; while loaded && [ $i -lt 30 ]; do sleep 1; i=$((i+1)); done
[ "$r" = 0 ] && ! loaded && [ -z "$(owner)" ] && [ ! -e "$I" ] && [ ! -e "$P" ] || no "解除安裝沒乾淨(代碼 ${r})"
UP=0; [ -f "$H/Library/Application Support/app.Ez2.AIB/aibd.sqlite" ] || no "資料被刪掉了(應該留著)"
R1=$(real); [ "$R1" = "$R0" ] || { diff <(echo "$R0") <(echo "$R1"); no "真的家目錄多了或少了上面的檔(可能是別的程式放的,給人看)"; }
case "$T" in */aib28-fresh.??????) [ -O "$T" ] && [ ! -L "$T" ] && rm -rf -- "${T:?}";; esac; [ ! -e "$T" ] || no "暫存夾沒清掉"
say "FRESH-OK 新裝、開起來、兩席、解除安裝都過,暫存夾清了"
