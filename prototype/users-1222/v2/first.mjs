import fs from 'node:fs';import path from 'node:path';import {spawn} from 'node:child_process';
process.env.TSB=path.resolve('tmp/tsb-f');const {check,fresh}=await import('./ts6.mjs');const D='tmp/ff',L='tmp/ff.l',R={};const rec=(k,v)=>(R[k]??=[]).push(v);
const seen=()=>{fresh('site10',D);const p=D+'/pkgs/m9/src/coupon.ts',s=fs.readFileSync(p,'utf8');fs.writeFileSync(p,s.replace('cents < c.min','cents <= c.min'));const t=new Date(Date.now()-6e4);fs.utimesSync(p,t,t)};
const plain=()=>new Promise(r=>{const files=fs.globSync('**/tests/*.test.ts',{cwd:D,exclude:f=>f==='node_modules'}).sort();const t=performance.now();let f=null,o='';const c=spawn(process.execPath,['--no-warnings','--test',...files],{cwd:D});c.stdout.on('data',d=>{o+=d;if(f===null&&/^\s*(✖|not ok)/m.test(o))f=(performance.now()-t)/1000});c.on('close',()=>r(f))});
fs.rmSync(L,{force:true});fresh('site10',D);await check(D,{ledger:L});
for(let i=0;i<4;i++){const q=[async()=>{seen();rec('只跑全部測試(工具自己)',await plain())},async()=>{seen();globalThis.ORDER=1;rec('底座同時跑,照原順序',(await check(D,{mode:'off'})).first)},async()=>{seen();globalThis.ORDER=1;fs.copyFileSync(L,L+'2');const r=await check(D,{ledger:L+'2'});rec('底座同時跑 + ① 碰得到的先跑(全部仍跑完)',r.first);R.n=[r.ran]}];if(i%2)q.reverse();for(const f of q)await f()}
for(const[k,v]of Object.entries(R)){v.sort((a,b)=>a-b);console.log(k,v.map(x=>x.toFixed(2)).join(' '))}
