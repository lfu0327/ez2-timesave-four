# 把一份引擎計畫切成一批一批(只切單子,不跑刀)。一次性小程式,用完不留。
# 用法: python3 -I batches.py <PLAN.json> <grade27.tsv> <輸出夾,不能已存在> [每批小時,預設 3;最後面的批自動減半,收尾才不會等很久]
# 環境變數 GROUPS=<檔>:每行「編號<TAB>第幾組」,照它排先後,不用下面內建的規則;同一組裡先後照刀檔;給了就不讀舊名單、不讀分堆表也可以
#          PAGE_S、KNIFE_S:頁面刀、其他刀一把幾秒(預設 5.3、22.9)
# 環境變數 FRONT=<檔>:每行一個編號,全部放第一批先試;PRE=<字首,預設 batch>
# 之後每批用引擎自己排: aib-xtask knife-fleet plan --commit C --hosts Mac-1:macos --os macos --subset batch-01.sh --out batch-01.plan.json
import json,sys,re,os,collections
plan=json.load(open(sys.argv[1]))['knives']; why={l.split('\t')[0]:l.split('\t')[3] for l in open(sys.argv[2],encoding='utf8')}
out=sys.argv[3]; os.mkdir(out); target=float(sys.argv[4] if len(sys.argv)>4 else 3)*3600
GR={a:int(b) for a,b in (l.rstrip('\n').split('\t') for l in open(os.environ['GROUPS']))} if os.environ.get('GROUPS') else {}
old=set() if GR else {l.split('\t')[0] for l in open('/home/user/ez2-timesave-four/design/LIST-knives-preview27-trial-3373c76-1222-r2.tsv',encoding='utf8')}
page=lambda i: plan[i]['file'].startswith('apps/web')
PS=float(os.environ.get('PAGE_S',5.3)); KS=float(os.environ.get('KNIFE_S',22.9))
secs=lambda i: PS if page(i) else KS          # GitHub Linux 量到的平均,不是測試機
front=set(open(os.environ['FRONT']).read().split()) if os.environ.get('FRONT') else set(); PRE=os.environ.get('PRE','batch')
def group(i):                                    # RUNPLAN 第 4 節的先後
    if i in front: return -1
    if GR: return GR[i]
    if page(i): return 0
    if i not in old: return 1
    return 2 if re.search('登入與接力|席位啟動與送字',why.get(i,'')) else 3
by=collections.defaultdict(list)
for i in sorted(plan,key=lambda i:(i.count('-'),i)):  # 字一樣的刀編號是 kX、kX-2,一定要同一批,不然引擎會把 -2 改名
    b=i.split('-')[0]; by[(group(b),plan[b]['script'])].append(i)
batches=[[]]; t=0; left=sum(map(secs,plan))
for key in sorted(by):
    if batches[-1] and group(batches[-1][0])==-1 and key[0]!=-1: batches.append([]); t=0   # 先試那批自己一批
    one=collections.defaultdict(list)                                     # 小刀檔不拆開,大的才拆
    for i in by[key]: one[i.split('-')[0] if sum(map(secs,by[key]))>target/2 else ''].append(i)
    for ks in one.values():
        s=sum(map(secs,ks))
        if t and t+s>(target if left>6*target else target/2): batches.append([]); t=0
        batches[-1]+=ks; t+=s; left-=s
def q(s): return "$'"+s.replace('\\','\\\\').replace("'","\\'").replace('\n','\\n').replace('\t','\\t').replace('\r','\\r')+"'"
for n,b in enumerate(batches,1):
    lines=[]; tail={}
    for i in b:
        k=plan[i]; c=' '.join(w if re.fullmatch(r"[A-Za-z0-9_:./-]+",w) else q(w) for w in k['cmd'])
        if '}' in (k['old'],k['new']): tail.setdefault(c,[]).append(k)     # 引擎讀不了單獨的 },包成函式
        else: lines.append(' '.join(['python3 -I scripts/knife.py',q(k['file']),q(k['old']),q(k['new']),'--expect-fail',q(k['expect_fail']),'--',c]))
    for m,(c,ks) in enumerate(sorted(tail.items())):
        lines.append('kz%d() { python3 -I scripts/knife.py "$1" "$2" "$3" --expect-fail "$4" -- %s; }'%(m,c))
        lines+=[' '.join(['kz%d'%m]+[q(k[x]) for x in('file','old','new','expect_fail')]) for k in ks]
    open(f'{out}/{PRE}-{n:02}.sh','w',encoding='utf8').write('\n'.join(lines)+'\n')
    open(f'{out}/{PRE}-{n:02}.ids','w').write('\n'.join(sorted(b))+'\n')
    print(f'{PRE}-{n:02} 把數={len(b)} 估={sum(map(secs,b))/3600:.1f}h 類={dict(sorted(collections.Counter(map(group,b)).items()))}')
allb=[i for b in batches for i in b]
assert len(allb)==len(set(allb))==len(plan) and set(allb)==set(plan),'有重複或少'
print('合計',len(allb),'批數',len(batches),'沒有重複、沒有少')
COLD=600                                          # 每批重新冷編,舊紀錄 8 到 11 分
def end(macs,extra=0,late=None):                  # 誰先空誰拿下一批;extra=不走引擎的其他刀(小時)
    h=[0]*macs+([late*3600] if late is not None else [])
    js=[sum(map(secs,b))+COLD for b in batches]+[target/2+COLD]*round(extra*3600/(target/2))
    for j in js: h[h.index(min(h))]+=j
    return round(max(h)/3600,1)
W=sum(map(secs,plan))/3600; X=float(sys.argv[5]) if len(sys.argv)>5 else 0
print(f'刀的時間 {W:.1f}+{X:.1f} 台時; 3 台 {end(3,X)}h; 4 台一起開 {end(4,X)}h; 第 4 台第 6 小時接 {end(3,X,6)}h; 第 12 小時接 {end(3,X,12)}h')
