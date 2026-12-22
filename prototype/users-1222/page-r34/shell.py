import json
v=json.load(open('out/variants.json'));pg={a:open(f'out/{a}.html').read() for a in('fix','patched')}
J=lambda x:json.dumps(x,ensure_ascii=False).replace('</','<\\/').replace('<!--','<\\!--')
ck=open('check.js').read()
h='''<!doctype html><html lang="zh-Hant"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>省時四外掛公版測試頁</title><meta name="claude:search" content="none">
<style>html,body{margin:0;height:100%;background:#0c0d10;color:#e9e6dc;font:13px/1.5 -apple-system,"PingFang TC",sans-serif}body{display:flex;flex-direction:column;height:100vh}iframe{flex:1;border:0;width:100%;min-height:0}#bar{flex:none;display:flex;flex-wrap:wrap;gap:4px 8px;align-items:center;padding:6px 10px;background:#23262f;border-top:2px solid #e8b93a}button{font:inherit;background:#333846;color:inherit;border:1px solid #555;border-radius:5px;padding:2px 8px}button.on{background:#e8b93a;color:#111}#out{width:100%;max-height:110px;overflow:auto;white-space:pre-wrap}</style></head><body><iframe id="f" title="公版畫面"></iframe><div id="bar"><b>測試用控制列（不屬於公版）</b><span id="bs"></span><button id="ck">查 156 格</button><button id="cmp">比版面：乙對丙</button><div id="out"></div></div>
<script>const PG=%s,VA=%s;
%s
const F=document.getElementById('f'),O=document.getElementById('out');let cur;
const J2=x=>JSON.stringify(x).replace(/<\\//g,'<\\\\/');
const show=(k,h='#t4213')=>new Promise(r=>{cur=k;[...document.querySelectorAll('#bs button')].forEach(b=>b.classList.toggle('on',b.dataset.k===k));const v=VA[k];F.onload=()=>setTimeout(()=>r(F.contentWindow),250);F.srcdoc=PG[v.page].replace('/*H*/',()=>h).replace('/*F*/{}',()=>J2(v.data))});
document.getElementById('bs').innerHTML=Object.keys(VA).map(k=>`<button data-k="${k}">${k}</button>`).join(' ');
document.getElementById('bs').onclick=e=>{const b=e.target.closest('button');if(b){O.textContent='';show(b.dataset.k)}};
document.getElementById('ck').onclick=async()=>{O.textContent='查';let s='';for(const k in VA){const w=await show(k);try{const r=await CK(w);s+=`${k[0]}：有顯示 ${r.ok}，沒有 ${r.no.length}［${r.no.join(' ')}］｜壞字 ${r.bad.length}［${r.bad.slice(0,8).join('／')}］｜${r.read}\\n`}catch(e){s+=k[0]+'：'+e+'\\n'}O.textContent=s}};
document.getElementById('cmp').onclick=async()=>{const ks=Object.keys(VA),b=await SHAPE(await show(ks[1])),c=await SHAPE(await show(ks[2]));const d=b.findIndex((x,i)=>x!==c[i]);O.textContent=b.length===c.length&&d<0?`乙和丙完全一樣：比了 ${b.length} 個位置和文字`:`不一樣：${b.length} 對 ${c.length}，第 ${d} 個 ${String(b[d]).slice(0,120)} ｜ ${String(c[d]).slice(0,120)}`};
show(Object.keys(VA)[2]);</script></body></html>'''
h=h.replace('=%s,VA=%s;','='+'@PG@,VA=@VA@;').replace('\n%s\nconst F','\n@CK@\nconst F')
for a,b in(('@PG@',J(pg)),('@VA@',J(v)),('@CK@',ck)):h=h.replace(a,b,1)
open('out/index.html','w').write(h);print(len(h))
