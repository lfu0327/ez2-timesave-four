import fs from 'node:fs';import path from 'node:path';import {check,knives,fresh} from './ts4.mjs';
const KN=JSON.parse(fs.readFileSync('knives.json')),D='tmp/v2',L='tmp/v.c',K='tmp/v.k';const R={};const rec=(k,v)=>(R[k]??=[]).push(v);
for(let i=0;i<5;i++){for(const f of[L,K])fs.rmSync(f,{force:true});fresh('site',D);rec('檢查第一次',(await check(D,{ledger:L})).secs);rec('刀第一次',(await knives(D,KN,{ledger:K})).secs);
 const p=path.join(D,'src/coupon.ts');fs.writeFileSync(p,fs.readFileSync(p,'utf8').replace('return code.trim()','return String(code).trim()'));const t=new Date(Date.now()-6e4);fs.utimesSync(p,t,t);
 const a=await check(D,{ledger:L});rec('檢查改一行',a.secs);R.c=a.ran;const b=await knives(D,KN,{ledger:K});rec('刀改一行',b.secs);R.k=b.ran}
for(const[k,v]of Object.entries(R))console.log(k,Array.isArray(v)?v.sort((a,b)=>a-b).map(x=>x.toFixed(2)).join(' '):v);
