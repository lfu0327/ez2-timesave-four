import json,re
V='../../../view/'
ts=open(V+'VIEW-timesave-data-seat9a-1218n.js').read(); rel=open(V+'VIEW-release-progress-r34-musebot-1220.js').read()
N=dict(ts='VIEW-timesave-data-seat-9axxx-1218n.js',h='VIEW-hosts-live-r32-agy-1219.js',i='VIEW-timesave-improve3-seat-9axxx.js',rel='VIEW-release-progress-r34-musebot-1220.js',g='VIEW-timesave-grade-seat-9axxx-1219-r2.js')
d=json.loads(ts[ts.index('{'):ts.rindex('}')+1]); own=ts.replace('window.TS={','window.TS={"own":1,',1)
at=d['at']; names=list(dict.fromkeys(x[0] for x in d['items']))
sc={n:('now' if i%5==0 else 'later' if i%5<3 else '') for i,n in enumerate(names)}; kc={n:10 for n in names[:40]}
J=lambda x:json.dumps(x,ensure_ascii=False)
tsg='window.TSG='+J(dict(sc=sc,kc=kc,hrs=19,cand=8651,now=0,nowRun=961,reused=120,later=7570,laterHeavy=300,done=0,round='範例資料',by='範例 AI ',at='2026-12-19',t=at,wrong=1,sample='30 把都一樣'))+';window.TSgot&&window.TSgot(1);'
H=[dict(n='mac-mini-a',s='busy',t='跑刀中，範例',e=dict(rust='1.90',git='2.50',free=45)),dict(n='mac-mini-b',s='free',t='空著，範例',e=dict(rust='1.90',git='2.50',free=120)),dict(n='macbook-a',s='un',t='在忙，範例',e=dict(rust='1.89',git='2.49')),dict(n='windows-a',s='wait',t='先不用，範例'),dict(n='ben',s='off',t='連不上，範例',o=at-86400),dict(n='windows',s='off',t='連不上，範例',o=at-20*86400)]
tsh='window.TSH='+J(dict(at=at,h=H))+';window.TSHgot&&window.TSHgot();'
rows=[]
for k in (4,2,1,3):
  rows+= [dict(k=k,g='急',a=f'範例：緊急的一條 {k}',p=2,e='範例現象',s='範例建議',c='範例結論',by='seat-aexxx',v=[dict(w='seat-aexxx',h='17:00',v='做',t='範例理由'),dict(w='seat-afxxx',h='17:02',v='改',t='')]),dict(k=k,g='般',a='範例：一般的一條',p=0.5,e='範例現象',s='範例建議',by='seat-00xxx')]
imp='window.IMP='+J(dict(at='範例 12-19 23:00',round='範例輪',note='範例備註',src='範例原文',doc='範例結論檔',ev=[['甲','乙','丙']],rows=rows))+';window.IMPgot&&window.IMPgot();'
S=lambda **k:{N[a]:b for a,b in k.items()}
import os
U=json.load(open('user.json')) if os.path.exists('user.json') else None
E={k:None for k in ()}
M=lambda x:x.replace('"miss":[]','"miss":["windows"]')
assert '"miss":[]' in ts
var={
 '甲 r34 只修語法＋倉裡的資料':('fix',S(ts=ts,rel=rel)),
 '乙 同甲，補上範例的三個檔':('fix',S(ts=M(ts),rel=rel,g=tsg,h=tsh,i=imp)),
 '丙 改好缺資料的字＋同乙的資料':('patched',S(ts=M(own),rel=rel,g=tsg,h=tsh,i=imp)),
 '丁 改好＋用戶小網站（這次真的量的）':('patched',S(ts='window.TS='+J(U)+';window.TSgot&&window.TSgot();') if U else S()),
 '戊 改好＋全新用戶，一筆都沒有':('patched',S(ts='window.TS='+J(dict(at=at+200000))+';window.TSgot&&window.TSgot();')),
 '己 沒改＋全新用戶（現在會怎樣）':('fix',S(ts='window.TS='+J(dict(at=at+200000,days={},items=[]))+';window.TSgot&&window.TSgot();')),
 '庚 改好＋資料檔讀不到':('patched',S()),
}
json.dump({k:dict(page=a,data=b) for k,(a,b) in var.items()},open('out/variants.json','w'),ensure_ascii=False)
print({k:sum(map(len,b.values())) for k,(a,b) in var.items()})
