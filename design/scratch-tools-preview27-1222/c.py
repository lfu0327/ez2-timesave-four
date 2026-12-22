import json,csv,collections,re
s=json.load(open('/home/user/g/s33.json')); F={k['name']:k['file'] for k in s['knives']}
rows=list(csv.reader(open('/home/user/ez2-timesave-four/design/LIST-grade-trial-ee91b2e85-1222.tsv'),delimiter='\t'))[1:]
print(len(F),len(rows),sum(r[0] in F for r in rows))
rest=collections.Counter(F[r[0]] for r in rows if r[2].startswith('這次') and r[0] in F)
first=collections.Counter(F[r[0]] for r in rows if r[2].startswith('先跑') and r[0] in F)
pk=lambda f:'/'.join(f.split('/')[:2])
for p in ['crates/aib-seathook','crates/aib-login-ticket','crates/aib-consent','crates/aib-approve','crates/aib-sys','crates/aib-seatopen','crates/aib-dmq','crates/aib-dmq-store','xtask','crates/aib-knife','crates/aib-lease']:
    g=lambda c:sum(n for f,n in c.items() if f.startswith(p+'/'))
    print(p,'first',g(first),'rest',g(rest),[ (f.split('/')[-1],n) for f,n in rest.items() if f.startswith(p+'/')][:8])
for m in ['seats','sessions','workspace','work_folder','guard','fork_watch','consent_agent']:
    f='crates/aibd/src/%s.rs'%m; print(f,first[f],rest[f])
T={'建置與資料表檔','測試檔算不出'}
o=[r for r in rows if r[2].startswith('先跑') and r[3] and set(r[3].split('、'))<=T]
c=collections.Counter(pk(F.get(r[0],'?')) if not F.get(r[0],'?').startswith('xtask') else 'xtask' for r in o); print('only build/unresolved',len(o),c)
S={'登入與接力','席位啟動與送字','沙盒與權限'}
o=[r for r in rows if r[2].startswith('先跑') and r[3] and set(r[3].split('、'))<=S]
c=collections.Counter(pk(F.get(r[0],'?')) for r in o); print('only names',len(o),c)
json.dump(F,open('/home/user/g/F.json','w'))
core=json.load(open('/home/user/ez2-timesave-four/lists/LIST-always-heavy-seataf-1219-r2.json'))
cp={pk(f) for f,v in core['core'].items() if v=='整個套件'}; print('整個套件 packages',cp, 'rest in them',sum(n for f,n in rest.items() if pk(f) in cp), collections.Counter({f:n for f,n in rest.items() if pk(f) in cp}).most_common(20))
wp={pk(f) for f,v in core['when_touched'].items() if '套件' in v}; print(wp, sum(n for f,n in rest.items() if pk(f) in wp)); print(collections.Counter(core['when_touched'].values()).most_common(40))
