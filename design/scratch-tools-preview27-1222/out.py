import json,csv,collections
R=json.load(open('/home/user/g/rtread.json')); D='/home/user/ez2-timesave-four/design/'
g=collections.defaultdict(lambda:[0,0,None,0])
for i,rest,f,t,rg,h in R:
    if 'walk-once' in t: t='bash crates/aib-accept/devflow-walk-once.sh(15 種走查)'
    x=g[(t,'、'.join('整個倉' if a=='' else '不明' if a=='?' else a for a in rg) if len(rg)<=12 else '、'.join(rg[:12])+f' 等 {len(rg)} 個')]; x[0]+=1; x[1]+=rest; x[3]=max(x[3],len(h) if h!=['範圍不明'] else -1); x[2]='範圍不明' if h==['範圍不明'] else ('有' if h else '沒有')
w=csv.writer(open('/home/user/g/readers.tsv','w'),delimiter='\t',lineterminator='\n'); w.writerow(['測試或指令','它讀的範圍','幾把刀','其中原本放在不跑','範圍裡有沒有改過的檔'])
for (t,r),x in sorted(g.items(),key=lambda a:(-a[1][1],a[0])): w.writerow([t,r,x[0],x[1],x[2]])
print(len(g),collections.Counter(x[2] for x in g.values()),sum(x[0] for x in g.values()))
u=[(k,x) for k,x in g.items() if x[2]=='範圍不明']; print(u[:12])
