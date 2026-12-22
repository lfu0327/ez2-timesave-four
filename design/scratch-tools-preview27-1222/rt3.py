# 執行時讀專案檔的測試:標記 → 範圍表 → 往上找用到它的測試。表上沒有的標記 = 範圍不明 = 先跑。
import json,csv,collections,re,subprocess,posixpath,sys,os
os.chdir("/home/user/w33")
s=json.load(open('/home/user/g/s33.json')); K={k['name']:k for k in s['knives']}
REST={x['id'] for x in json.load(open('/home/user/g/grade.json')) if not x['first']}
g=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout.split()
fs=g('ls-files'); FS=set(fs); ch={l.rstrip('\n').split('\t')[-1] for l in open('/home/user/g/diff.txt')}
T={f:open(f,encoding='utf8').read() for f in fs if f.endswith('.rs')}
M=re.compile(r'CARGO_MANIFEST_DIR|current_dir\(\)|env::var(?:_os)?\("CARGO"|show-toplevel|"ls-files"|include_(?:str|bytes)!\(\s*concat|static_files::(?:BUILD|ASSETS)'
  # cargo 跑測試時人在套件夾裡,所以直接寫相對路徑也讀得到專案檔
  r'|(?:read_to_string|read_dir|fs::read|File::open|Path::new|PathBuf::from|canonicalize)\(\s*&?"(?:\.\.?/|src/|tests/|fixtures/|knives/|crates/|apps/|docs/|scripts/|aib/|xtask/|Cargo\.)')
NONE=None
A='crates/aibd/src/'; H='crates/aib-cloud-host/src/'; F='tests/fixtures/'
ck=['aib/src/cockpit/']
TAB={ # (檔, 函式) : 範圍(開頭相符), NONE = 看過,不讀專案檔
 (H+'dns_check.rs','curl_is_started_only_through_curl_cmd'):[H],
 (H+'sitelive.rs','every_call_from_inside_the_entry_names_the_loopback_literally'):[H],
 (H+'site_operation_dispatch.rs','dirs'):NONE,(H+'site_operation_worker.rs','dirs'):NONE,(H+'site_push_run.rs','dirs'):NONE,
 ('crates/aib-cloud/tests/boundary.rs','root'):['Cargo.toml','Cargo.lock','crates/'],
 ('crates/aib-cloud/tests/isolation_host_a.rs','fixture'):['crates/aib-cloud/'+F],
 ('crates/aib-dmq-store/tests/cli.rs','*'):ck,('crates/aib-dmq-store/tests/seat_dir.rs','*'):ck,
 ('crates/aib-dmq/tests/spec_fixture.rs','*'):['aib/tests/fixtures/dm-spec/'],('crates/aib-dmq/tests/view.rs','*'):['crates/aib-dmq/'+F],
 ('crates/aib-drive/src/main.rs','tidy_clone'):NONE,
 ('crates/aib-drive/tests/observe_bin.rs','*'):['crates/aib-drive/'+F],('crates/aib-drive/tests/snapshot.rs','*'):['crates/aib-drive/'+F],
 ('crates/aib-plan/tests/cockpit_plan.rs','*'):ck,('crates/aib-plan/tests/seatview_glue.rs','*'):ck,
 ('crates/aib-seatops/tests/close.rs','*'):ck,('crates/aib-title/tests/title.rs','*'):ck,
 ('crates/aib-public-leak/src/tree_words.rs','the_public_tree_holds_no_blocked_word'):[''],
 ('crates/aib-seatopen/src/tests.rs','repo'):['aib/src/cockpit/'],
 ('crates/aib-slice/tests/sweep.rs','*'):['crates/aib-slice/'+F],
 ('crates/aib-slice/src/gc.rs','*'):NONE,('crates/aib-slice/src/scan.rs','sweep'):NONE,
 ('crates/aib-public-leak/src/main.rs','hook_text'):NONE,
 ('crates/aib-store/tests/format.rs','FIXTURE'):['crates/aib-store/'+F],
 ('crates/aib-sys/src/test_only_calls.rs','*'):['crates/'],
 ('crates/aib-sys/src/winrun.rs','*'):['crates/','xtask/'],
 ('crates/aib-lease/src/lib.rs','acquire'):NONE,('crates/aib-persona/src/main.rs','evidence_add'):NONE,
 (A+'ctl.rs','execute_in'):NONE,(A+'ctl.rs','a_persona_seat_open_sends_the_uid_with_a_fresh_key'):NONE,
 (A+'sessions.rs','*'):NONE,(A+'seat_worktree.rs','*'):NONE,(A+'dev_flow_carry.rs','*'):NONE,(A+'dev_flow_rollback.rs','*'):NONE,
 (A+'consent_ticket.rs','*'):['crates/aib-login-ticket/fixtures/'],
 (A+'timers.rs','timers_doc_matches_the_registry'):['docs/perf/timers.md'],
 (A+'persona_write.rs','py'):['aib/src/memory/'],
 (A+'repo_push.rs','real_scan'):['crates/aib-public-leak/','Cargo.'],
 (A+'dev_flow_api/tests/called.rs','*'):['crates/'],
 (A+'winstart.rs','embedded'):NONE,
 (A+'site_login.rs','one_click_is_said_and_heard_as_the_host_says_and_hears_it'):['crates/aib-cloud-host/fixtures/'],
}
for f in 'disk_clean guide install model_seen owner_ok perm_raise_do preview_swap provider_fetch/maker screen_capture sent_trail site_revoke trusted_seats update_stage'.split(): TAB[(A+f+'.rs','*')]=[A]
TAB[(A+'site_login.rs','only_one_place_in_aibd_writes_the_login_plan')]=[A]
for f in 'limit_card_page page_controls page_csp page_lamp page_load_registry page_saved_blocks page_static page_tree testbed_engine_lines'.split(): TAB[('crates/aibd/tests/'+f+'.rs','*')]=['apps/web/']
TAB[('crates/aibd/tests/no_window_spawn.rs','*')]=['crates/aibd/src/','crates/aib-sys/src/','crates/aib-seatopen/src/','crates/aib-start/src/']
TAB[(A+'site_login.rs','host')]=['crates/aib-cloud-host/fixtures/']
TAB[('crates/aib-lease/tests/python_compat.rs','*')]=['aib/tools/governance/']
TAB[('crates/aib-wincheck/src/main.rs','run')]=None
TAB[('crates/aib-seathook/src/main.rs','pre_push')]=None
DIST=['apps/web/dist/','Cargo.toml']  # build.rs 把整個 dist 編進去
DEF=re.compile(r'^([ \t]*)(?:pub(?:\([a-z: ]+\))? )?(?:async |const |unsafe |extern "C" )*(fn|const|static|macro_rules!) (\w+)',re.M)
def items(t):
    d=[(m.start(),m[3],m[2]) for m in DEF.finditer(t)]
    return [(n,k,t[a:(d[i+1][0] if i+1<len(d) else len(t))]) for i,(a,n,k) in enumerate(d)]
POS=lambda t:[m.start() for m in DEF.finditer(t)]
I={f:items(t) for f,t in T.items() if not f.startswith('xtask')}
pkg=lambda f:'/'.join(f.split('/')[:2])
reach=collections.defaultdict(dict) # f -> item -> set(ranges) ; '?' = 不明
unk=[]; seen=collections.Counter()
for f,its in I.items():
    if f.endswith('build.rs') and '/src/' not in f and '/tests/' not in f: continue
    for n,k,b in its:
        code='\n'.join(l for l in b.split('\n') if not l.lstrip().startswith('//'))
        if not M.search(code): continue
        key=(f,n) if (f,n) in TAB else (f,'*') if (f,'*') in TAB else None
        if key: r=TAB[key]; seen[key]+=1
        elif re.search(r'static_files::(BUILD|ASSETS)',code) and not re.search('CARGO_|current_dir|ls-files|toplevel',code): r=DIST
        else: r=['?']; unk.append((f,n))
        if r is None: continue
        reach[f].setdefault(n,set()).update(r)
if A+'static_files.rs' in I:
    for n,k,b in I[A+'static_files.rs']:
        if re.search(r'\b(BUILD|ASSETS)\b',b): reach[A+'static_files.rs'].setdefault(n,set()).update(DIST)
print('表上沒有的:',len(unk)); [print('  ?',*u) for u in unk]
print('表上沒用到的:',[k for k in TAB if k not in seen])
# 往上傳:同檔用名字;同套件只在名字唯一時跨檔
owner=collections.defaultdict(set)
for f,its in I.items():
    for n,k,b in its: owner[(pkg(f),n)].add(f)
GEN={'new','run','main','get','read','open','path','root','repo','dir','dirs','git','py','web','files','walk','count','card','rows','script','fixture','test','sources'}
W={f:[(n,set(re.findall(r'\b(\w+)\s*(?:\(|!)|\b([A-Z][A-Z_0-9]+)\b',b)) ,b) for n,k,b in its] for f,its in I.items()}
TMOD=set()
for f,t in T.items():
    for m in re.findall(r'#\[cfg\([^\n]*\btest\b[^\n]*\]\n(?:#\[[^\n]*\]\n|//[^\n]*\n)*(?:pub(?:\([a-z]+\))? )?mod (\w+);',t):
        d=posixpath.dirname(f)
        TMOD|={x for x in (d+'/'+m+'.rs',f[:-3]+'/'+m+'.rs',d+'/'+m+'/mod.rs',f[:-3]+'/'+m+'/mod.rs') if x in T}
TS={f:(0 if f in TMOD else 0 if '/tests/' in f or f.endswith('tests.rs') else (T[f].find('#[cfg(test)]') if '#[cfg(test)]' in T[f] else (0 if '#[test]' in T[f] or f in TMOD else len(T[f])))) for f in I}
W={f:[(n,{x or y for x,y in ws}) for (n,ws,b),a in zip(v,POS(T[f])) if a>=TS[f]] for f,v in W.items()}
TESTIT={(f,n) for f,v in W.items() for n,_ in v}
while True:
    chg=False
    for f,v in W.items():
        for n,ws in v:
            add=set()
            for w in ws:
                if w==n: continue
                if w in reach.get(f,{}): add|=reach[f][w]
                elif w not in GEN:
                    o=owner.get((pkg(f),w),())
                    if len(o)==1:
                        x=next(iter(o))
                        if x!=f and (x,w) in TESTIT and w in reach.get(x,{}) and ('/tests/' in x)==('/tests/' in f): add|=reach[x][w]
                elif '/tests/' in f:
                    for x in owner.get((pkg(f),w),()):
                        if '/tests/common/' in x and w in reach.get(x,{}): add|=reach[x][w]
            cur=reach[f].get(n,set())
            if add-cur: reach[f][n]=cur|add; chg=True
    if not chg: break
# node:遞迴 require 和讀檔
N={}
def node(f,st=()):
    if f in N: return N[f]
    if f in st: return set()
    t=open(f,encoding='utf8').read(); d=posixpath.dirname(f); out={f}
    for m in re.findall(r'''['"`]((?:\.{1,2}/|[a-z0-9_-]+/)[\w./-]+)['"`]''',t):
        for q in (posixpath.normpath(d+'/'+m),posixpath.normpath(d+'/'+m+'.js'),posixpath.normpath(d+'/'+m+'.cjs')):
            if q in FS:
                out.add(q)
                if q.endswith(('.cjs','.js')) and 'require' in t: out|=node(q,st+(f,))
            elif any(x.startswith(q+'/') for x in fs): out.add(q+'/')
    N[f]=out; return out
def hit(r): return sorted(x for x in ch if any(x.startswith(p) if (p=='' or p.endswith(('/','.'))) else x==p for p in r))
res=[]; nof=collections.Counter()
for n in K:
    k=K[n]; cmd=k['cmd']; r=set(); why=''
    if cmd[0]=='cargo':
        p=cmd[cmd.index('-p')+1] if '-p' in cmd else None
        t=k['expect_fail'].split(' ')[0]; fnm=t.split('::')[-1]
        c=[f for f in owner_f.get(fnm,())] if False else [f for (pp,nn),fsx in ((x,owner[x]) for x in [(q,fnm) for q in {'crates/'+(p or '')}|({'aib'} if p is None else set())] if x in owner) for f in fsx]
        if '--test' in cmd:
            tn=cmd[cmd.index('--test')+1]; c=[f for f in c if f.split('/tests/')[-1].split('/')[0].replace('.rs','') in(tn,'common','support')] or c
        elif '--lib' in cmd or '--bin' in cmd: c=[f for f in c if '/src/' in f] or c
        if not c: nof['cargo 測試找不到']+=1; r={'?'}
        for f in c: r|=reach.get(f,{}).get(fnm,set())
    elif cmd[0]=='node':
        for x in cmd:
            if x in FS: r|=node(x)
    elif cmd[0]=='bash' and 'devflow-walk-once' in ' '.join(cmd): r={'crates/aibd/','crates/aib-accept/'}
    else: r={'?'}
    if not r: continue
    h=['範圍不明'] if '?' in r else hit(r)
    res.append((n,n in REST,k['file'],t if cmd[0]=='cargo' else ' '.join(cmd[:4]),sorted(r),h))
json.dump(res,open('/home/user/g/rtread.json','w'),ensure_ascii=False)
print('全部:會讀專案檔的刀',len(res),' 範圍內有改',sum(bool(x[5]) for x in res))
R=[x for x in res if x[1]]; print('不跑那堆:會讀',len(R),' 要改成先跑',sum(bool(x[5]) for x in R),' 其中範圍不明',sum(x[5]==['範圍不明'] for x in R)); print(nof)
for (a,b,c),q in collections.Counter((x[3][:90],str(x[4])[:60],str(x[5][:2])[:90]+f' 共{len(x[5])}') for x in R if x[5]).most_common(80): print(q,a,b,c)
print('--不用改的'); 
for (a,b),q in collections.Counter((x[2],str(x[4])[:70]) for x in R if not x[5]).most_common(30): print(q,a,b)
