// turn real prototype runs of the small site into the page's window.TS shape
import fs from 'node:fs';import path from 'node:path';import {check,knives,fresh} from './ts4.mjs';
const KN=JSON.parse(fs.readFileSync('knives.json')),D='tmp/user',L='tmp/u.c',K='tmp/u.k';for(const f of[L,K])fs.rmSync(f,{force:true});
const edit=(f,a,b)=>{const p=path.join(D,f),s=fs.readFileSync(p,'utf8');if(!s.includes(a))throw a;fs.writeFileSync(p,s.replace(a,()=>b));const t=new Date(Date.now()-6e4);fs.utimesSync(p,t,t)};
const prev=l=>new Map(fs.readFileSync(l,'utf8').trim().split('\n').map(s=>{const r=JSON.parse(s);return[r.id,r]}));
const tz=ms=>new Date(ms+8*36e5).toISOString().slice(0,19);
fresh('site',D);await check(D,{ledger:L});await knives(D,KN,{ledger:K});
const days={},items=[],runs=[],unit={};let ran=0,clock=0,one=[],three={};let audit=0,same=0;
const E=[['小改一支','src/coupon.ts','return code.trim()','return String(code).trim()'],['改翻譯','locales/en.json','"Buy"','"Get"'],['只改樣式','public/site.css','8px','9px']];
for(const[n,f,a,b]of E){fresh('site',D);edit(f,a,b);
 const pc=prev(L),pk=prev(K),l='tmp/u.c2',k='tmp/u.k2';fs.copyFileSync(L,l);fs.copyFileSync(K,k);const c=await check(D,{ledger:l});const now=Date.now();let s=0,m=0;const day=tz(now).slice(0,10),q=day+'T'+Math.floor(+tz(now).slice(11,13)/3);const d=days[day]??=[0,0,0,0,0,0];
 for(const[id,r]of Object.entries(c.res)){if(r.s==='沿用'){const z=pc.get(id).secs;s+=z;m++;unit[id]=(unit[id]??0)+z;items.push([id,n,2,{[q]:[z,0,1]}])}else{ran++;d[4]+=r.secs;items.push([id,n,2,{[q]:[0,r.secs,1]}])}}
 runs.push([tz(now),+s.toFixed(2),m]);d[1]+=s;clock+=s/3;
 const ev=[];const t=Date.now()/1000;const r=await knives(D,KN,{ledger:k,events:e=>ev.push(e)});const full=await knives(D,KN,{mode:'off'});audit+=KN.length;same+=KN.filter(x=>full.res[x.id].s===r.res[x.id].s).length;
 for(const x of KN){const v=r.res[x.id],re=v.s==='沿用'||/沿用/.test(v.s)||ev.some(e=>e.id===x.id&&e.state==='沿用');const z=re?pk.get(x.id).secs:v.secs;one.push([+z.toFixed(3),re?1:0,x.file]);d[re?0:3]+=z;items.push([x.file,n,1,{[q]:re?[z,0,1]:[0,z,1]}])}
 three={'這台電腦':ev.filter(e=>['BIT','SURVIVED'].includes(e.state)).map(e=>[+(t+e.t).toFixed(2),r.res[e.id].secs??0]).sort((a,b)=>a[0]-b[0])};
 if(n==='小改一支')globalThis.O={one,three,nm:n,rn:one.filter(x=>!x[1]).length,ok:Object.values(r.res).filter(v=>v.s==='BIT'&&!v.reused).length,bad:Object.values(r.res).filter(v=>v.s==='SURVIVED').length,re:one.filter(x=>x[1]).length};one=[]}
const U={at:Date.now()/1000|0,days,items,one:O.one,oneName:'小改一支',two:{runs,unit:Object.entries(unit).sort((a,b)=>b[1]-a[1]).map(x=>[x[0],+x[1].toFixed(2)]),ledgers:3,ran,clock:+clock.toFixed(2),audit,same,stops:0},three:O.three,threeName:'小改一支',live:[{name:'小改一支：小測試',host:'這台電腦',done:O.rn,total:O.rn,ok:O.ok,bad:O.bad,run:false}],miss:[],slow:[]};
fs.writeFileSync('./user.json',JSON.stringify(U));console.log(O.one.length,O.re,JSON.stringify(days),audit,same,JSON.stringify(U.two).slice(0,400));
