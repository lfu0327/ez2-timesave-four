// Flutter: usual way / the tool's own fastest way / plugin. node flcomb.mjs small 5
import fs from 'node:fs';import {execFileSync} from 'node:child_process';import {plug,exec,runTests,Proj} from './flsel.mjs';
const[S,n]=[process.argv[2],+process.argv[3]];const W='/WORK/mob/wk/';const M=['plain','best','plug'];const R=[];const now=()=>performance.now();
const rec=(c,m,v,x={})=>{R.push({c,m,secs:+v.toFixed(3),...x});console.log(c,m,v.toFixed(2),JSON.stringify(x))};
const sync=(a,b)=>{fs.rmSync(b,{recursive:true,force:true});execFileSync('cp',['-a',a,b])};const D=m=>W+S+'-'+m,SN=m=>W+S+'-'+m+'.snap',L=W+S+'.ledger';
const all=d=>new Proj(d).tests();
const go={plain:async d=>{const t=now();const r=await runTests(d,all(d),{merged:false});const a=await exec(d,'flutter',['analyze','--no-pub','--no-fatal-infos']);return{secs:(now()-t)/1e3,ok:Object.values(r.res).every(Boolean)&&a.rc===0,first:r.first}},
 best:async d=>{const t=now();const[r,a]=await Promise.all([runTests(d,all(d)),exec(d,'dart',['analyze'])]);return{secs:(now()-t)/1e3,ok:Object.values(r.res).every(Boolean)&&a.rc===0,first:r.first}},
 plug:async d=>{const r=await plug(d,{ledger:L});return{secs:r.secs,ok:Object.values(r.res).every(Boolean)&&(r.ana===0||r.ana==='沿用'),first:r.first,ran:r.ran,ana:r.ana===0?'跑':r.ana}}};
const edit=(d,[f,a,b],i)=>{const p=d+'/'+f,s=fs.readFileSync(p,'utf8');if(!s.includes(a))throw Error(f+a);fs.writeFileSync(p,s.replace(a,()=>b.replaceAll('#',String(i+2))))};
const E=[['什麼都沒改',null],['改一行程式(折扣碼)',['lib/m0/coupon.dart','code.trim().toUpperCase()','code.trim().toUpperCase().substring(0 * #)']],
 ['改大家共用的一行(金額格式)',['lib/core/money.dart','final rest = abs % 100;','final rest = abs % 100 + 0 * #;']],['改畫面共用元件一行',['lib/core/price_text.dart','mainAxisSize: MainAxisSize.min','spacing: 0.0 * #, mainAxisSize: MainAxisSize.min']],
 ['只加一行註解',['lib/m0/coupon.dart','String clean','// note #\nString clean']],['只改翻譯',['assets/lang/en.json','Only {n} left','Just {n} left #']],['改設定(版本號)',['pubspec.yaml','version: 1.0.0','version: 1.0.#']]];
const BAD=['lib/m0/coupon.dart','cents < c.min','cents <= c.min'];
for(let i=0;i<n;i++){const ord=M.map((_,j)=>M[(i+j)%3]).filter(m=>!(m==='plain'&&i>=(S==='big'?2:3)));
 for(const m of ord){fs.rmSync(D(m),{recursive:true,force:true});execFileSync('cp',['-a','fl/'+S,D(m)]);for(const x of['build'])fs.rmSync(D(m)+'/'+x,{recursive:true,force:true});fs.rmSync(process.env.HOME+'/.dartServer/.analysis-driver',{recursive:true,force:true});if(m==='plug')fs.rmSync(L,{force:true});const{secs,...x}=await go[m](D(m));rec('第一次',m,secs,x);sync(D(m),SN(m));if(m==='plug')fs.copyFileSync(L,L+'.snap')}
 const back=m=>{sync(SN(m),D(m));if(m==='plug')fs.copyFileSync(L+'.snap',L)};
 for(const[c,e]of E)for(const m of ord){back(m);if(e)edit(D(m),e,i);const{secs,...x}=await go[m](D(m));rec(c,m,secs,x)}
 for(const m of ord){back(m);edit(D(m),BAD,i);const a=await go[m](D(m));rec('改錯:看到第一個紅',m,a.first);const s=fs.readFileSync(D(m)+'/'+BAD[0],'utf8');fs.writeFileSync(D(m)+'/'+BAD[0],s.replace(BAD[2],'cents + 0 * '+(i+2)+' < c.min'));const b=await go[m](D(m));rec('改錯再修好:兩輪合計',m,a.secs+b.secs,{a:a.ok,b:b.ok,ran:[a.ran,b.ran]})}}
fs.writeFileSync(`out-fl-${S}.json`,JSON.stringify(R));const g={};for(const r of R)(g[r.c+'|'+r.m]??=[]).push(r.secs);for(const[k,v]of Object.entries(g)){v.sort((a,b)=>a-b);console.log(k,v[v.length>>1].toFixed(2),`(${v[0].toFixed(2)}–${v.at(-1).toFixed(2)}) n=${v.length}`)}
