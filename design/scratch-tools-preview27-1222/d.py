import json,csv,collections,subprocess
F=json.load(open('/home/user/g/F.json'))
rows=list(csv.reader(open('/home/user/ez2-timesave-four/design/LIST-grade-trial-ee91b2e85-1222.tsv'),delimiter='\t'))[1:]
L=json.load(open('/home/user/ez2-timesave-four/lists/LIST-always-heavy-seataf-1219-r2.json'))
ch=set(subprocess.run(['git','diff','--name-only','cc0338295e','ee91b2e85'],capture_output=True,text=True).stdout.split())
w=L['when_touched']; tg=collections.defaultdict(list)
for f,v in w.items():
    if f in ch: tg[v].append(f)
for v,f in tg.items(): print(v,len(f),'of',sum(x==v for x in w.values()),[x.split('/')[-1] for x in f][:8])
def only(S): return [r for r in rows if r[2].startswith('先跑') and r[3] and set(r[3].split('、'))<=set(S)]
for S in (['測試讀的資料檔改過'],['永遠重同組'],['測試讀的資料檔改過','永遠重同組']):
    o=only(S); print(S,len(o),collections.Counter(F.get(r[0],'?') for r in o).most_common(12))
print([ (f,n) for f,n in collections.Counter(F.values()).items() if 'fork_watch' in f or 'perm_templates' in f or 'store_queue' in f or f.startswith('crates/aib-drive/src') and 'queue' in f])
rest=[r for r in rows if r[2].startswith('這次') and r[0] in F]
core=set(L['core'])
print('rest in when_touched files', sum(F[r[0]] in w for r in rest), 'by label',collections.Counter(w.get(F[r[0]],'off') for r in rest))
print('rest with label 整個套件', collections.Counter('/'.join(F[r[0]].split('/')[:2]) for r in rest if w.get(F[r[0]])=='整個套件'))
o=[r for r in rows if set(r[3].split('、'))<={'建置與資料表檔','測試檔算不出'} and r[3] and F.get(r[0],'').startswith(('xtask','crates/aib-knife','crates/aib-lease'))]
print('tool only',len(o))
print('knifeguard',[(r[3]) for r in rows if F.get(r[0],'').endswith('knifeguard.rs')][:3])
