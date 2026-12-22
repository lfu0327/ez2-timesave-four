import json,collections,re
G='/home/user/g'
D='/home/user/ez2-timesave-four/design/'
gr={x['id']:x for x in json.load(open(G+'/grade.json'))}
plan=json.load(open(G+'/pfull.json'))['knives']
old={}
for l in open(D+'LIST-knives-preview27-trial-3373c76-1222-r2.tsv'):
    r=l.rstrip('\n').split('\t'); old[r[0]]=r
force=['k7e7cc4f2023dd109','kd7655bc2a21f47b5','k4a0b276a84b10566','k920adfdc91060e7a','k7f2b3b20a17f0724','kcc22b4f410f644b0']
for f in force:
    if f in gr: 
        if not gr[f]['first']: gr[f]['first']=True; gr[f]['why'].append('沒成績或上次沒咬到')
    else: print('gone',f)
for i,rest,f,t,rg,h in json.load(open(G+'/rtread.json')):
    if h and i in gr and not gr[i]['first']:
        gr[i]['first']=True; gr[i]['why'].append('會啟動整支主程式' if 'walk-once' in t else '執行時讀的檔改過')
macn=0
for i,r in old.items():
    if i in gr and r[3]=='只能Mac' and not gr[i]['first']:
        gr[i]['first']=True; gr[i]['why'].append('只能在Mac跑'); macn+=1
print('mac-only added',macn)
# 兩個開關: UNION=<檔> 每行第一欄是編號,第二席說先跑的,併進先跑; ALL=1 全部先跑(少一樣條件時用)
import os
U=[l.split('\t')[0].strip() for p in os.environ.get('UNION','').split(':') if p for l in open(p,encoding='utf8')]
U=[u for u in U if re.fullmatch(r'k[0-9a-f]{16}',u)]
if os.environ.get('UNION') and not U: raise SystemExit('UNION 檔裡沒有編號')
miss=[u for u in U if u not in gr]; print('UNION',len(set(U)),'這個提交沒有的',len(miss),miss[:5])
for u in U:
    if u in gr and not gr[u]['first']: gr[u]['first']=True; gr[u]['why'].append('第二席說先跑')
if os.environ.get('ALL')=='1':
    for x in gr.values():
        if not x['first']: x['first']=True; x['why'].append('全跑')
new=[i for i in gr if i not in old]; print('new ids',len(new),collections.Counter(gr[i]['at'].rsplit(':',1)[0] for i in new).most_common(20))
print('gone ids',len([i for i in old if i.startswith('k') and i not in gr]))
def route(i):
    x=gr[i]
    if i in plan:
        if any(' ' in w for w in plan[i]['cmd']): return 'aib-knife整份刀檔'
        if i in old and old[i][4] in('Linux機','人在場'): return old[i][4]
        return 'knife-fleet'
    if i in old: return old[i][4]
    return '沒查'
rt={i:route(i) for i in gr}
print('first total',sum(x['first'] for x in gr.values()),'of',len(gr))
print('routes first',collections.Counter(rt[i] for i in gr if gr[i]['first'])); print('routes rest',collections.Counter(rt[i] for i in gr if not gr[i]['first']))
sel=[i for i in gr if gr[i]['first'] and rt[i]=='knife-fleet']
page=lambda i: gr[i]['file'].startswith('apps/web')
print('fleet first',len(sel),'page',sum(map(page,sel)))
def q(s): return "$'"+s.replace('\\','\\\\').replace("'","\\'").replace('\n','\\n').replace('\t','\\t').replace('\r','\\r')+"'"
sel.sort(key=lambda i:(i.count('-'),i))
with open(G+'/subset.sh','w') as f:
    tail=[]
    for i in sel:
        k=plan[i]; c=' '.join(w if re.fullmatch(r"[A-Za-z0-9_:./-]+",w) else q(w) for w in k['cmd'])
        if '}' in (k['old'],k['new']): tail.append((c,k))
        else: f.write(' '.join(['python3 -I scripts/knife.py',q(k['file']),q(k['old']),q(k['new']),'--expect-fail',q(k['expect_fail']),'--',c])+'\n')
    for n,c in enumerate(sorted({c for c,_ in tail})):
        f.write('kz%d() { python3 -I scripts/knife.py "$1" "$2" "$3" --expect-fail "$4" -- %s; }\n'%(n,c))
        for d,k in tail:
            if d==c: f.write(' '.join(['kz%d'%n,q(k['file']),q(k['old']),q(k['new']),q(k['expect_fail'])])+'\n')
json.dump({i:rt[i] for i in gr},open(G+'/rt.json','w')); json.dump(sel,open(G+'/sel.json','w'))
# seconds table for plan: page 4, other 13.1
with open(G+'/secs.jsonl','w') as f:
    for i in plan: f.write(json.dumps({'knife':i,'status':'BIT','total_secs':4 if page(i) else 13.1})+'\n')
rows=[(i,x['at'],'先跑' if x['first'] else '這次不跑(成績沒查)','、'.join(x['why']),rt[i]) for i,x in gr.items()]
rows+=[(r[0],r[1],'先跑','引擎讀不到',r[4]) for r in (l.rstrip('\n').split('\t') for l in open(D+'LIST-knives-preview27-trial-3373c76-1222-r2.tsv')) if r[0]=='-']
open(G+'/grade27.tsv','w').write('編號\t刀檔:行\t分到哪堆\t為什麼\t怎麼跑\n'+''.join('\t'.join(r)+'\n' for r in sorted(rows,key=lambda r:(r[1].rsplit(':',1)[0],r[0]))))
c=collections.Counter(r[2] for r in rows); n=c['先跑']; p=sum(1 for i,x in gr.items() if x['first'] and page(i)); tot=len(rows); tp=sum(map(page,gr))
t=lambda n,p:(p*4+(n-p)*13.1)/3600
print(tot,c,'pages first',p,'est',round(t(n,p),1),round(t(n,p)/3,1),round(t(n,p)/4,1),'full',tp,round(t(tot,tp),1),round(t(tot,tp)/3,1),round(t(tot,tp)/4,1))
rest=[x for x in gr.values() if not x['first']]; g=collections.Counter(('頁面' if x['file'].startswith('apps') else x['file'].split('/')[1] if x['file'].startswith('crates') else '其他') for x in rest); print(g.most_common(12))
