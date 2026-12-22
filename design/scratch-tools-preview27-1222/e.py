import json,csv,collections,subprocess,re,os
s=json.load(open('/home/user/g/s33.json')); K={k['name']:k for k in s['knives']}
rows=list(csv.reader(open('/home/user/ez2-timesave-four/design/LIST-grade-trial-ee91b2e85-1222.tsv'),delimiter='\t'))[1:]
g=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout.split()
ch=set(g('diff','--name-only','cc0338295e','ee91b2e85'))
fs=[f for f in g('ls-files') if f.endswith(('.rs','.cjs','.mjs','.js')) and 'dist' not in f]
T={f:open(f,encoding='utf8',errors='replace').read() for f in fs}
fn=collections.defaultdict(set)
for f,t in T.items():
    if f.endswith('.rs'):
        for m in re.findall(r'\bfn ([a-z0-9_]+)',t): fn[m].add(f)
pat={}
for f,t in T.items():
    lit=set(re.findall(r'"([^"\n]{3,200})"',t))
    hit=set()
    for c in ch:
        b=c.split('/')[-1]
        if c.startswith('docs/evidence'): continue
        for l in lit:
            if l==b or l.endswith('/'+b) or c.endswith('/'+l.lstrip('./')) and '.' in l: 
                if l not in('lib.rs','mod.rs','main.rs','Cargo.toml','Cargo.lock'): hit.add((c,l)); break
    pat[f]=hit
c=collections.Counter(); ex=collections.Counter(); n=0; un=0
for r in rows:
    if not r[2].startswith('這次') or r[0] not in K: continue
    k=K[r[0]]; name=k['expect_fail'].split('::')[-1].split(' ')[0]
    root='/'.join(k['file'].split('/')[:2])
    cmd=k.get('cmd') or s.get('cmd'); p=cmd[cmd.index('-p')+1] if '-p' in cmd else None
    cand=fn.get(name,set())
    if p: cand={f for f in cand if ('/'+p+'/') in '/'+f} or cand
    if not cand: un+=1
    h=set().union(*[pat[f] for f in cand]) if cand else set()
    if h:
        n+=1
        for f in cand:
            if pat[f]: c[f]+=1; ex[f]=sorted(x[0] for x in pat[f])[:4]
print('rest whose test file names a changed file',n,'test not found',un)
for f,x in c.most_common(25): print(x,f,ex[f])
