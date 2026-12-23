#!/bin/bash
# 換一個提交,重出整份刀單和兩支開跑程式。只列、只排,不跑刀、不編產品。在 Linux 雲端跑。
#   bash tools/new-round.sh 提交40碼 分支 版號(例 28) ez2-aib的倉 引擎的aib-xtask knife-watch
#   引擎:在 743dd662f2 上 cargo build --locked -p aib-xtask;knife-watch:在 tools/knife-watch 上 cargo build --locked
#   產品不從 GitHub 抓時,多給一個送檔夾(空的、本倉外面):產品打成檔放進去,開跑程式改吃送檔,分支寫有 68167a1f 的那條。
#   要在另外複製、推不出去的一份本倉裡跑(git remote set-url --push origin no-push);接著 local-carry.sh pack。做法看 design/RUN-local-in-1223-r1.md
#   引擎要多套一份補丁時(補丁不放公開倉),前面加 ENGP=補丁檔:開跑程式會對 sha256 和套完的樹,再驗一次引擎才用。補丁另外送到第 1 台的 ~/aib<版號>-engine.patch
# 寫出:lists/after-swap/{order,other,try,first,words,want}-<提交前8碼>、tools/aib<版號>-knives.sh、tools/aib<版號>-rest.sh。已經有就停,不蓋。
set -euo pipefail
C=$1; B=$2; V=$3; AIB=$(realpath "$4"); X=$(realpath "$5"); K=$(realpath "$6"); O2=${7:+$(realpath "$7")}; cd "$(dirname "$0")/.."
[[ $C =~ ^[0-9a-f]{40}$ && $V =~ ^[0-9]+$ && $V != 27 ]] || { echo "提交要 40 碼,版號要數字,而且不是 27"; exit 2; }
if [ -n "$O2" ]; then
  [ "$(git remote get-url --push origin)" = no-push ] || { echo "這一份本倉推得出去,送檔的刀單不放這裡"; exit 2; }
  [ -d "$O2" ] && [ -z "$(ls -A "$O2")" ] || { echo "送檔夾要先建好,而且是空的"; exit 2; }
fi
# 沒公開的提交,刀單會指出改了哪個檔:GitHub 拿不到的只能走送檔,拿得到的不用送檔
U=$(sed -n 's/^AIB=\([^;]*\);.*/\1/p' tools/aib27-knives.sh); p=$(mktemp -d); git init -q --bare "$p"
if git -C "$p" fetch -q --depth=1 --filter=blob:none "$U" "$C" 2>"$p/err"; then g=有; elif grep -qi 'not our ref' "$p/err"; then g=沒有; else cat "$p/err"; g=不知道; fi; rm -rf -- "${p:?}"
case "$g${O2:+送}" in 有|沒有送) ;; 有送) echo "GitHub 就拿得到這個提交,不用送檔"; exit 2;; 沒有) echo "GitHub 拿不到這個提交:刀單也不能推,改用送檔(design/RUN-local-in-1223-r1.md)"; exit 2;; *) echo "查不到 GitHub 有沒有這個提交"; exit 2;; esac
S=${C:0:8}; L=lists/after-swap; O=68167a1f; T=$(mktemp -d)
if [ -e tools/aib$V-knives.sh ] && [ "$(grep -l ' # 鎖2*$' tools/aib$V-knives.sh tools/aib$V-knives2.sh tools/aib$V-knives3.sh tools/aib$V-rest.sh | wc -l)" = 4 ]; then rm -f -- tools/aib$V-knives.sh tools/aib$V-knives2.sh tools/aib$V-knives3.sh tools/aib$V-rest.sh; echo "同一版號、還鎖著的四支換成新的"; fi
for f in $L/engine2-$S.json $L/want-$S.tsv $L/order-$S.tsv $L/other-$S.tsv $L/try-$S.tsv $L/first-$S.tsv $L/words-$S.txt tools/aib$V-knives.sh tools/aib$V-knives2.sh tools/aib$V-knives3.sh tools/aib$V-rest.sh; do [ ! -e "$f" ] || { echo "$f 已經有,不蓋"; exit 1; }; done
OK=0; EP=""; [ -z "${ENGP+x}" ] || { [ -f "$ENGP" ] || { echo "找不到引擎補丁:${ENGP}(要寫完整路徑)"; exit 1; }; EP=$(realpath "$ENGP"); }
trap 'git -C "$AIB" worktree remove --force "$T/w" 2>/dev/null || true; rm -rf -- "${T:?}"
  [ $OK = 1 ] || rm -f -- "$L/want-$S.tsv" "$L/order-$S.tsv" "$L/other-$S.tsv" "$L/try-$S.tsv" "$L/first-$S.tsv" "$L/words-$S.txt" "$L/engine2-$S.json" "tools/aib$V-knives.sh" "tools/aib$V-knives2.sh" "tools/aib$V-knives3.sh" "tools/aib$V-rest.sh"; [ $OK = 1 ] || [ -z "$O2" ] || rm -f -- "$O2/src-$S.bundle"' EXIT   # 中途失敗不留半套
git -C "$AIB" worktree add -q --detach "$T/w" "$C"
( cd "$T/w" && "$X" knife-spec > "$T/spec.json" 2> "$T/spec.err" && "$X" knife-fleet plan --commit "$C" --hosts mac1:macos --os macos --out "$T/plan.json" > "$T/plan.out" 2>&1 ) || { tail -5 "$T"/*.err "$T"/plan.out; exit 1; }
# 自己跑的刀檔不在 knife-spec 裡:多了一支要有人先看,不能靜靜漏掉
( cd "$T/w" && "$X" knife-spec --list > "$T/list" 2> "$T/list.err" )
# 清單是從刀檔文字讀的:少一個右大括號的刀檔照樣列得出來,直接跑卻一把都不會跑。先過 bash -n
( cd "$T/w" && git ls-files '*.sh' | while read -r f; do bash -n "$f" 2>/dev/null || echo "  $f"; done ) > "$T/bad"
[ ! -s "$T/bad" ] || { echo "停:這些 .sh 語法壞了,整支不會跑,要先修:"; cat "$T/bad"; exit 1; }
{ git -C "$T/w" ls-files '*.sh' '*.py' | grep -iE '(^|/)[^/]*kni(fe|ves)[^/]*$' | grep -vE '(^|/)(knife|knife-build|knife-zone|run-knives|knife-affected-(gate|shadow))\.(py|sh)$' | while read -r f; do grep -qF "$f" "$T/list" || echo "$f"; done
  cat "$T/list" "$T/list.err" | sed -n 's/^# not converted[^:]*: //p' | tr ', ' '\n\n' | sed '/^$/d'; } | sort -u > "$T/own"
NEW=$(comm -23 "$T/own" <(sort -u $L/own-scripts.txt)); [ -z "$NEW" ] || { echo "停:這些刀檔不在引擎的列表裡,也不在 $L/own-scripts.txt。先看要怎麼跑,寫進去再重來:"; echo "$NEW"; exit 1; }
"$K" other --plan "$T/plan.json" --spec "$T/spec.json" --old $L/other-$O.tsv --out $L/other-$S.tsv
git -C "$T/w" -c core.quotepath=off diff -U0 --no-renames --no-ext-diff 68167a1f2823292ea7acaaa8d7278bca0df49e15 "$C" > "$T/diff"
"$K" first --plan "$T/plan.json" --old-order $L/order-$O.tsv --diff "$T/diff" --tree "$T/w" --rules $L/first-rules.tsv --other $L/other-$S.tsv --n 50 --out $L/first-$S.tsv
# F-01 每類留名額,不讓送字把沙盒、接力擠光:登入先拿,沙盒 12、接力 8、送字 25,不夠再照原本先後補滿。只換先後
awk -F'\t' -v OFS='\t' 'NR==FNR{if($3!="其他"){n++;k[n]=$1;t[n]=$3;if($2=="F-01")N++};next}
  !d{d=1;q["登入"]=N;q["沙盒"]=12;q["接力"]=8;q["送字"]=25;split("登入 沙盒 接力 送字",o," ");for(j=1;j<=4;j++)for(i=1;i<=n;i++)if(t[i]==o[j]&&c<N&&u[o[j]]<q[o[j]]){f[k[i]]=1;c++;u[o[j]]++};for(i=1;i<=n;i++)if(c<N&&!(k[i] in f)){f[k[i]]=1;c++}}
  $3!="其他"{$2=($1 in f)?"F-01":"先"}{print}' $L/first-$S.tsv $L/first-$S.tsv > "$T/first"; [ "$(grep -c "	F-01	" "$T/first")" = "$(grep -c "	F-01	" $L/first-$S.tsv)" ]; { grep "	F-01	" "$T/first"; grep -v "	F-01	" "$T/first"; } > $L/first-$S.tsv
echo "F-01 換過名額:$(awk -F'\t' '$2=="F-01"{n[$3]++}END{for(x in n)printf "%s %d、",x,n[x]}' $L/first-$S.tsv)"
echo "沒分類(其他)最多的檔,要緊的補進 first-rules.tsv 再重出:"; awk -F'\t' '$3=="其他"{print $5}' $L/first-$S.tsv | sort | uniq -c | sort -rn | sed -n 1,12p
# 每把頁面刀的刀檔寫「該紅在哪一條」,跑完拿來和帳本比(knife-watch why)
"$K" why --plan "$T/plan.json" --tree "$T/w" --out $L/want-$S.tsv > "$T/want" || [ $? = 1 ]; grep '^頁面刀' "$T/want"
"$K" cut --plan "$T/plan.json" --old $L/order-$O.tsv --other $L/other-$S.tsv --first $L/first-$S.tsv --out $L/order-$S.tsv
cat $L/try-$O.tsv $L/try-extra.tsv | grep -Ff <(cut -f2 $L/order-$S.tsv) | sed -n 1,20p > $L/try-$S.tsv   # 字改了換編號的,用 try-extra 補
[ "$(wc -l < $L/try-$S.tsv)" = 20 ] || { echo "停:先試的只剩 $(wc -l < $L/try-$S.tsv) 把,要 20。照同一支測試找新編號,補進 $L/try-extra.tsv 再重來"; exit 1; }
cat > $L/words-$S.txt <<W
這一輪(preview.$V,$S)的例外、公告和擋不到的事:還沒有人寫。開跑以前要寫好。
W
for j in knives knives2 knives3 rest; do
  sed -e "s/68167a1f2823292ea7acaaa8d7278bca0df49e15/$C/g" -e "s#claude/relay-auto-continue-1222-final#$B#g" -e "s/$O/$S/g" \
    -e "s/aib27k/aib${V}k/g; s/aib27r/aib${V}r/g; s/aib27-knives/aib$V-knives/g; s/aib27-rest/aib$V-rest/g; s/--owner aib27/--owner aib$V/; s/preview\.27/preview.$V/g; s/27 換好/$V 換好/; s/aib27-\\((*suite\\|release\\|night\\)/aib[0-9]*-\\1/g; s/^# 維護者這次的例外.*/# 這一輪的例外和條件看 lists\/after-swap\/words-$S.txt/" \
    -e "s#--hook \"\$W/knives.sh\"#--words \"\$W/ts/lists/after-swap/words-$S.txt\" &#" tools/aib27-$j.sh > tools/aib$V-$j.sh
  # 出來的先鎖著:刀單沒審、words 沒寫就 start 會被擋。放行:sed -i '/ # 鎖$/d';第 2 台放寬要另外問過 Andy、把收據的字改成這一輪的,才刪它的「鎖2」
  sed -i "0,/^set -/s//case \"\${1:-}\" in start) echo '還不能開跑:刀單還沒審,或這是中間的底'; exit 1;; esac # 鎖\nset -/" tools/aib$V-$j.sh
  [ $j != knives2 ] || sed -i -e 's/ # 鎖$/ # 鎖2/' -e 's/Andy 12-23 15:46 接受/27 那一輪 Andy 接受過,這一輪還沒問/g' -e 's/Andy 12-23 15:46「接受,(那台)直接跑」的範圍只到這台/27 那一輪 Andy 接受過(只限這台),這一輪還沒問/' tools/aib$V-$j.sh
  bash -n tools/aib$V-$j.sh; [ "$(grep -c ' # 鎖2*$' tools/aib$V-$j.sh)" = 1 ]
done
if [ -n "$O2" ]; then   # 送檔:產品打成檔,兩支改吃送檔
  git -C "$AIB" update-ref "refs/in/$S" "$C"; git -C "$AIB" bundle create -q "$O2/src-$S.bundle" "refs/in/$S" ^68167a1f2823292ea7acaaa8d7278bca0df49e15; git -C "$AIB" update-ref -d "refs/in/$S"
  sed -e "s/__V__/$V/g; s/__SB__/$(sha256sum "$O2/src-$S.bundle" | cut -c1-64)/" tools/local-in.sh > "$T/in"
  for j in knives knives2 knives3 rest; do f=tools/aib$V-$j.sh
    awk -v p="$T/in" '/^fetch\(\) \{/{while((getline l < p)>0)print l; cut=1; a++} !cut{print} cut&&/^}/{cut=0} END{exit a!=1}' "$f" > "$T/$j"
    sed -i -e 's/^  \[ ! -e "\$W" \] || no "已經有/  intake "$C"\n&/' -e 's/^  pack) /  pack) packup;; wipe) shift; wipe "$@";;\n&/' \
      -e 's/^  mkdir "\$W" "\$W\/bin" || no /  mkdir -m 700 "$W" \&\& mkdir "$W\/bin" || no /' -e 's/&& mv "\$KIT.tmp" /\&\& chmod 600 "$KIT.tmp" &/' "$T/$j"
    [ "$(grep -cE '^  intake "\$C"$|^  pack\) packup;; wipe\) |^  mkdir -m 700 "\$W" ' "$T/$j")" = 3 ] || { echo "開跑程式的樣子變了,換不進去"; exit 1; }
    cat "$T/$j" > "$f"; bash -n "$f"; done
fi
if [ -n "$EP" ]; then   # 引擎補丁:第 1 台編引擎那一段換成「對過、套上、驗過才用」
  ES=$(sha256sum "$EP" | cut -c1-64); E=$(sed -n 's/^E=\([0-9a-f]*\);.*/\1/p' tools/aib27-knives.sh)
  git -C "$AIB" worktree add -q --detach "$T/e" "$E"; ET=$(cd "$T/e" && git apply --index "$EP" && git write-tree) || ET=; git -C "$AIB" worktree remove --force "$T/e"
  [[ $ET =~ ^[0-9a-f]{40}$ ]] || { echo "引擎補丁套不上"; exit 1; }
  # 兩把舊引擎一定判不了的,拿來驗
  python3 -I - "$T/spec.json" $L/engine2-$S.json <<'PY'
import json,sys
k=json.load(open(sys.argv[1]))['knives']
a=[x for x in k if '--test' in x['cmd'] and 'seat_brand_restart' in x['cmd']]; b=[x for x in k if x['cmd'][-1].endswith('agy_folder::tests::a_folder_with_something_in_it_is_not_run_in')]
assert a and b,'找不到拿來驗的兩把'
json.dump({'noop':True,'knives':[a[0],b[0]]},open(sys.argv[2],'w'),ensure_ascii=False,indent=1)
PY
  sed -e "s/__V__/$V/g; s/__ES__/$ES/; s/__ET__/$ET/; s/__S__/$S/g" tools/engine-patch-in.sh > "$T/ep"
  for j in knives knives2 knives3; do f=tools/aib$V-$j.sh
    awk -v p="$T/ep" '/^tools\(\) \{/{while((getline l < p)>0)print l} {print}' "$f" > "$T/$j.e"
    sed -i -e "s/^  say \"編引擎(743dd662f2)和監看程式\"\$/  say \"編引擎(743dd662f2 加補丁 ${ES:0:8})和監看程式\"/" \
      -e 's/^  fetch "$AIB" "$EB" "$E" "$W\/eng" || { say "引擎下載不對"; return 1; }$/&\n  engine_patch || return 1/' \
      -e 's/^  drop "$W\/target" "$W\/eng"$/  engine_check || return 1\n&/' "$T/$j.e"
    sed -i 's/^  pack) .*; set -- .*/&; [ ! -f engine-check.txt ] || set -- engine-check.txt "$@"/' "$T/$j.e"; [ "$(grep -cE '^engine_(patch|check)\(\) \{|set -- engine-check.txt "\$@"$' "$T/$j.e")" = 3 ] || { echo "開跑程式的樣子變了,驗引擎或 pack 那段換不進去"; exit 1; }
    [ "$(grep -cE "^  engine_(patch|check) \|\| return 1\$|加補丁 ${ES:0:8}" "$T/$j.e")" = 3 ] || { echo "開跑程式的樣子變了,補丁那段換不進去"; exit 1; }
    cat "$T/$j.e" > "$f"; bash -n "$f"; done
  echo "引擎:收據上寫的 743dd662f2 另外套了一份補丁,sha256 $ES,套完的樹 $ET。" >> $L/words-$S.txt
  echo "引擎補丁 sha256 $ES,套完的樹 $ET"
fi
[ -n "$EP" ] || echo "引擎:沒有補丁,用原本的 743dd662f2"
# 對照三把和自己跑的刀檔要還能用
for f in $L/controls/*.sh; do t=$(sed -n "s/^python3 -I scripts\/knife.py [^ ]* \$'\(.*\)' \$'.*' --expect-fail.*/\1/p" "$f"); p=$(sed -n 's/^python3 -I scripts\/knife.py \([^ ]*\) .*/\1/p' "$f")
  n=$(grep -cF -- "$t" "$T/w/$p" || true); echo "對照 $(basename "$f"):要改的字在 $n 行(要 1)"; done
for f in scripts/release/mainline-green-knives.sh scripts/knives-errorcode.sh scripts/check-win-job-knives.sh; do
  git -C "$AIB" diff --quiet 68167a1f2823292ea7acaaa8d7278bca0df49e15 "$C" -- "$f" && echo "$f 沒變" || echo "$f 變了:把數要重數(knife-watch 的 SCRIPTS)"; done
echo "好了。還沒做:寫 words-$S.txt、看上面「新的」分類、請一席審、$([ -n "$O2" ] && echo "只在這一份提交(不推)、local-carry.sh pack" || echo "推上 git")、換執行單的提交和 sha256"
OK=1
