import json,csv,collections,subprocess,re
s=json.load(open('/home/user/g/s33.json')); K={k['name']:k for k in s['knives']}
rows=list(csv.reader(open('/home/user/ez2-timesave-four/design/LIST-grade-trial-ee91b2e85-1222.tsv'),delimiter='\t'))[1:]
fs=[f for f in subprocess.run(['git','ls-files','*.rs'],capture_output=True,text=True).stdout.split()]
T={f:open(f,encoding='utf8').read() for f in fs}
fn=collections.defaultdict(set)
for f,t in T.items():
    for m in re.findall(r'\bfn ([a-z0-9_]+)',t): fn[m].add(f)
c=collections.Counter()
for r in rows:
    if not r[2].startswith('這次') or r[0] not in K: continue
    k=K[r[0]]; n=k['expect_fail'].split('::')[-1].split(' ')[0]; cmd=k.get('cmd') or s['cmd']; p=cmd[cmd.index('-p')+1] if '-p' in cmd else ''
    for f in [f for f in fn.get(n,()) if '/'+p+'/' in '/'+f]:
        m=re.search(r'fn %s\b.*?\n    ?}\n'%re.escape(n),T[f],re.S)
        if m and re.search(r'CARGO_MANIFEST_DIR|repo_root|workspace_root|\bread_src|sources?\(\)',m[0]): c[(f,n)]+=1
print(sum(c.values())); [print(x,a) for a,x in c.most_common(30)]
