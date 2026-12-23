#!/bin/bash
# 送檔:產品和刀單打成檔,用 ssh 送進測試機、收回來、清掉。產品和刀單不從 GitHub 抓。
# 雲端(在不准推的那一份本倉裡,刀單都提交好以後):
#   bash tools/local-carry.sh pack 版號 送檔夾 產品提交40碼
# 有 ssh 的那台(送檔夾裡就有這支;每個動作對一台):
#   bash local-carry.sh send 主機 清單的sha256       送、在那台核對
#   bash local-carry.sh back 主機 k                  打包、收回、核對。k 大跑,r 789 把,ma 補跑 a
#   bash local-carry.sh wipe 主機 k 收據包的sha256   這台有同一份才清那台
#   bash local-carry.sh unsend 主機                  送了沒開跑、或要換一份:只清送檔夾和工具包
set -euo pipefail
sha() { shasum -a 256 "$1" 2>/dev/null | awk '{print $1}'; }
no() { echo "停:$1" >&2; exit 1; }
hex() { [ "${#1}" = "$2" ] && case "$1" in *[!0-9a-f]*) false;; esac; }
cmd=${1:-}; shift || true
if [ "$cmd" = pack ]; then
  V=$1; O=$(cd "$2" && pwd -P); F=$3; cd "$(dirname "$0")/.."
  hex "$F" 40 || no "產品提交要 40 碼"
  [ "$(git remote get-url --push origin)" = no-push ] || no "這一份本倉推得出去。先 git remote set-url --push origin no-push"
  [ -z "$(git status --porcelain)" ] || no "還有沒提交的"
  T=$(git rev-parse HEAD); S=${F:0:8}; U=${T:0:8}
  [ -f "$O/src-$S.bundle" ] || no "送檔夾裡沒有 src-$S.bundle(new-round.sh 會做)"
  for x in "tools/aib$V"-{knives,knives2,knives3,rest}.sh; do grep -q "SB=$(sha "$O/src-$S.bundle")\$" "$x" || no "$x 裡的 sha256 不是這一份原始碼"; done
  ! grep -q 還沒有人寫 "lists/after-swap/words-$S.txt" || no "words-$S.txt 還沒寫"
  git update-ref "refs/in/$U" "$T"; git bundle create -q "$O/ts-$U.bundle" "refs/in/$U" --not --remotes=origin; git update-ref -d "refs/in/$U"
  cp tools/local-carry.sh "tools/aib$V"-{knives,knives2,knives3,rest}.sh "$O/"
  # 照測試機的做法走一次:只從 GitHub 拿底,再疊上送檔
  t=$(mktemp -d); trap 'rm -rf -- "${t:?}"' EXIT
  for x in "src $F" "ts $T"; do set -- $x; f="tools/aib$V-knives.sh"
    if [ "$1" = src ]; then u=AIB; b=FB; else u=TSF; b=TSB; fi
    u=$(sed -n "s/.*[; ]*$u=\([^;]*\).*/\1/p" "$f" | head -1); b=$(sed -n "s/.*[; ]$b=\([^; ]*\).*/\1/p" "$f" | head -1)
    git clone -q --branch "$b" "$u" "$t/$1"
    ! git -C "$t/$1" cat-file -e "$2^{commit}" 2>/dev/null || no "$1 的提交在 GitHub 就拿得到:不用送檔,或已經推出去了"
    git -C "$t/$1" -c transfer.fsckObjects=true fetch -q "$O/$1-${2:0:8}.bundle" "refs/in/${2:0:8}"
    git -C "$t/$1" checkout -q --detach "$2"; [ "$(git -C "$t/$1" rev-parse HEAD)" = "$2" ] || no "$1 疊不起來"
    echo "$1 $2:底加送檔,疊得起來"; done
  cd "$O"; echo "$V" > VERSION; shasum -a 256 VERSION local-carry.sh aib"$V"-*.sh "src-$S.bundle" "ts-$U.bundle" > "SUMS-$U"; chmod -R go-rwx .
  echo "本倉提交 $T"; echo "清單 SUMS-$U sha256 $(sha "SUMS-$U")"; du -sh . | cut -f1; exit
fi
H=${1:-}; [[ $H =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ ]] || { sed -n 2,10p "$0"; exit 2; }
D=$(cd "$(dirname "$0")" && pwd -P); V=$(cat "$D/VERSION"); [[ $V =~ ^[0-9]+$ ]] || no "VERSION 看不懂"; B="$D/back"
case "$cmd" in
  send) hex "${2:-}" 64 || no "要給清單的 sha256"
    L=""; for x in "$D"/SUMS-*; do [ "$(sha "$x")" != "$2" ] || L=$(basename "$x"); done; [ -n "$L" ] || no "沒有這個 sha256 的清單"
    ( cd "$D" && shasum -a 256 -c "$L" ) || no "這台上的檔不對,沒有送"
    # 先放旁邊、對過才放進去;已經有的不蓋,內容不一樣會停
    R="umask 077; d=\$HOME/aib$V-in; [ ! -L \"\$d\" ] && mkdir -p \"\$d/part\" && chmod 700 \"\$d\" && cd \"\$d/part\" && tar xf - && shasum -a 256 -c $L || exit 1; [ \"\$(shasum -a 256 $L | cut -c1-64)\" = $2 ] || exit 1; for x in *; do [ -e \"../\$x\" ] || mv \"\$x\" ../; done; cd .. && rm -rf -- \"\$d/part\" && shasum -a 256 -c $L >/dev/null"
    ( cd "$D" && tar cf - "$L" $(awk '{print $2}' "$L") ) | ssh "$H" "bash -c '$R'" || no "$H 上核對不對,不要開跑。還沒開跑過就 unsend 再送"
    echo "$H:送到 ~/aib$V-in,每一個檔都對";;
  unsend)
    ssh "$H" "bash -c 'd=\$HOME/aib$V-in; for x in \$HOME/aib$V[krm]*/; do [ ! -d \"\$x\" ] || { echo \"開跑過了,用 back、wipe:\$x\"; exit 1; }; done; [ -d \"\$d\" ] && [ ! -L \"\$d\" ] && cd \"\$d\" || { echo \"沒有送檔夾\"; exit 1; }; rm -rf -- \"\$d/part\"; rm -f -- .DS_Store VERSION local-carry.sh SUMS-* src-*.bundle ts-*.bundle aib$V-*.sh; cd .. && rmdir \"\$d\" && rm -f -- \"\$HOME/aib${V}k-kit.tgz\" \"\$HOME/aib${V}k-kit.tgz.tmp\" && echo 送檔夾和工具包清好了。這台還有的: && { ls -d \"\$HOME\"/aib$V* 2>/dev/null || echo 沒有; }'";;
  back|wipe) K=${2:-}; [[ $K =~ ^(k|r|m[a-z])$ ]] || no "要說收哪一支:k、r 或 ma"; W="aib$V$K"
    if [ "$cmd" = back ]; then
      o=$(ssh "$H" "bash ~/$W/knives.sh pack | tail -1") || no "打包沒成:$o"
      p=$(echo "$o" | awk '{print $1}'); s=$(echo "$o" | awk '{print $3}'); n=$(basename "$p"); hex "$s" 64 && [[ $n =~ ^$W-[A-Za-z0-9-]+\.tgz$ ]] || no "看不懂:$o"
      mkdir -p "$B/$H"; chmod 700 "$B" "$B/$H"; ( umask 077; ssh "$H" "cat ~/$n" > "$B/$H/$n" ); [ "$(sha "$B/$H/$n")" = "$s" ] || no "收回來的 sha256 不對"
      echo "$H:$B/$H/$n sha256 $s"
    else hex "${3:-}" 64 || no "要給收據包的 sha256"
      ok=0; for x in "$B/$H/$W"-*.tgz; do [ "$(sha "$x")" != "$3" ] || ok=1; done; [ $ok = 1 ] || no "這台沒有收到這一包,不清"
      ssh "$H" "bash ~/$W/knives.sh wipe $3"
    fi;;
  *) sed -n 2,10p "$0"; exit 2;;
esac
