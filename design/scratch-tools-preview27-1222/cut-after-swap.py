# 換版後全跑的切批(安全席 12-23 00:54 的條件)。一次性小程式,只切單子,不跑刀。
# 用法: python3 -I cut-after-swap.py <全部的 PLAN.json> <逐把清單.tsv(第4欄=原因)> <合起來.tsv(第8欄=怎麼跑,第3欄=先跑)> <F-01.ids> <輸出夾,不能已存在>
# F-01 照舊;R=開接力外掛前要過的;H=登入、送字、沙盒、新改;P=頁面,每批 50 把;G=其他。
# 同一條指令在一批裡最多約 8 分鐘(每把當 25 秒;r46 在測試 Mac 改壞後那一次的中位數是 14 秒),這樣連跑不會超過 10 分鐘;真的有沒有超過由 knife-watch 事後看帳本。
import json,sys,re,os,collections
K=json.load(open(sys.argv[1]))['knives']
why={l.split('\t')[0]:l.split('\t')[3] for l in open(sys.argv[2],encoding='utf8')}
U=[l.rstrip('\n').split('\t') for l in open(sys.argv[3],encoding='utf8')][1:]
E={r[0]:r for r in U if r[7]=='knife-fleet'}; F1=set(open(sys.argv[4]).read().split()); out=sys.argv[5]; os.mkdir(out)
base=lambda i:i.split('-')[0]
node=lambda i:K[i]['file'].startswith('apps/web/') and K[i]['expect_fail']=='the_page_is_checked_without_a_browser'
cmd=lambda i:'page' if node(i) else tuple(K[i]['cmd'])
S=lambda i:5.3 if K[i]['cmd'][0]=='node' or node(i) else 22.9        # 排批用:GitHub Linux 的平均
C=lambda i:5.3 if K[i]['cmd'][0]=='node' or node(i) else 25          # 同一條指令的上限用
HOT=('沙盒與權限','登入與接力','席位啟動與送字','新刀或改字')
SEC=re.compile(r'owner|net-allow|proxy|perm|sign|consent|lease')     # 安全席點名被當成純邏輯的那幾類,往前排
RELAY=('knives-relay-goes-on-1222.sh','knives-acct-disable-18992.sh')
def rank(i):
    r=E[i]
    if any(s in r[1] for s in RELAY): return 0
    if any(h in why.get(i,'') for h in HOT): return 1
    if SEC.search(r[1]) or 'aib-lease' in r[1]: return 2
    return 3 if r[2]=='先跑' else 4
fam=collections.defaultdict(list)
for i in E:
    if i not in F1: fam[base(i)].append(i)                           # kX 和 kX-2 一定同一批
assert not {base(i) for i in F1}&set(fam),'F-01 拆到同字的刀'
key={b:(min(map(rank,v)),E[v[0]][1].rsplit(':',1)[0],int(E[v[0]][1].rsplit(':',1)[1])) for b,v in fam.items()}
def cut(fs,pre,hours,digits=2,cap=480,maxn=None,tail=None):
    fs=sorted(fs,key=lambda b:key[b]); res=[]
    left=sum(S(i) for b in fs for i in fam[b])
    while fs:
        t=0; n=0; per=collections.Counter(); take=[]; rest=[]; lim=hours*3600
        if tail and left<tail*3600: lim/=2                           # 收尾的批減半
        big=collections.Counter()
        for b in fs: big[cmd(fam[b][0])]+=sum(map(C,fam[b]))
        for b in sorted(fs,key=lambda b:(-(big[cmd(fam[b][0])]//cap) if cmd(fam[b][0])!='page' else 0,key[b])):   # 刀最多的指令每批先放滿,不要全擠到最後
            v=fam[b]; s=sum(map(S,v)); c=sum(map(C,v)); m=cmd(v[0])
            if (t and t+s>lim) or (maxn and n+len(v)>maxn) or (m!='page' and per[m] and per[m]+c>cap): rest.append(b); continue
            take.append(b); t+=s; n+=len(v); per[m]+=c
        res.append([i for b in take for i in fam[b]]); left-=t; fs=sorted(rest,key=lambda b:key[b])
    return {f'{pre}-{k:0{digits}}':b for k,b in enumerate(res,1)}
pages=[b for b,v in fam.items() if node(v[0])]; o=[b for b in fam if not node(fam[b][0])]
B={'F-01':sorted(F1)}
B|=cut([b for b in o if key[b][0]==0],'R',3)
B|=cut([b for b in o if key[b][0]==1],'H',3)
B|=cut(pages,'P',9,3,maxn=50)
B|=cut([b for b in o if key[b][0]>1],'G',5,tail=36)
q=lambda s:"$'"+s.replace('\\','\\\\').replace("'","\\'").replace('\n','\\n').replace('\t','\\t').replace('\r','\\r')+"'"
W=lambda c:' '.join(w if re.fullmatch(r"[A-Za-z0-9_:./-]+",w) else q(w) for w in c)
for n,b in B.items():
    L=[];Z={}
    for i in b:
        k=K[i]
        if '}' in (k['old'],k['new']): Z.setdefault(W(k['cmd']),[]).append(k)      # 引擎讀不了單獨的 },包成函式
        else: L.append(' '.join(['python3 -I scripts/knife.py',q(k['file']),q(k['old']),q(k['new']),'--expect-fail',q(k['expect_fail']),'--',W(k['cmd'])]))
    for m,(c,ks) in enumerate(sorted(Z.items())):
        L.append('kz%d() { python3 -I scripts/knife.py "$1" "$2" "$3" --expect-fail "$4" -- %s; }'%(m,c))
        L+=[' '.join(['kz%d'%m]+[q(k[x]) for x in('file','old','new','expect_fail')]) for k in ks]
    open(f'{out}/{n}.sh','w',encoding='utf8').write('\n'.join(L)+'\n'); open(f'{out}/{n}.ids','w').write('\n'.join(sorted(b))+'\n')
A=[i for b in B.values() for i in b]; assert len(A)==len(set(A))==len(E) and set(A)==set(E),'有重複或少'
open(f'{out}/ALL.ids','w').write('\n'.join(sorted(A))+'\n')
T=lambda b,s:sum(5.3 if S(i)<10 else (46 if s and 'aibd' in K[i]['cmd'] else 22.9) for i in b)/3600
for p in 'FRHPG':
    x=[b for n,b in B.items() if n[0]==p]; print(p,'批',len(x),'把',sum(map(len,x)),f'短 {sum(T(b,0) for b in x):.1f} 長 {sum(T(b,1) for b in x):.1f} 台時')
print('同一條指令在一批裡最多',max((c,n,str(m)[:60]) for n,b in B.items() for m,c in collections.Counter(cmd(i) for i in b if not node(i)).items()))
def end(s):
    f=T(B['F-01'],s)+.4; h=[f+.5]*3; m={}                             # 對照和 F-01,加另一席看紅因(先當半小時)
    r=[(n,T(b,s)+1/6) for n,b in B.items() if n[0] in 'RH']; g=[(n,T(b,s)+1/6) for n,b in B.items() if n[0]=='G']
    pg=sum(T(b,s) for n,b in B.items() if n[0]=='P')/3+len(pages)/50/3*25/3600+.3
    other=[('不走引擎',(690+113)*(35 if s else 22.9)/3600+.7)]
    for n,t in r+[('P',pg)]+other+g:
        i=h.index(min(h)); h[i]+=t; m[n]=h[i]
    return {'R 完':round(m['R-01'],1),'H 完':round(max(v for n,v in m.items() if n[0]=='H'),1),'P 完':round(m['P'],1),'全完':round(max(h),1)}
print('短',end(0)); print('長',end(1))
