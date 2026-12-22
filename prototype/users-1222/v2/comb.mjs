import fs from 'node:fs';import path from 'node:path';import {spawn} from 'node:child_process';
const [B,n]=[process.argv[2],+process.argv[3]];process.env.TSB=path.resolve('tmp/tsb-'+B);const {check,fresh}=await import('./ts5.mjs');
const P=B==='site'?'':'pkgs/m0/',D='tmp/cb-'+B,L='tmp/cb-'+B+'.l',F=path.resolve('tmp/tsf-'+B);const R={};const rec=(k,v)=>(R[k]??=[]).push(v);
const run=a=>new Promise(r=>{const c=spawn(process.execPath,a,{cwd:D,stdio:'ignore'});c.on('close',rc=>r(rc))});
const files=()=>fs.globSync('**/tests/*.test.ts',{cwd:D,exclude:f=>f==='node_modules'});
const free=async()=>{const t=performance.now();await Promise.all([run(['node_modules/typescript/bin/tsc','--noEmit','-p','.','--incremental','--skipLibCheck','--tsBuildInfoFile',F]),run(['--no-warnings','--test',...files()]),run(['build.mjs'])]);return(performance.now()-t)/1000};
const edit=(f,a,b)=>{const p=path.join(D,P+f),s=fs.readFileSync(p,'utf8');if(!s.includes(a))throw a;fs.writeFileSync(p,s.replace(a,()=>b));const t=new Date(Date.now()-6e4);fs.utimesSync(p,t,t)};
const E=[['改一行程式','src/coupon.ts','return code.trim()','return String(code).trim()'],['改共用一行','src/money.ts','rest.toString()','String(rest)'],['改翻譯','locales/en.json','"Buy"','"Get"']];
for(let i=0;i<n;i++){for(const f of[L,F,process.env.TSB])fs.rmSync(f,{force:true});fresh(B,D);const o=[async()=>rec('第一次|只開工具快取+並排',await free()),async()=>rec('第一次|外掛+工具快取',(await check(D,{ledger:L})).secs)];if(i%2)o.reverse();for(const f of o)await f();
 for(const[k,...e]of E){fresh(B,D);edit(...e);const l=L+'2',b0=fs.readFileSync(process.env.TSB),f0=fs.readFileSync(F);fs.copyFileSync(L,l);const q=[async()=>rec(k+'|只開工具快取+並排',await free()),async()=>rec(k+'|外掛+工具快取',(await check(D,{ledger:l})).secs)];if(i%2)q.reverse();for(const f of q)await f();fs.writeFileSync(process.env.TSB,b0);fs.writeFileSync(F,f0)}}
for(const[k,v]of Object.entries(R)){v.sort((a,b)=>a-b);console.log(k,v[v.length>>1].toFixed(2),`(${v[0].toFixed(2)}–${v.at(-1).toFixed(2)})`)}
