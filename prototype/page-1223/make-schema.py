# the page's one format as a JSON Schema (2020-12). Unknown fields are not allowed; every field may be null or missing: that means "not known".
import json
N=lambda d,t='number',**k:{'type':[t,'null'],'description':d,**k}
S=lambda d,**k:N(d,'string',**k)
B=lambda d:N(d,'boolean')
RD=lambda:{'type':['number','string','null'],'description':'哪一輪:這一輪開始的時間(1970 起的毫秒),頁面用看的人那台電腦的時區寫成「12/23 01:11 那一輪」;也可以直接給字'}
O=lambda d,p,req=():{'type':['object','null'],'description':d,'properties':p,'required':list(req),'additionalProperties':False}
A=lambda d,i:{'type':['array','null'],'description':d,'items':i}
PL={'enum':['grade','precheck','shadow','hosts']}
sv=lambda n:O(n,{'saved':N('真的省下幾秒,可以是負的(多花)。還沒真的省過 = null,不是 0'),'spent':N('這天真的花幾秒',minimum=0)})
s={'$schema':'https://json-schema.org/draft/2020-12/schema','title':'省時四外掛公版頁的資料 v1','type':'object','required':['v','kind'],'additionalProperties':False,'properties':{
'v':{'const':1},'kind':{'const':'timesave-page'},
'last_ms':N('最後一筆紀錄的時間(1970 起的毫秒)'),'detail':S('明細頁,只收 / 或 # 開頭的位置'),'unreachable':A('連不上的主機名',{'type':'string'}),
'plugins':A('裝了哪些、開著沒',O('',{'name':PL,'on':B('開著'),'say':S('右邊小字要改成的一句,例:還在比對,第 2 / 3 輪')},['name'])),
'totals':O('整頁共用的數',{'estimated':N('總省時裡有幾秒是推算的'),'unknown_rounds':N('有幾輪算不出省多少'),'steady_rounds':N('連續幾輪沒人出手救、都對、Mac 和 Windows 都跑過')}),
'days':A('一天一列,本機時區的日期。只放真的省過的日子',O('',{'date':{'type':'string','pattern':r'^\d{4}-\d\d-\d\d$'},'shadow':sv('影子續跑'),'precheck':sv('快掃除雷'),'hosts':sv('多機智配')},['date'])),
'items':A('每個項目在每一輪花多少、省多少',O('',{'label':{'type':'string'},'round':RD(),'plugin':{'enum':['shadow','precheck','hosts']},'from_ms':N('最早'),'to_ms':{'type':'number'},'saved':N('省下幾秒'),'spent':N('花了幾秒'),'count':N('幾筆')},['label','plugin','to_ms'])),
'round':O('最近一輪的每一項',{'name':RD(),'kind':{'enum':['test','knife',None],'description':'test 寫「項、過了」,knife 寫「把、抓到」'},'total':N('這一輪一共幾項。比 runs 多 = 有幾項還沒輪到'),'reuse':B('真的開始沿用了'),'runs':A('照完成順序',O('',{'label':{'type':'string'},'secs':N('幾秒;沒跑成 = null'),'reused':B('這次真的沿用'),'can_reuse':B('可以沿用,照樣跑了'),'result':S('「表」的結果欄。過了 = null')},['label']))}),
'shadow':O('說可以沿用的,真跑之後對不對',{'checked':N('比了幾次'),'right':N('對幾次')}),
'hosts_round':O('最近一輪在哪幾台跑',{'name':RD(),'hosts':A('一台一列',O('',{'name':{'type':'string'},'runs':A('',O('',{'end_ms':N('做完的時間'),'secs':N('幾秒')}))},['name']))}),
'precheck':O('快掃除雷',{'rounds_seen':N('看了幾輪'),'ran':N('這一輪跑了幾項'),'waited_less':N('人少等幾秒'),'blocked':N('真的擋下、沒跑'),'warned':N('只提醒、照跑'),'missed':N('沒先說、結果沒跑成'),'blocked_saved':N('擋下省幾秒'),'missed_wasted':N('漏掉白跑幾秒'),'checked':N('對了幾次'),'right':N('說對幾次'),'stops':N('提早攔下壞的改動'),
 'rounds':A('有真的省的每一輪',O('',{'name':RD(),'saved':N('秒'),'count':N('幾項')})),'by_file':A('哪個程式省最多',O('',{'label':S(''),'saved':N('秒')})),
 'list':A('雷清單',O('',{'title':S('標題'),'caught':B('有先說'),'right':B('先說的對不對:真的沒跑成 = true,結果過了 = false,對不出來 = null'),'result':S('右邊那句'),'why':S('原因'),'note':S('補一句'),'rows':A('',O('',{'host':S('哪一台'),'place':S('第幾項'),'of':S('一共'),'before':S('前面跑了'),'cost':S('省下或白跑'),'kept':S('前面的還能用')}))}))}),
'now':A('「現在這一輪」一份一列',O('',{'name':S('名字'),'host':S('哪台'),'state':S('狀態字,由 Rust 給'),'running':B('正在跑'),'done':N('做完幾項'),'total':N('一共'),'ok':N('過了;不確定不算'),'look':N('要看:沒過 + 紅錯地方 + 沒跑成 + 不確定')})),
'grade':O('預檢分級',{'round':RD(),'items':A('',O('',{'label':{'type':'string'},'group':{'enum':['touched','rest','before',None],'description':'touched 有動到或新的;rest 沒動到;before 以前的'}},['label'])),'total':N('一共'),'touched':N('有動到、先跑'),'ran_already':N('這一輪中斷前跑過的'),'rest':N('沒動到、後面接著跑'),'always':N('永遠要跑的'),'must':N('一定要先跑的'),'not_here':N('這台不能跑的'),'idle':N('空檔再補'),'after':N('之後再補'),'avg_hours':N('用平均秒數算幾小時'),'wrong':N('分錯幾項'),'wrong_fixed':B('分錯的補跑過了'),'sooner':N('早幾秒看到錯(至少)'),'sample':S('抽查的結果')}),
'release':O('發版總進度',{'title':S(''),'sub':S(''),'at_ms':N(''),'waiting':S('卡在誰'),'notes':A('',{'type':'string'}),'steps':A('',O('',{'name':S(''),'text':S(''),'state':{'enum':['done','now','stop','todo',None]}}))}),
'hosts':O('點名',{'at_ms':N(''),'stale':B('舊了'),'list':A('',O('',{'name':S(''),'state':{'enum':['busy','free','un','wait','off',None]},'text':S('在做什麼'),'last_ms':N('最後上線'),'compiler':S('編譯工具版本'),'git':S(''),'free_gb':N('空間')}))}),
'learn':O('這次實跑學到什麼(用戶版還沒有來源)',{'at':S(''),'round':S(''),'note':S(''),'rows':A('',O('',{'plugin':PL,'weight':{'enum':['urgent','important','normal',None]},'title':S(''),'saw':S(''),'advice':S(''),'result':S(''),'step':N('0–4')}))}),
}}
json.dump(s,open('timesave-page.schema.json','w'),ensure_ascii=False,indent=1)
