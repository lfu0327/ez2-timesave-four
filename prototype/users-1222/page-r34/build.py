import re,json,sys
V='../../../view/'
src=open(V+'VIEW-timesave-gems4-seat9a-1220-r34.html').read()
def sub(s,a,b,n=1):
    assert s.count(a)>=1,(a[:80],s.count(a)); 
    return s.replace(a,b) if n==0 else s.replace(a,b,n)
# 1. only what makes it open: quotes + data loader (scratch harness)
fix=src
fix=sub(fix,"{seat-afxxx:'安全審查','seat-00xxx':'刀引擎','seat-18xxx':'後端',seat-aexxx:'驗收',seat-b5xxx:'頁面整合'}","{'seat-afxxx':'安全審查','seat-00xxx':'刀引擎','seat-18xxx':'後端','seat-aexxx':'驗收','seat-b5xxx':'頁面整合'}")
fix=sub(fix,"{mac-mini-a:'var(--p3)',mac-mini-b:'var(--alt)','mac-mini-b':'var(--alt)',macbook-a:'var(--p2)',windows-a:'var(--p4)',windows:","{'mac-mini-a':'var(--p3)','mac-mini-b':'var(--alt)','macbook-a':'var(--p2)','windows-a':'var(--p4)',windows:")
fix,n=re.subn(r"s\.src='([^']+)\?t='\+Date\.now\(\);s\.onload=\(\)=>s\.remove\(\);s\.onerror=(\(\)=>s\.remove\(\)|\(\)=>\{s\.remove\(\);if\(!D\)\$\('read'\)\.textContent='讀不到資料檔'\});document\.head\.append\(s\)",r"s.onerror=\2;const q_=window.__F['\1'];setTimeout(()=>{if(q_){s.text=q_;document.head.append(s)}else s.onerror()},0)",fix); assert n==5,n
fix=sub(fix,"location.hash","window.__H",0)
fix=sub(fix,"<title>","<script>window.__H='/*H*/';window.__F=/*F*/{};</script><title>")
# 2. missing-data wording
p=fix
p=sub(p,"BN=BLK.reduce((a,x)=>a+x[1],0),MN_=MISSB.reduce((a,x)=>a+x[1],0);","BN_=BLK.reduce((a,x)=>a+x[1],0),MM_=MISSB.reduce((a,x)=>a+x[1],0);let BN=null,MN_=null;/* 手寫的擋下、漏掉只屬於 aib 自己那份資料 */\nconst own=()=>!!(D&&D.own),LEN8=[0,0,0,0,0,0,0,0],nz=x=>{x=x||{};const o={...x,days:x.days||{},items:x.items||[],one:x.one||[],live:x.live||[],miss:x.miss||[],three:Object.fromEntries(Object.entries(x.three||{}).filter(q=>q[1]&&q[1].length)),two:{runs:[],unit:[],clock:0,ran:0,ledgers:0,audit:0,same:0,stops:0,...(x.two||{})}};BN=o.own?BN_:o.blocked??null;MN_=o.own?MM_:o.missed??null;return o},has=(k,d)=>Object.values((d||D).days).some(v=>k===4?v[6]||v[7]:v[k-1]||v[k+2]),NDT='還沒有資料',ND=(k,c,t)=>`${k?head(k,t||NDT+'。'):''}<div class=\"gr\">${c.map(([w,h])=>`<div class=\"card ${w}\"><h3>${h}</h3><p class=\"q\">${NDT}</p></div>`).join('')}</div>`;")
p=sub(p,"const a=D.days['2026-12-18'];if(a){","const a=D.own&&D.days['2026-12-18'];if(a){")
p=sub(p,"D=window.TS;mixG()","D=nz(window.TS);mixG()")
p=sub(p,"const x2=(D.days['2026-12-18']||[])[1]?720:0;","const x2=D.own&&(D.days['2026-12-18']||[])[1]?720:0;")
p=sub(p,"pct[4]=window.TSG?G0().later/G0().cand:0;","pct[4]=window.TSG?G0().later/G0().cand:0;const hp=[0,1,2,3,4].map(k=>k&&has(k)?pct[k]:null);")
p=sub(p,"return{sv,pct,rv:","return{sv,pct,hp,rv:")
p=sub(p,"vs[AX[k][0]]=[m.pct[k],k,'省時']","vs[AX[k][0]]=[m.hp[k],k,'省時']")
p=sub(p,'text-anchor="${an}">抽驗 未驗</text>','text-anchor="${an}">${p[2]===\'省時\'?\'省時 \'+NDT:\'抽驗 未驗\'}</text>')
nog="""<text class="gs" x="${x}" y="${y+5}" style="fill:${ink}">還沒有資料</text>"""
p=sub(p,"""lit&&k===2?`<text class="gs" x="${x}" y="${y-18}" ""","lit&&(k===2?BN==null:k!==4&&!has(k))?`"+nog+"""`:lit&&k===2?`<text class="gs" x="${x}" y="${y-18}" """)
p=sub(p,"dur(m.sv[4]):'還沒有資料'):dur(m.sv[k])):'—')","dur(m.sv[4]):'還沒有資料'):has(k)?dur(m.sv[k]):NDT):'—')")
p=sub(p,"!o?'未啟用':k===4?AI_T:m.ok[k]==null?'正確率 未驗':`擋下 ${BN} 把，漏掉 ${MN_} 把`","!o?'未啟用':k===4?(g4?AI_T:''):m.ok[k]==null?'正確率 未驗':BN==null?`抽驗 ${m.two.audit} 次，${m.two.same===m.two.audit?'全部吻合':'吻合 '+m.two.same+' 次'}`:`擋下 ${BN} 把，漏掉 ${MN_} 把`")
p=sub(p,"從左邊啟用一個外掛</span>`:","從左邊啟用一個外掛</span>`:!ks.some(k=>has(k))?`<span style=\"font-size:34px;letter-spacing:0\">${NDT}</span>`:")
p=sub(p,"'數字來自跑刀帳本，和下面","ks.length&&!ks.some(k=>has(k))?'':'數字來自跑刀帳本，和下面")
p=sub(p,"(ks.length===4?'這個總數","(ks.length===4&&own()?'這個總數")
p=sub(p,"ym=Math.max(...ss.flatMap(s=>s.p.map(p=>p[1]))),st=nice(ym)","ym=Math.max(...ss.flatMap(s=>s.p.map(p=>p[1])));if(!(ym>0))return`<p class=\"q\">沒有紀錄</p>`;const st=nice(ym)")
p=sub(p,"const news=k=>`","const news=k=>!own()?'':`")
p=sub(p,"const stable=()=>{","const stable=()=>{if(!own())return'';")
p=sub(p,"const imp=k=>{const I=window.IMP;if(!I)return`","const imp=k=>{const I=window.IMP;if(!I)return!own()?'':`")
p=re.sub(r"(const |[,;\n ])unc=k=>`",lambda m:m[1]+"unc=k=>!own()?'':`",p,1); assert "unc=k=>!own()" in p
p=sub(p,"mineCard=()=>`","mineCard=()=>!own()?`<div class=\"card c12\"><h3>開跑前擋下的，和漏掉的</h3><p class=\"q\">${BN==null?NDT:'擋下 '+BN+' 把，漏掉 '+(MN_??'不知道')+' 把'}</p></div>`:`")
p=sub(p,"<h3>抽驗 ${t.audit} 次，${t.same===t.audit?'全部吻合':'吻合 '+t.same+' 次'}</h3>","<h3>${t.audit?`抽驗 ${t.audit} 次，${t.same===t.audit?'全部吻合':'吻合 '+t.same+' 次'}`:'抽驗 未驗'}</h3>")
# dates written into sentences belong to aib's own data
p=sub(p,"2(){const t=M.two","2(){const ow=own(),dd=ow?'11 月 23 日到 25 日':M.two.when||'';const t=M.two")
p=sub(p,"`11 月 23 到 25 日的 ${t.ledgers} 輪紀錄：原本","`${ow?'11 月 23 到 25 日的 ':''}${t.ledgers} 輪紀錄：原本")
p=sub(p,"這之後的輪次引擎沒有印省下幾秒，那幾天一共 ${mins(t.clock)} 分。12 月 18 日開跑前擋下 1 把，又省下 12 分，到現在總共 ${dur(m.sv[2])}。漏掉的量到白跑 5.7 分，看下面這張。","${ow?`這之後的輪次引擎沒有印省下幾秒，那幾天一共 ${mins(t.clock)} 分。12 月 18 日開跑前擋下 1 把，又省下 12 分，到現在總共 ${dur(m.sv[2])}。漏掉的量到白跑 5.7 分，看下面這張。`:`到現在總共 ${dur(m.sv[2])}。`}")
p=sub(p,'<p class="q">11 月 23 日到 25 日。','<p class="q">${dd?dd+"。":""}',0)
p=sub(p,'<p class="q">11 月 23 日到 25 日，以項目數算','<p class="q">${dd?dd+"，":""}以項目數算')
p=sub(p,'<p class="q">11 月 23 日到 25 日的紀錄，看的是「省下不跑的，結果對不對」，跟上面漏掉的 ${MN_} 把不是同一件事。這張圖沒有 11 月 25 日之後的紀錄</p>','<p class="q">${ow?`11 月 23 日到 25 日的紀錄，看的是「省下不跑的，結果對不對」，跟上面漏掉的 ${MN_} 把不是同一件事。這張圖沒有 11 月 25 日之後的紀錄`:"看的是「省下不跑的，結果對不對」"}</p>')
# whole-tab guards
wrap="""{const g_=(n,ok,f)=>{const o=R_[n];R_[n]=()=>ok()?o():f()};
g_(5,()=>window.TSG,()=>ND(4,[['c12','每個項目，一顆寶石'],['c4','分好之後，它決定三個外掛怎麼開'],['c4','這一輪怎麼分'],['c4','不管怎麼分，這些永遠照完整檢查']]));
g_(2,()=>M.two.runs.length&&M.two.unit.length,()=>ND(2,[['c12','開跑前擋下的，和漏掉的'],['c7','省下的機器時間一路累積'],['c5','省最多的程式'],['c4','省下幾項'],['c8','抽驗 未驗']]));
g_(1,()=>D.one.length,()=>ND(1,[['c8','中間那一片，就是省下來的時間'],['c4','省下幾把'],['c7','每一把刀，一顆寶石'],['c5','哪些功能省最多']]));
g_(3,()=>M.A.length,()=>ND(3,[]).replace(/<div class="gr"><\\/div>$/,'')+`<div class="gr"><div class="card c12" id="hl">${hostIn()}</div>`+[['c12','每一台主機的時間河'],['c7','原本一台跑，現在幾台一起'],['c5','工作分得平均嗎'],['c12','各自的進度曲線']].map(([w,h])=>`<div class="card ${w}"><h3>${h}</h3><p class="q">${NDT}</p></div>`).join('')+'</div>');
g_(4,()=>Object.keys(D.days).length,()=>ND(0,[['c12','各自省下幾成'],['c12','各自一路省下多少']]));}
const HC={"""
p=sub(p,"const HC={",wrap)
p=sub(p,"loadRel();\n","loadRel();setTimeout(()=>{const e=$('rel');if(!window.REL&&!e._h){e.innerHTML='<h3>發版總進度</h3><p class=\"q\">還沒有發佈過</p>';e.hidden=false}},50);\n")

# found by running real user data
p=sub(p,"量到的 ${dur(add(P5[4].v)-P5[4].v[6])}，估的 ${dur(P5[4].v[6])}（預檢分級）。","${P5[4].n?`量到的 ${dur(add(P5[4].v)-P5[4].v[6])}，估的 ${P5[4].v[6]?dur(P5[4].v[6]):NDT}（預檢分級）。`:NDT+'。'}") if False else sub(p,"量到的 ${dur(add(P5[4].v)-P5[4].v[6])}，估的 ${dur(P5[4].v[6])}（預檢分級）。","${P5[4].n?`量到的 ${dur(add(P5[4].v)-P5[4].v[6])}，估的 ${dur(P5[4].v[6])}（預檢分級）。`:NDT+'。'}")
p=sub(p,"${p.a}（${p.b}）。點上面的格子","${p.a}${p.b?`（${p.b}）`:''}。點上面的格子")
p=sub(p,"${N[k].n} <b>${Math.round(pc(k)*100)}%</b></span>`","${N[k].n} <b>${m.hp[k]==null?NDT:Math.round(pc(k)*100)+'%'}</b></span>`")
p=sub(p,"：原本一台跑要 ${dur(m.ser)}，現在${hn}台一起 ${dur(m.e-m.s)}，這一輪省下 ${dur(m.rv[3])}，到現在總共 ${dur(m.sv[3])}。","${nA>1?`：原本一台跑要 ${dur(m.ser)}，現在${hn}台一起 ${dur(m.e-m.s)}，這一輪省下 ${dur(m.rv[3])}，到現在總共 ${has(3)?dur(m.sv[3]):NDT}。`:`，花了 ${dur(m.e-m.s)}。這一輪只用到一台，沒有省。`}")
i=p.index("<h3>原本一台跑，現在${hn}台一起</h3>");j=p.index("</svg>",i)+6
p=p[:i]+"${nA>1?`"+p[i:j]+"`:'<h3>原本一台跑，現在幾台一起</h3>'}"+p[j:]
p=sub(p,"$('read').textContent='讀不到資料檔'","{window.TS={at:Date.now()/1000|0};window.TSgot();window._nf=1;$('read').textContent='讀不到資料檔'}")
open('out/fix.html','w').write(fix);open('out/patched.html','w').write(p)
print(len(src),len(fix),len(p))
