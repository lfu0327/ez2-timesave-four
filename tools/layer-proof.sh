#!/bin/bash
# 跑刀用的提交疊在換上去的提交上時,證明兩份只差測試和刀檔。只讀。印出來的整段貼進收據的話(words-<前8碼>.txt)。
#   bash tools/layer-proof.sh 產品的倉 換上去的40碼 跑刀的40碼
# 只要有一個檔不在測試、刀檔的夾裡,或權限、檔案種類變了,就停(結束碼 1):那份成績不能算換上去的那一版的。
set -euo pipefail
R=$1; A=$2; B=$3
for x in "$A" "$B"; do [[ $x =~ ^[0-9a-f]{40}$ ]] && [ "$(git -C "$R" rev-parse --verify -q "$x^{commit}")" = "$x" ] || { echo "停:沒有這個提交 $x"; exit 1; }; done
git -C "$R" merge-base --is-ancestor "$A" "$B" || { echo "停:跑刀的提交不是疊在換上去的上面"; exit 1; }
D=$(git -C "$R" -c core.quotepath=off diff --no-renames --raw --abbrev=40 "$A" "$B")
bad=$(printf '%s\n' "$D" | awk -F'\t' 'NF{split($1,m," ");o=substr(m[1],2);ok=($2~/^crates\/[^\/]+\/(tests|knives)\//||$2~/^apps\/web\/test\//||$2~/^scripts\/knives[^\/]*\.sh$/)&&(o==m[2]||(o=="000000"&&m[2]=="100644"))&&m[2]!="120000"&&m[2]!="160000"&&m[2]!="000000";if(!ok)print "  "$1"\t"$2}')
echo "換上去的那一版:$A(樹 $(git -C "$R" rev-parse "$A^{tree}"))"
echo "跑刀的那一版:$B(樹 $(git -C "$R" rev-parse "$B^{tree}"))"
echo "兩份差的檔(git diff --no-renames,共 $(printf '%s' "$D" | grep -c . || true) 個):"
git -C "$R" -c core.quotepath=off diff --no-renames --numstat "$A" "$B" | sed 's/^/  /'
[ -z "$bad" ] || { echo "停:下面這些不是單純改測試或刀檔,要人看過:"; echo "$bad"; exit 1; }
echo "全部在測試和刀檔的夾裡,產品程式、設定、編譯檔一個字都沒動。"
echo "整份差異的 sha256(git diff --binary --full-index):$(git -C "$R" diff --binary --full-index "$A" "$B" | sha256sum | cut -c1-64)"
