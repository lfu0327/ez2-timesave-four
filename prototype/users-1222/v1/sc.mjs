import fs from 'node:fs';import path from 'node:path';import {spawnSync,spawn} from 'node:child_process';import {check,knives,fresh} from './ts4.mjs';
const N=+process.argv[3]||5,BASE=process.argv[2]||'site',KN=JSON.parse(fs.readFileSync(BASE==='site'?'knives.json':'knives10.json'));const P=BASE==='site'?'':'pkgs/m0/';
const D='tmp/run-'+BASE;const med=a=>{const b=[...a].sort((x,y)=>x-y);return{med:+b[b.length>>1].toFixed(2),min:+b[0].toFixed(2),max:+b.at(-1).toFixed(2)}};
const edit=(f,a,b)=>{const p=path.join(D,P+f),s=fs.readFileSync(p,'utf8');if(!s.includes(a))throw new Error('no '+a);fs.writeFileSync(p,s.replace(a,()=>b));const t=new Date(Date.now()-60000);fs.utimesSync(p,t,t)};
const plain=()=>{const t=performance.now();const o=[];const c=(...a)=>{const r=spawnSync(process.execPath,a,{cwd:D,encoding:'utf8'});o.push(r.status);return r.status===0};
 const files=fs.globSync('**/tests/*.test.ts',{cwd:D,exclude:f=>f==='node_modules'});const ok=c('node_modules/typescript/bin/tsc','--noEmit','-p','.')&&c('--no-warnings','--test',...files)&&c('build.mjs');return{secs:(performance.now()-t)/1000,ok}};
const changes={'小改一支(coupon.ts)':['src/coupon.ts','return code.trim()','return String(code).trim()'],'小改共用(money.ts)':['src/money.ts',"rest.toString()","String(rest)"],'小改最底層(html.ts)':['src/html.ts','(c) => MAP[c]!','(ch) => MAP[ch]!'],'只改樣式(site.css)':['public/site.css','8px','9px'],'改翻譯(en.json)':['locales/en.json','"Buy"','"Get"'],'只改註解(slug.ts)':['src/slug.ts','export','// tidy\nexport']};
const R={};const rec=(k,v)=>{(R[k]??=[]).push(v)};const cp=(a,b)=>fs.copyFileSync(a,b);
for(let i=0;i<N;i++){
 fresh(BASE,D);const L='tmp/c.jsonl',K='tmp/k.jsonl';for(const f of [L,K])fs.rmSync(f,{force:true});
 rec('檢查|第一次|沒開',plain().secs);let r=await check(D,{mode:'off'});rec('檢查|第一次|只並排、不沿用',r.secs);r=await check(D,{ledger:L});rec('檢查|第一次|有開',r.secs);
 const rk0=await knives(D,KN,{ledger:'tmp/k0.jsonl.new',mode:'tree'});rec('刀|第一次|現行',rk0.secs);const rk=await knives(D,KN,{ledger:K});rec('刀|第一次|有開',rk.secs);R.first=Object.values(rk.res).reduce((a,x)=>(a[x.s]=(a[x.s]??0)+1,a),{});
 for(const[n,c]of Object.entries(changes)){fresh(BASE,D);edit(...c);cp(L,'tmp/c2');cp(K,'tmp/k2');
  const p=plain();rec(`檢查|${n}|沒開`,p.secs);const q=await check(D,{ledger:'tmp/c2'});rec(`檢查|${n}|有開`,q.secs);R[`檢查|${n}|重跑幾項`]=`${q.ran}/${q.ran+q.reused}`;
  if(i<3||BASE==='site'){fs.renameSync('tmp/k0.jsonl.new','tmp/k0');cp('tmp/k0','tmp/k0.jsonl.new');const a=await knives(D,KN,{ledger:'tmp/k0',mode:'tree'});rec(`刀|${n}|現行`,a.secs);const b=await knives(D,KN,{ledger:'tmp/k2'});rec(`刀|${n}|有開`,b.secs);R[`刀|${n}|重跑幾把`]=`${b.ran}/${KN.length}`;
   const bad=KN.filter(k=>a.res[k.id].s!==b.res[k.id].s).map(k=>k.id);R[`刀|${n}|和全跑不同`]=(R[`刀|${n}|和全跑不同`]??0)+bad.length}}
 // red then fix
 fresh(BASE,D);cp(L,'tmp/c2');edit('src/coupon.ts','cents < c.min','cents <= c.min');let p=plain();const a1=p.secs;fresh(BASE,D);p=plain();rec('檢查|改錯再修好|沒開 看到紅',a1);rec('檢查|改錯再修好|沒開 全部',a1+p.secs);
 fresh(BASE,D);edit('src/coupon.ts','cents < c.min','cents <= c.min');let q=await check(D,{ledger:'tmp/c2'});const f=q.first,q1=q.secs;R.redsample=Object.entries(q.res).filter(x=>!x[1].good).map(([k,v])=>[k,v.fail]);fresh(BASE,D);q=await check(D,{ledger:'tmp/c2'});rec('檢查|改錯再修好|有開 看到紅',f);rec('檢查|改錯再修好|有開 全部',q1+q.secs);
 // knives: add the missing test for the title, then resume
 fresh(BASE,D);cp(K,'tmp/k2');edit('tests/pages.test.ts',"test('product'","import { layout } from '../src/pages/layout.ts';\ntest('title is escaped', () => { assert.match(layout('en', '<b>', ''), /<title>&lt;b&gt;/); });\ntest('product'");
 const K2=KN.map(k=>k.file.endsWith('layout.ts')&&k.survives&&(!P||k.file.startsWith(P))?{...k,expect:'title is escaped'}:k);const ev=[];let a=await knives(D,K2,{ledger:'tmp/k0.jsonl.new',mode:'tree'});rec('刀|補測試後續跑|現行',a.secs);let b=await knives(D,K2,{ledger:'tmp/k2',events:e=>ev.push(e)});rec('刀|補測試後續跑|有開',b.secs);const lid=KN.find(k=>k.file.endsWith('layout.ts')&&k.survives).id;rec('刀|補測試後續跑|有開 那一把多久知道',ev.find(e=>e.id===lid&&e.state==='BIT')?.t??-1);R['刀|補測試後續跑|重跑幾把']=`${b.ran}/${KN.length}`;R['刀|補測試後續跑|和全跑不同']=KN.filter(k=>a.res[k.id].s!==b.res[k.id].s).length;if(i===0)fs.writeFileSync('out-events-'+BASE+'.jsonl',ev.map(e=>JSON.stringify(e)).join('\n'));
 // interrupted
 fresh(BASE,D);for(const m of ['tree','deps','off']){const l='tmp/ki-'+m;fs.rmSync(l,{force:true});const t=performance.now();spawnSync(process.execPath,['part.mjs',D,m,l,String(KN.length>>1),BASE]);const x=(performance.now()-t)/1000;const z=await knives(D,KN,{ledger:l,mode:m});rec(`刀|跑到一半停掉|${{tree:'現行',deps:'有開',off:'從頭來'}[m]} 接完`,z.secs)}
 console.error('round',i+1);fs.rmSync('tmp/k0.jsonl.new',{force:true})}
const o={};for(const[k,v]of Object.entries(R))o[k]=Array.isArray(v)&&typeof v[0]==='number'?med(v):v;fs.writeFileSync('out-'+BASE+'.json',JSON.stringify(o,null,1));for(const[k,v]of Object.entries(o))console.log(k,typeof v==='object'?JSON.stringify(v):v);
