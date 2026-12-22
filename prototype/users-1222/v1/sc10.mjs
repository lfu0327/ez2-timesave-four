import fs from 'node:fs';import path from 'node:path';import {spawnSync,spawn} from 'node:child_process';import {check,knives,fresh} from './ts4.mjs';
const N=+process.argv[3]||5,BASE=process.argv[2]||'site',KN=[];const P=BASE==='site'?'':'pkgs/m0/';
const D='tmp/runx-'+BASE;const med=a=>{const b=[...a].sort((x,y)=>x-y);return{med:+b[b.length>>1].toFixed(2),min:+b[0].toFixed(2),max:+b.at(-1).toFixed(2)}};
const edit=(f,a,b)=>{const p=path.join(D,P+f),s=fs.readFileSync(p,'utf8');if(!s.includes(a))throw new Error('no '+a);fs.writeFileSync(p,s.replace(a,()=>b));const t=new Date(Date.now()-60000);fs.utimesSync(p,t,t)};
const plain=()=>{const t=performance.now();const o=[];const c=(...a)=>{const r=spawnSync(process.execPath,a,{cwd:D,encoding:'utf8'});o.push(r.status);return r.status===0};
 const files=fs.globSync('**/tests/*.test.ts',{cwd:D,exclude:f=>f==='node_modules'});const ok=c('node_modules/typescript/bin/tsc','--noEmit','-p','.')&&c('--no-warnings','--test',...files)&&c('build.mjs');return{secs:(performance.now()-t)/1000,ok}};
const changes={'小改一支(coupon.ts)':['src/coupon.ts','return code.trim()','return String(code).trim()'],'小改共用(money.ts)':['src/money.ts',"rest.toString()","String(rest)"],'改翻譯(en.json)':['locales/en.json','"Buy"','"Get"']};
const R={};const rec=(k,v)=>{(R[k]??=[]).push(v)};const cp=(a,b)=>fs.copyFileSync(a,b);
for(let i=0;i<N;i++){
 fresh(BASE,D);const L='tmp/cx.jsonl',K='tmp/k.jsonl';for(const f of [L])fs.rmSync(f,{force:true});
 rec('檢查|第一次|沒開',plain().secs);let r=await check(D,{mode:'off'});rec('檢查|第一次|只並排、不沿用',r.secs);r=await check(D,{ledger:L});rec('檢查|第一次|有開',r.secs);

 for(const[n,c]of Object.entries(changes)){fresh(BASE,D);edit(...c);cp(L,'tmp/cx2');
  const p=plain();rec(`檢查|${n}|沒開`,p.secs);const q=await check(D,{ledger:'tmp/cx2'});rec(`檢查|${n}|有開`,q.secs);R[`檢查|${n}|重跑幾項`]=`${q.ran}/${q.ran+q.reused}`;
}
 // red then fix
 fresh(BASE,D);cp(L,'tmp/cx2');edit('src/coupon.ts','cents < c.min','cents <= c.min');let p=plain();const a1=p.secs;fresh(BASE,D);p=plain();rec('檢查|改錯再修好|沒開 看到紅',a1);rec('檢查|改錯再修好|沒開 全部',a1+p.secs);
 fresh(BASE,D);edit('src/coupon.ts','cents < c.min','cents <= c.min');let q=await check(D,{ledger:'tmp/cx2'});const f=q.first,q1=q.secs;R.redsample=Object.entries(q.res).filter(x=>!x[1].good).map(([k,v])=>[k,v.fail]);fresh(BASE,D);q=await check(D,{ledger:'tmp/cx2'});rec('檢查|改錯再修好|有開 看到紅',f);rec('檢查|改錯再修好|有開 全部',q1+q.secs);
 console.error('round',i+1);0}
const o={};for(const[k,v]of Object.entries(R))o[k]=Array.isArray(v)&&typeof v[0]==='number'?med(v):v;fs.writeFileSync('out-'+BASE+'.json',JSON.stringify(o,null,1));for(const[k,v]of Object.entries(o))console.log(k,typeof v==='object'?JSON.stringify(v):v);
