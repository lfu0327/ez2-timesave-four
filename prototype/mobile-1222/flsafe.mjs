// nobody merges test files: free way (flutter test + dart analyze at once) vs plugin. node flsafe.mjs big 2
import fs from 'node:fs';import {execFileSync} from 'node:child_process';import {plug,exec,runTests,Proj} from './flsel.mjs';
const[S,n]=[process.argv[2],+process.argv[3]],D='/WORK/mob/wk/sf'+S,L=D+'.l',G={};
const E=[['什麼都沒改'],['改一行程式','lib/m0/coupon.dart','code.trim().toUpperCase()','code.trim().toUpperCase().substring(0 * #)'],['改大家共用的一行','lib/core/money.dart','final rest = abs % 100;','final rest = abs % 100 + 0 * #;'],['改畫面共用元件一行','lib/core/price_text.dart','mainAxisSize: MainAxisSize.min','spacing: 0.0 * #, mainAxisSize: MainAxisSize.min'],['只改翻譯','assets/lang/en.json','Only {n} left','Just {n} left #'],['改設定(版本號)','pubspec.yaml','version: 1.0.0','version: 1.0.#']];
const free=async()=>{const t=performance.now();const[r,a]=await Promise.all([runTests(D,new Proj(D).tests(),{merged:false}),exec(D,'dart',['analyze'])]);return{secs:(performance.now()-t)/1e3,ok:Object.values(r.res).every(Boolean)&&a.rc===0,ran:Object.keys(r.res).length}};
const pl=async l=>{const r=await plug(D,{ledger:l,merged:false});return{secs:r.secs,ok:Object.values(r.res).every(Boolean),ran:r.ran}};
const say=(c,w,r)=>{(G[c+'|'+w]??=[]).push(r.secs);console.log(c,w,r.secs.toFixed(2),r.ok?'':'紅?','跑',r.ran)};
const fresh=()=>{fs.rmSync(D,{recursive:true,force:true});execFileSync('cp',['-a','fl/'+S,D]);fs.rmSync(D+'/build',{recursive:true,force:true});fs.rmSync(process.env.HOME+'/.dartServer/.analysis-driver',{recursive:true,force:true})};let u=500;
for(let i=0;i<n;i++){const o=i%2?['外掛','不裝外掛']:['不裝外掛','外掛'];for(const w of o){fresh();if(w==='外掛')fs.rmSync(L,{force:true});say('第一次',w,w==='外掛'?await pl(L):await free())}
 for(const[c,f,a,b]of E)for(const w of o){const p=f&&D+'/'+f,s=f&&fs.readFileSync(p,'utf8');if(f)fs.writeFileSync(p,s.replace(a,()=>b.replaceAll('#',String(u++))));fs.copyFileSync(L,L+'2');say(c,w,w==='外掛'?await pl(L+'2'):await free());if(f)fs.writeFileSync(p,s)}}
for(const[k,v]of Object.entries(G)){v.sort((a,b)=>a-b);console.log('=',k,v[v.length>>1].toFixed(2),`(${v[0].toFixed(2)}–${v.at(-1).toFixed(2)}) n=${v.length}`)}
