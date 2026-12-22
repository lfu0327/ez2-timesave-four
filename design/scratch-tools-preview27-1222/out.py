import json,csv,collections
R=json.load(open('/home/user/g/rt.json')); D='/home/user/ez2-timesave-four/design/'
add={x[0] for x in R if x[1] and x[5]}
rows=list(csv.reader(open(D+'LIST-grade-trial-ee91b2e85-1222.tsv'),delimiter='\t'))
for r in rows[1:]:
    if r[0] in add: r[2]='先跑'; r[3]='會啟動整支主程式' if '人在場' in r[4] else '執行時讀的檔改過'
csv.writer(open(D+'LIST-grade-trial-ee91b2e85-1222-r2.tsv','w'),delimiter='\t',lineterminator='\n').writerows(rows)
print(collections.Counter(r[2][:2] for r in rows[1:]))
g=collections.defaultdict(lambda:[0,0,None,0])
for i,rest,f,t,rg,h in R:
    if 'walk-once' in t: t='bash crates/aib-accept/devflow-walk-once.sh(15 種走查)'
    x=g[(t,'、'.join('整個倉' if a=='' else '不明' if a=='?' else a for a in rg) if len(rg)<=12 else '、'.join(rg[:12])+f' 等 {len(rg)} 個')]; x[0]+=1; x[1]+=rest; x[3]=max(x[3],len(h) if h!=['範圍不明'] else -1); x[2]='範圍不明' if h==['範圍不明'] else ('有' if h else '沒有')
w=csv.writer(open(D+'LIST-runtime-readers-ee91b2e85-1222-r1.tsv','w'),delimiter='\t',lineterminator='\n'); w.writerow(['測試或指令','它讀的範圍','幾把刀','其中原本放在不跑','範圍裡有沒有改過的檔'])
for (t,r),x in sorted(g.items(),key=lambda a:(-a[1][1],a[0])): w.writerow([t,r,x[0],x[1],x[2]])
print(len(g),collections.Counter(x[2] for x in g.values()),sum(x[0] for x in g.values()))
u=[(k,x) for k,x in g.items() if x[2]=='範圍不明']; print(u[:12])
