import json,re,os,sys,collections,posixpath
R='/home/user/w33'; G='/home/user/g'
s=json.load(open(G+'/s33.json')); K=s['knives']; dc=s.get('cmd')
base={k['name']:(k.get('cmd') or None) for k in json.load(open(G+'/scc.json'))['knives']}
at={}
for l in open(G+'/l33.txt'):
    p=l.rstrip('\n').split('\t')
    if re.match(r'k[0-9a-f]{16}',p[0]): at[p[0]]=(p[1],p[2],p[3])
ch=set(); new=set()
for l in open(G+'/diff.txt'):
    p=l.rstrip('\n').split('\t'); ch.add(p[-1]); 
    if p[0]=='A': new.add(p[-1])
def rd(f):
    try: return open(R+'/'+f,encoding='utf8').read()
    except Exception: return ''
AH=json.load(open('/home/user/ez2-timesave-four/lists/LIST-always-heavy-seataf-1219-r2.json'))
core=set(AH['core']); wt=AH['when_touched']
known=core|set(wt)
bfiles=set(os.popen('git -C /home/user/ez2-aib ls-tree -r --name-only 2c8bba1002').read().split())
touched_groups={v for f,v in wt.items() if f in ch}
# package roots
pk={}
for l in os.popen("cd %s; grep -l '^name' */Cargo.toml crates/*/Cargo.toml"%R).read().split():
    m=re.search(r'^name\s*=\s*"([^"]+)"',rd(l),re.M); pk[m[1]]=os.path.dirname(l)
# aibd module graph
src=[f for f in os.popen('cd %s; git ls-files crates'%R).read().split() if f.endswith('.rs')]
txt={f:rd(f) for f in src}
inc=collections.defaultdict(set) # data file -> rs files
for f,t in txt.items():
    for m in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"',t): inc[posixpath.normpath(posixpath.join(os.path.dirname(f),m))].add(f)
ch_rs={f for f in ch if f.endswith('.rs')}
data_ch=set().union(*[inc[f] for f in ch if f in inc]) if ch else set()
A='crates/aibd/src/'
def modfile(root,parts):
    for n in range(len(parts),0,-1):
        b=root+'/src/'+'/'.join(parts[:n])
        for c in (b+'.rs',b+'/mod.rs'):
            if c in txt: 
                return c,parts[n:]
    return None,parts
mods={}
for f in txt:
    if f.startswith(A) and not f.startswith(A+'bin/'):
        m=f[len(A):-3]; m=re.sub(r'/mod$','',m); mods[m.replace('/','::')]=f
dep=collections.defaultdict(set)
for f in mods.values():
    t=txt[f]
    for m in re.findall(r'crate::((?:[a-z_0-9]+::)*[a-z_0-9]+)',t):
        p=m.split('::')
        for n in range(len(p),0,-1):
            q='::'.join(p[:n])
            if q in mods: dep[f].add(mods[q]); break
    if not f.endswith('/lib.rs'):
        for q in re.findall(r'\baibd::([a-z_0-9]+)',t):  # ctl.rs、main.rs 這些執行檔用 aibd:: 叫自己的模組
            if q in mods: dep[f].add(mods[q])
    for m in re.findall(r'crate::\{([^}]*)\}',t):
        for q in re.findall(r'\b([a-z_0-9]+)\b',m):
            if q in mods: dep[f].add(mods[q])
direct={f for f in mods.values() if f in ch or dep[f]&ch}
clos={f for f in mods.values() if f in ch}
while True:
    n={f for f in mods.values() if f not in clos and dep[f]&clos}
    if not n: break
    clos|=n
MAINP=set(l.strip() for l in open(G+'/main.txt'))
# test-file includes
def tfiles(f,seen=None):
    seen=seen or set()
    if f in seen or f not in txt: return seen
    seen.add(f); d=os.path.dirname(f)
    for m in re.finditer(r'(?:#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub(?:\([a-z]+\))? )?mod ([a-z_0-9]+);',txt[f]):
        c=[posixpath.normpath(d+'/'+m[1])] if m[1] else [d+'/'+m[2]+'.rs',d+'/'+m[2]+'/mod.rs',f[:-3]+'/'+m[2]+'.rs']
        for x in c:
            if x in txt: tfiles(x,seen)
    return seen
def testsrc(k):
    c=[w for x in (k.get('cmd') or dc) for w in x.split(' ')]
    if c[0]=='node': 
        t=[w for w in c if w.endswith('.cjs')]; return ('node',set(t)) if t else ('?',None)
    if c[0]!='cargo': return ('other',{w for w in c if '/' in w})
    p=None
    if '-p' in c: p=c[c.index('-p')+1]
    root=pk.get(p)
    if '--test' in c and root:
        n=c[c.index('--test')+1]
        for f in (root+'/tests/%s.rs'%n,root+'/tests/%s/main.rs'%n):
            if f in txt:
                fs=tfiles(f)
                if n.startswith('page_') or n=='page_static': fs=fs|{'apps/web/test/ws-static.test.cjs'} if 'ws-static' in txt[f] else fs
                return ('it:'+p,fs)
        return ('?',None)
    names=[w for w in c if '::' in w]+([k['expect_fail']] if '::' in k['expect_fail'] else [])
    for n in names:
        if root:
            f,rest=modfile(root,n.split('::')[:-1])
            if f:
                fs={f}
                if rest and rest[0]!='tests': pass
                b=f[:-3] if not f.endswith('/mod.rs') else os.path.dirname(f)
                for x in (b+'/tests.rs',b+'/tests/mod.rs'):
                    if x in txt: fs.add(x)
                return ('lib:'+p,fs)
    fn=(names or [k['expect_fail']])[0].split('::')[-1]
    if root:
        fs={f for f in txt if f.startswith(root+'/') and re.search(r'fn %s\b'%re.escape(fn),txt[f])}
        if len(fs)>=1:
            kind='it:' if any('/tests/' in f for f in fs) else 'lib:'
            return (kind+p,fs)
    return ('?',None)
LOGIN=re.compile(r'(login|account|acct|relay|pair|usage|passphrase|token|sealed_key|cred|consent|quota|host_limits|turn_usage|relogin|guard\.rs|provider)')
SEAT=re.compile(r'aibd/src/(seats|seat_[a-z_]+|sessions?|session_[a-z_]+|revive|trusted_seats|default_model|messages|threads|alarm|mail_nudge|talk_limit|talk)\.rs|crates/(aib-seatopen|aib-login-ticket|aib-dmq|aib-dmq-store)/')
SAND=re.compile(r'(_box|work_folder|\.sb$|allowlist|net_allow|egress|fs_plain|perm_|session_policy|spawn-allow|selfcheck|platform/)')
PAGEL=re.compile(r'apps/web/')
import functools
testsrc0=testsrc
_tc={}
def testsrc(k):
    q=(tuple(k.get("cmd") or dc),k["expect_fail"])
    if q not in _tc: _tc[q]=testsrc0(k)
    return _tc[q]
out=collections.Counter(); first=collections.Counter(); rows=[]
for k in K:
    f=posixpath.normpath(k['file']); r=[]
    if k['name'] not in base or base[k['name']]!=(k.get('cmd') or None): r.append('新刀或改字')
    if f in ch: r.append('產品檔改過')
    kind,fs=testsrc(k)
    if fs is None: r.append('測試檔算不出')
    elif fs&ch: r.append('測試檔改過')
    elif fs&data_ch: r.append('測試讀的資料檔改過')
    if f in core: r.append('永遠重')
    elif f in wt and wt[f] in touched_groups: r.append('永遠重同組')
    elif f not in bfiles: r.append('清單外新檔')
    if any(f==x or (x.endswith('/**') and f.startswith(x[:-2])) for x in AH['all_run_when_changed']) or f.endswith(('.sql','.sb','build.rs')): r.append('建置與資料表檔')
    j='|'.join(sorted(fs or []))
    if LOGIN.search(f) or LOGIN.search(j): r.append('登入與接力')
    if SEAT.search(f) or SEAT.search(j): r.append('席位啟動與送字')
    if SAND.search(f) or SAND.search(j): r.append('沙盒與權限')
    n6a=n6b=False
    if kind=='it:aibd' and not PAGEL.search(f): n6a=n6b=True
    if kind=='lib:aibd':
        n6a=bool((fs|{f})&direct); n6b=bool((fs|{f})&clos)
    if kind.startswith(('it:','lib:')) and kind.split(':')[1]=='aib-plugin': n6a=n6b=True
    if n6a: r.append('用到改過的模組')
    trig=set(); stat=any(x in r for x in('新刀或改字','測試檔算不出','永遠重','清單外新檔','建置與資料表檔','登入與接力','席位啟動與送字','沙盒與權限'))
    if f in ch: trig.add(f)
    if fs:
        trig|=fs&ch
        for t in fs&data_ch: trig|={d for d in ch if t in inc.get(d,())}
    if f in wt and wt[f] in touched_groups: trig|={g for g in ch if wt.get(g)==wt[f]}
    if n6a:
        if kind=='it:aibd': trig|={'(任何主程式檔)'}
        elif kind=='lib:aibd':
            for m in (fs|{f})&direct: trig|=({m} if m in ch else set())|(dep[m]&ch)
        else: trig|={'(aib-plugin)'}
    k['_t']=trig; k['_s']=stat
    rows.append((k,r,kind,n6b,fs))
for k,r,kind,n6b,fs in rows:
    for x in r: out[x]+=1
    if r: first[r[0]]+=1
cls=lambda k:'頁面' if k['file'].startswith('apps/web') else ('主程式' if any(k['file'].startswith(m+'/') for m in MAINP) else '其他')
print('total',len(K)); print('各代號(可重複)',dict(out)); 
b=['新刀或改字','產品檔改過','測試檔改過','測試檔算不出','測試讀的資料檔改過']
def cnt(p): return sum(1 for x in rows if p(x))
print('changed only', cnt(lambda x:any(i in b for i in x[1])))
c=collections.Counter((cls(x[0]),bool(x[1])) for x in rows); print(c)
print('first pile',cnt(lambda x:bool(x[1])),' with closure', cnt(lambda x:bool(x[1]) or x[3]))
print('modules',len(mods),'direct',len(direct),'closure',len(clos)); print('groups touched',touched_groups)
print('unresolved',collections.Counter((x[2],x[0]['file'].split('/')[1]) for x in rows if x[4] is None).most_common(10))
json.dump([{'id':x[0]['name'],'at':at[x[0]['name']][2],'file':x[0]['file'],'why':x[1],'first':bool(x[1]),'clos':x[3],'kind':x[2],'test':sorted(x[4] or [])} for x in rows],open(G+'/grade.json','w'),ensure_ascii=False)

only=collections.Counter(); 
for x in rows:
    k=x[0]
    if x[1] and not k['_s'] and len(k['_t'])==1: only[next(iter(k['_t']))]+=1
print('ONLY because of one file:'); [print(' ',n,f) for f,n in only.most_common(25)]
anyc=collections.Counter(t for x in rows if x[1] and not x[0]['_s'] for t in x[0]['_t']); print('non-static first',sum(1 for x in rows if x[1] and not x[0]['_s'])); [print('  any',n,f) for f,n in anyc.most_common(14)]
sub={'apps/web/test/ws-static.test.cjs'}
print('page rows whose trigger incl ws-static',sum(1 for x in rows if x[0]['file'].startswith('apps/web') and sub&x[0]['_t']))
g27=set(open(G+'/d27.txt').read().split()); only27=[x for x in rows if x[1] and not x[0]['_s'] and x[0]['_t'] and x[0]['_t']<=g27]
print('first only because of files 27 itself changed',len(only27),collections.Counter(','.join(sorted(x[0]['_t']))[:90] for x in only27).most_common(12))
