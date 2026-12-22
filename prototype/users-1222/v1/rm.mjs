import fs from 'node:fs';import path from 'node:path';import {spawn} from 'node:child_process';import {check,fresh} from './ts4.mjs';
const [B,n]=[process.argv[2],+process.argv[3]];const P=B==='site'?'':'pkgs/m0/',D='tmp/rm-'+B;
const run=(a,re)=>new Promise(r=>{const t=performance.now();let o='',f=null;const c=spawn(process.execPath,a,{cwd:D});const g=d=>{o+=d;if(f===null&&re&&re.test(o))f=(performance.now()-t)/1000};c.stdout.on('data',g);c.stderr.on('data',g);c.on('close',rc=>r({rc,o,f,s:(performance.now()-t)/1000}))});
const R={};const rec=(k,v)=>(R[k]??=[]).push(v);const med=a=>{const b=[...a].sort((x,y)=>x-y);return `${b[b.length>>1].toFixed(2)} (${b[0].toFixed(2)}–${b.at(-1).toFixed(2)})`};
const edit=(f,a,b)=>{const p=path.join(D,P+f),s=fs.readFileSync(p,'utf8');if(!s.includes(a))throw 1;fs.writeFileSync(p,s.replace(a,()=>b));const t=new Date(Date.now()-60000);fs.utimesSync(p,t,t)};
const red=/^\s*(✖|not ok)/m;const T='node_modules/typescript/bin/tsc';
for(let i=0;i<n;i++){
 fresh(B,D);const files=()=>fs.globSync('**/tests/*.test.ts',{cwd:D,exclude:f=>f==='node_modules'});const L='tmp/rm.jsonl';fs.rmSync(L,{force:true});await check(D,{ledger:L});
 await run([T,'--noEmit','-p','.','--incremental','--tsBuildInfoFile','/tmp/tsb-'+B]);await run([T,'--noEmit','-p','.','--incremental','--skipLibCheck','--tsBuildInfoFile','/tmp/tsc-'+B]);
 edit('src/coupon.ts','return code.trim()','return String(code).trim()');
 rec('tsc 原樣',(await run([T,'--noEmit','-p','.'])).s);rec('tsc skipLibCheck',(await run([T,'--noEmit','-p','.','--skipLibCheck'])).s);
 rec('tsc incremental 第二次',(await run([T,'--noEmit','-p','.','--incremental','--tsBuildInfoFile','/tmp/tsb-'+B])).s);
 rec('tsc incremental+skipLibCheck 第二次',(await run([T,'--noEmit','-p','.','--incremental','--skipLibCheck','--tsBuildInfoFile','/tmp/tsc-'+B])).s);
 rec('只跑全部測試',(await run(['--no-warnings','--test',...files()])).s);rec('只跑 build',(await run(['build.mjs'])).s);
 fs.copyFileSync(L,'tmp/rm2');rec('有開(整組)',(await check(D,{ledger:'tmp/rm2'})).secs);
 // 免費做法:三件並排、tsc 用 incremental+skipLibCheck
 fs.writeFileSync('/tmp/x','');await run([T,'--noEmit','-p','.','--incremental','--skipLibCheck','--tsBuildInfoFile','/tmp/tsc-'+B]);edit('src/coupon.ts','String(code).trim()','`${code}`.trim()');
 let t=performance.now();await Promise.all([run([T,'--noEmit','-p','.','--incremental','--skipLibCheck','--tsBuildInfoFile','/tmp/tsc-'+B]),run(['--no-warnings','--test',...files()]),run(['build.mjs'])]);rec('不裝外掛:三件並排+tsc 自己的快取',(performance.now()-t)/1000);
 fresh(B,D);edit('src/coupon.ts','cents < c.min','cents <= c.min');
 const q=await run([T,'--noEmit','-p','.']);const w=await run(['--no-warnings','--test',...files()],red);rec('紅:照順序跑,畫面第一次出現紅',q.s+w.f);rec('紅:照順序跑,停下',q.s+w.s);rec('紅:只跑全部測試,第一次出現紅',w.f);
 rec('紅:只跑那一個測試檔',(await run(['--no-warnings','--test',P+'tests/coupon.test.ts'],red)).f);
 fs.copyFileSync(L,'tmp/rm2');rec('紅:有開,第一次出現紅',(await check(D,{ledger:'tmp/rm2'})).first);
 if(i===0){const dir='./raw-'+B;fs.mkdirSync(dir,{recursive:true});fs.writeFileSync(dir+'/spec.txt',w.o);fs.writeFileSync(dir+'/dot.txt',(await run(['--no-warnings','--test','--test-reporter=dot',...files()])).o);fs.writeFileSync(dir+'/one-file.txt',(await run(['--no-warnings','--test',P+'tests/coupon.test.ts'])).o)}
}
for(const[k,v]of Object.entries(R))console.log(k,'|',med(v));
