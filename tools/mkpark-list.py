#!/usr/bin/env python3
# 把「先放一邊」的刀做成 aib27-park-run.sh 的清單。用法:mkpark-list.py 刀單plan.json 刀號檔... > 清單.json
#   刀號檔:每行第一欄是刀號(三台的 run/parked.tsv 直接給就行)。同一條指令的放一起,一組最多 3 把。
import json,sys
P=json.load(open(sys.argv[1])); K=P['knives']; ids=[]
for f in sys.argv[2:]:
    for l in open(f):
        w=l.split('\t')[0].strip()
        if w and w not in ids: ids.append(w)
bad=[i for i in ids if i not in K]
if bad: sys.exit('刀單裡沒有:%s'%bad)
by={}
for i in sorted(ids,key=lambda i:(K[i]['cmd'],i)): by.setdefault(tuple(K[i]['cmd']),[]).append(i)
G=[{'cmd':list(c),'expect':sorted({K[i]['expect_fail'] for i in v[x:x+3]}),'knives':[dict({f:K[i][f] for f in('file','old','new','expect_fail','cmd')},name=i) for i in v[x:x+3]]} for c,v in by.items() for x in range(0,len(v),3)]
json.dump({'commit':P['commit'],'groups':G},sys.stdout,ensure_ascii=False,indent=1); print(file=sys.stdout)
print('%d 把,%d 組'%(len(ids),len(G)),file=sys.stderr)
