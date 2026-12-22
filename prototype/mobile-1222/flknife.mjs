// throwaway. one-place mutations of the small Flutter app. node flknife.mjs gen | node flknife.mjs run 3
import fs from 'node:fs';import path from 'node:path';import {execFileSync} from 'node:child_process';import {runTests,Proj,sha,load} from './flsel.mjs';
const SRC='fl/small',W='/WORK/mob/wk/knf',PAR=2,KF='knives-fl.json';
const OPS=[[/ < /,' <= '],[/ <= /,' < '],[/ >= /,' > '],[/ > /,' >= '],[/ \+ /,' - '],[/ \* /,' + '],[/ == /,' != '],[/ != /,' == '],[/ && /,' || '],[/ ~\/ /,' * '],[/\? '(\S*)'/,"? 'zz'"],[/\b(\d{1,6})\b/,m=>String(+m+1)],[/'([a-z_]{2,})'/,m=>"'"+m.slice(1,-1)+"x'"],[/\.trim\(\)/,''],[/\.toLowerCase\(\)/,''],[/\.toUpperCase\(\)/,'']];
export function gen(){let s=7;const rnd=n=>{s=(s*1103515245+12345)&0x7fffffff;return(s>>8)%n};const out=[];
 for(const f of fs.globSync('lib/{core,m0}/*.dart',{cwd:SRC}).sort()){const t=f.replace('lib/','test/').replace('.dart','_test.dart');if(!fs.existsSync(SRC+'/'+t))continue;const src=fs.readFileSync(SRC+'/'+f,'utf8');const c=[];const L=src.split('\n');
  L.forEach((l,i)=>{if(/^\s*(import|class|\/\/)/.test(l))return;for(const[re,to]of OPS)for(const m of l.matchAll(new RegExp(re.source,'g'))){const rep=typeof to==='function'?to(m[0]):to;const nl=l.slice(0,m.index)+rep+l.slice(m.index+m[0].length);if(src.split(l).length===2)c.push({file:f,line:i+1,old:l,new:nl,test:t})}});
  for(let k=0;k<5&&c.length;k++)out.push(c.splice(rnd(c.length),1)[0])}
 return out.map((k,i)=>({id:'F'+String(i+1).padStart(2,'0'),...k}))}
const fresh=d=>{fs.rmSync(d,{recursive:true,force:true});execFileSync('cp',['-a',SRC,d])};
export async function round(tree,KN,{ledger}={}){const t0=performance.now();const old=load(ledger);const p=new Proj(tree);const res={},todo=[];const kt=new Map;
 for(const k of KN){const f=path.join(tree,k.test);if(!kt.has(f))kt.set(f,p.key(f));const b=kt.get(f);k.k=sha(b.key+JSON.stringify([k.file,k.old,k.new,k.test]));if(ledger&&!b.why.length&&old.get(k.k)==='1')res[k.id]={s:'BIT',re:1};else todo.push(k)}
 const base=new Map;let i=0,first=null;await Promise.all([...Array(Math.min(PAR,todo.length))].map(async(_,w)=>{const d=W+'-w'+w;fs.rmSync(d,{recursive:true,force:true});execFileSync('cp',['-a',tree,d]);
  while(i<todo.length){const k=todo[i++];const f=path.join(d,k.file),src=fs.readFileSync(f,'utf8');if(src.split(k.old).length!==2){res[k.id]={s:'NOT-RUN',why:'找到不是 1 次'};continue}
   if(!base.has(k.test))base.set(k.test,runTests(d,[path.join(d,k.test)],{merged:false}).then(r=>r.done===true));if(!await base.get(k.test)){res[k.id]={s:'NOT-RUN',why:'沒改就紅'};continue}
   const t=performance.now();fs.writeFileSync(f,src.replace(k.old,()=>k.new));const r=await runTests(d,[path.join(d,k.test)],{merged:false});fs.writeFileSync(f,src);
   const s=r.names.some(n=>n.startsWith('loading '))||r.done===null?'NOT-RUN':r.names.length?'BIT':'SURVIVED';if(s!=='BIT')first??=(performance.now()-t0)/1e3;res[k.id]={s,secs:(performance.now()-t)/1e3};if(ledger)fs.appendFileSync(ledger,k.k+(s==='BIT'?' 1':' 0')+'\n')}}));
 return{secs:(performance.now()-t0)/1e3,ran:todo.length,res,first}}
const edit=(d,f,a,b)=>{const s=fs.readFileSync(d+'/'+f,'utf8');if(!s.includes(a))throw Error(a);fs.writeFileSync(d+'/'+f,s.replace(a,()=>b))};
const ME=import.meta.filename===process.argv[1];
if(ME&&process.argv[2]==='gen'){const a=gen();const r=await round('/WORK/mob/'+SRC,a);const keep=a.filter(k=>r.res[k.id].s!=='NOT-RUN');console.log(a.length,'made',keep.length,'kept',keep.filter(k=>r.res[k.id].s==='BIT').length,'bit',r.secs);for(const k of a){delete k.k;if(r.res[k.id].s!=='BIT')console.log(k.id,r.res[k.id].s,k.file+':'+k.line,k.new.trim())}fs.writeFileSync(KF,JSON.stringify(keep,null,1));const s=keep.map(k=>r.res[k.id].secs).sort((x,y)=>x-y);console.log('per knife',s[0],s[s.length>>1],s.at(-1))}
if(ME&&process.argv[2]==='run'){const n=+process.argv[3],KN=JSON.parse(fs.readFileSync(KF)),R=[];const T=W+'-t',L=W+'.ledger';let wrong=0,cmp=0;
 const C=[['什麼都沒改',()=>{}],['改一支程式一行',d=>edit(d,'lib/m0/coupon.dart','final real = cut','// x\n  final real = cut')],['改大家共用的一行',d=>edit(d,'lib/core/money.dart','final b = StringBuffer();','final b = StringBuffer(\'\');')],['只改翻譯',d=>edit(d,'assets/lang/en.json','Only','Just')],['補一條測試後接著跑',d=>edit(d,'test/m0/shipping_test.dart','void main() {',"void main() {\n  test('just below', () => expect(shipping(0, 'JP'), 25000));")]];
 for(let i=0;i<n;i++){fs.rmSync(L,{force:true});fresh(T);const j=[['全部重跑',()=>round(T,KN)],['沿用',()=>round(T,KN,{ledger:L})]];if(i%2)j.reverse();for(const[m,f]of j){const r=await f();R.push(['第一輪',m,r.secs,r.ran]);console.log(...R.at(-1).map(x=>x.toFixed?.(2)??x))}
  for(const[c,e]of C){fresh(T);e(T);const l=L+'2';fs.copyFileSync(L,l);const o={};const q=[['全部重跑',()=>round(T,KN)],['沿用',()=>round(T,KN,{ledger:l})]];if(i%2)q.reverse();for(const[m,f]of q){o[m]=await f();R.push([c,m,o[m].secs,o[m].ran]);console.log(...R.at(-1).map(x=>x.toFixed?.(2)??x))}
   for(const k of KN){cmp++;if(o['全部重跑'].res[k.id].s!==o['沿用'].res[k.id].s){wrong++;console.log('★不同',k.id,o['全部重跑'].res[k.id],o['沿用'].res[k.id])}}}}
 fs.writeFileSync('out-fl-knives.json',JSON.stringify(R));console.log('比對',cmp,'不同',wrong);const G={};for(const[c,m,s]of R)(G[c+'|'+m]??=[]).push(s);for(const[k,v]of Object.entries(G)){v.sort((a,b)=>a-b);console.log(k,v[v.length>>1].toFixed(1),`(${v[0].toFixed(1)}–${v.at(-1).toFixed(1)})`)}}
