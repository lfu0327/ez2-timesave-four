#!/usr/bin/env bash
# 從頭重算一次分堆。用法: bash all.sh <要判的提交> <現在裝的提交> <27 的起點>
# 只列、只排,不跑刀。輸出在 $G。需要 ez2-aib 的完整倉在 $AIB,本倉在 $TS。
set -euo pipefail
HEAD_C=${1:?要判的提交}; BASE_C=${2:?現在裝的提交}; FROM_C=${3:?27 的起點}
AIB=${AIB:-/home/user/ez2-aib}; TS=${TS:-/home/user/ez2-timesave-four}
G=/home/user/g; W=/home/user/w33; B=/home/user/wcc; E=/home/user/eng; T=/home/user/tgt
H=$(cd "$(dirname "$0")" && pwd)
mkdir "$G"   # 有舊的就停,不混用
cd "$AIB"
git worktree add -q --detach "$W" "$HEAD_C"; git worktree add -q --detach "$B" "$BASE_C"
git worktree add -q --detach "$E" 743dd662f2
(cd "$E" && cargo build -q --locked -p aib-xtask --target-dir "$T"); X=$T/debug/aib-xtask
(cd "$W" && "$X" knife-spec > "$G/s33.json" && "$X" knife-spec --list > "$G/l33.txt")
(cd "$B" && "$X" knife-spec > "$G/scc.json")
git diff --name-status "$BASE_C" "$HEAD_C" > "$G/diff.txt"
git diff --name-only "$FROM_C" "$HEAD_C" > "$G/d27.txt"
(cd "$W" && "$X" knife-fleet plan --commit "$HEAD_C" --hosts mac1:macos --os macos --out "$G/pfull.json")
python3 -I - "$W" > "$G/main.txt" <<'P'
import sys,re,os
W=sys.argv[1]; seen=set(); st=['crates/aibd']
while st:
    c=st.pop()
    if c in seen or not os.path.isfile(f'{W}/{c}/Cargo.toml'): continue
    seen.add(c); dep=False
    root=open(f'{W}/Cargo.toml',encoding='utf8').read()
    for l in open(f'{W}/{c}/Cargo.toml',encoding='utf8'):
        if l.startswith('['): dep='dependencies' in l and 'dev-dependencies' not in l
        elif dep:
            m=re.match(r'\s*([\w-]+)\s*(=|\.)',l)
            if m and os.path.isdir(f'{W}/crates/{m[1]}'): st.append('crates/'+m[1])
print('\n'.join(sorted(seen)))
P
python3 -I "$H/grade.py" | tee "$G/grade.log"
python3 -I "$H/rt3.py" | tee "$G/rt3.log"          # 先看「表上沒有的」,逐個人工看過再補表、重跑這行起
python3 -I "$H/out.py"                             # $G/readers.tsv
python3 -I "$H/route.py" | tee "$G/route.log"      # $G/grade27.tsv、$G/subset.sh、$G/secs.jsonl
echo "清理: git -C $AIB worktree remove --force $W(再對 $B、$E 各一次);rm -r $T;$G 看完再刪"
