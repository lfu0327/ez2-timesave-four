// throwaway measuring prototype, not product code
import fs from 'node:fs';import path from 'node:path';import {spawn} from 'node:child_process';import {createHash} from 'node:crypto';
const HERE=import.meta.dirname;const sha=b=>createHash('sha256').update(b).digest('hex').slice(0,24);
export const TOOL=sha([process.version,process.platform,process.arch,fs.readFileSync(HERE+'/hook.cjs'),process.env.NODE_OPTIONS??'',process.env.TZ??'',process.env.LANG??''].join('|'));
const GLOBAL=['package.json','package-lock.json','tsconfig.json'];
export class Tree{constructor(root){this.root=root;this.h=new Map;this.real=fs.realpathSync(root)}
 abs(p){return path.isAbsolute(p)?p:path.join(this.root,p)}
 file(p){if(!this.h.has('f'+p)){let v;try{v=sha(fs.readFileSync(this.abs(p)))}catch{v='-'}this.h.set('f'+p,v)}return this.h.get('f'+p)}
 dir(p){if(!this.h.has('d'+p)){let v;try{v=sha(fs.readdirSync(this.abs(p)).sort().join('\0'))}catch{v='-'}this.h.set('d'+p,v)}return this.h.get('d'+p)}
 has(p){return fs.existsSync(this.abs(p))}
 all(){const o=[];const w=d=>{for(const e of fs.readdirSync(path.join(this.root,d),{withFileTypes:true})){if(['node_modules','dist','.git','.ts4'].includes(e.name))continue;const r=d?d+'/'+e.name:e.name;e.isDirectory()?w(r):o.push(r)}};w('');return o.sort()}
 whole(){return sha(this.all().map(f=>f+this.file(f)).join('\n'))}}
export const deps=(tree,t)=>({files:Object.fromEntries([...new Set([...t.files,...t.stat,...GLOBAL])].filter(f=>{try{return !fs.statSync(tree.abs(f)).isDirectory()}catch{return true}}).map(f=>[f,tree.file(f)])),dirs:Object.fromEntries(t.dirs.map(d=>[d,tree.dir(d)])),miss:t.miss,env:Object.fromEntries(Object.entries(t.env).map(([k,v])=>[k,sha(String(v))])),opaque:t.opaque});
export function verdict(tree,row,unit,mode){ // can the old result stand?
 if(!row)return{ok:0,why:'沒有跑過'};if(!row.good)return{ok:0,why:'上次不是好結果',failed:1};
 if(row.tool!==TOOL)return{ok:0,why:'工具或版本換了'};if(row.text!==unit.text)return{ok:0,why:unit.kind==='knife'?'刀的字改過':'檢查的指令改過'};
 if(mode==='tree')return row.whole===tree.whole()?{ok:1,why:'整個專案一個字都沒變'}:{ok:0,why:'專案有改(現行規則:有改就全部重跑)'};
 const d=row.deps;if(!d)return{ok:0,why:'不知道它讀了什麼'};if(d.opaque.length)return{ok:0,why:'判不了:'+d.opaque.join('、')};
 for(const[f,h]of Object.entries(d.files))if(tree.file(f)!==h)return{ok:0,why:`${f} 變了`};
 for(const[f,h]of Object.entries(d.dirs))if(tree.dir(f)!==h)return{ok:0,why:`${f}/ 多了或少了檔`};
 for(const f of d.miss)if(tree.has(f))return{ok:0,why:`多了 ${f}`};
 for(const[k,h]of Object.entries(d.env))if(sha(String(process.env[k]??null))!==h)return{ok:0,why:`設定 ${k} 變了`};
 return{ok:1,why:`它讀過的 ${Object.keys(d.files).length} 個檔都沒變`}}
let seq=0;
export function run(cwd,cmd,{trace=true,timeout=60000}={}){return new Promise(res=>{const tf=path.join(HERE,'tmp',`t${process.pid}-${seq++}.json`);const env={...process.env};if(trace)env.TS_TRACE=tf;const t0=performance.now();let out='';const c=spawn(cmd[0],cmd.slice(1),{cwd,env,stdio:['ignore','pipe','pipe']});let to=false;const k=setTimeout(()=>{to=true;c.kill('SIGKILL')},timeout);c.stdout.on('data',d=>out+=d);c.stderr.on('data',d=>out+=d);c.on('close',rc=>{clearTimeout(k);let t=null;if(trace)try{t=JSON.parse(fs.readFileSync(tf,'utf8'));fs.unlinkSync(tf)}catch{}const ev=out.split('\n').filter(l=>l.startsWith('@@')).map(l=>JSON.parse(l.slice(2)));res({rc,to,out,trace:t,ev,secs:(performance.now()-t0)/1000})})})}
export const testCmd=f=>[process.execPath,'--no-warnings','--require',HERE+'/hook.cjs','--test-reporter',HERE+'/rep.mjs',f];
const add=(a,b)=>a&&b?{files:[...a.files,...b.files],dirs:[...a.dirs,...b.dirs],miss:[...a.miss,...b.miss],stat:[...a.stat,...b.stat],env:{...a.env,...b.env},opaque:[...new Set([...a.opaque,...b.opaque])]}:null;
export function units(root){const tr=new Tree(root);const all=tr.all();const u=[];
 u.push({id:'型別檢查',kind:'tool',cmd:[process.execPath,'node_modules/typescript/bin/tsc','--noEmit','-p','.','--incremental','--skipLibCheck','--tsBuildInfoFile',process.env.TSB],decl:all.filter(f=>/(^|\/)(src|tests)\/.*\.ts$/.test(f)),dd:[]});
 u.push({id:'打包',kind:'tool',cmd:[process.execPath,'build.mjs'],decl:all.filter(f=>/(^|\/)(src|public)\//.test(f)).concat('build.mjs'),dd:[]});
 for(const f of all.filter(f=>/(^|\/)tests\/.*\.test\.ts$/.test(f)))u.push({id:f,kind:'test',cmd:testCmd(f)});
 for(const x of u)x.text=sha([...x.cmd,...(x.decl??[])].join('\0'));return u}
const load=l=>{const m=new Map;if(l&&fs.existsSync(l))for(const s of fs.readFileSync(l,'utf8').split('\n'))if(s)try{const r=JSON.parse(s);m.set(r.id,r)}catch{}return m};
async function pool(n,jobs,f){let i=0;await Promise.all(Array.from({length:n},async(_, w)=>{while(i<jobs.length){const j=jobs[i++];await f(j,w)}}))}
export async function check(root,{ledger,mode='deps',par=3,events}={}){const t0=performance.now();const tree=new Tree(root);const old=load(ledger);const say=(id,state,x={})=>events?.({t:+((performance.now()-t0)/1000).toFixed(3),id,state,...x});const res={};const todo=[];
 for(const u of units(root)){const v=mode==='off'?{ok:0,why:'每次全部跑'}:verdict(tree,old.get(u.id),u,mode);if(v.ok&&!globalThis.ORDER){res[u.id]={s:'沿用',good:1,why:v.why};say(u.id,'沿用',{why:v.why})}else{todo.push({u,v,r:v.failed?0:v.ok?3:old.has(u.id)?1:2});say(u.id,'等待',{why:v.why})}}
 todo.sort((a,b)=>a.r-b.r||(b.u.kind==='tool')-(a.u.kind==='tool'));let first=null;
 await pool(par,todo,async({u,v})=>{const w0=Date.now();say(u.id,'跑中');const r=await run(root,u.cmd,{trace:u.kind==='test',timeout:10000});const good=r.rc===0&&(u.kind!=='test'||r.ev.length>0)?1:0;const fail=r.ev.find(e=>!e.ok)??(good?null:{msg:r.out.split('\n').find(Boolean)});
  const T2=new Tree(root);let d=null;if(u.kind==='test'&&r.trace)d=deps(T2,r.trace);if(u.kind==='tool')d={files:Object.fromEntries([...u.decl,...GLOBAL].map(f=>[f,T2.file(f)])),dirs:Object.fromEntries(u.dd.map(x=>[x,T2.dir(x)])),miss:[],env:{},opaque:[]};
  if(d)for(const f of Object.keys(d.files))try{if(fs.statSync(T2.abs(f)).mtimeMs>=w0)d.opaque.push('跑的時候檔案被改')}catch{}
  const row={id:u.id,text:u.text,tool:TOOL,good,secs:+r.secs.toFixed(3),deps:d,at:Date.now()};if(ledger)fs.appendFileSync(ledger,JSON.stringify(row)+'\n');res[u.id]={s:good?'過':'紅',good,why:v.why,secs:r.secs,fail};if(!good&&first===null)first=(performance.now()-t0)/1000;say(u.id,good?'過':'紅',fail?{fail}:{})});
 return{secs:(performance.now()-t0)/1000,first,res,ran:todo.length,reused:Object.keys(res).length-todo.length}}
// knives
export function fresh(root,dst){fs.rmSync(dst,{recursive:true,force:true});fs.mkdirSync(dst,{recursive:true});for(const e of fs.readdirSync(root))if(!['node_modules','dist','.ts4'].includes(e))fs.cpSync(path.join(root,e),path.join(dst,e),{recursive:true,preserveTimestamps:true});fs.symlinkSync(path.resolve(root,'node_modules'),path.join(dst,'node_modules'))}
export async function knives(root,list,{ledger,mode='deps',par=3,events,stopAfter}={}){const t0=performance.now();const tree=new Tree(root);const old=load(ledger);const whole=tree.whole();const say=(id,state,x={})=>events?.({t:+((performance.now()-t0)/1000).toFixed(3),id,state,...x});const res={};const todo=[];
 for(const k of list){const u={kind:'knife',text:sha(JSON.stringify([k.file,k.old,k.new,k.test,k.expect]))};const v=mode==='off'?{ok:0,why:'每次全部跑'}:verdict(tree,old.get(k.id),u,mode);if(v.ok){res[k.id]={s:'BIT',reused:1,why:v.why};say(k.id,'沿用',{why:v.why})}else{todo.push({k,u,v,r:v.failed?0:old.has(k.id)?1:2});say(k.id,'等待',{why:v.why})}}
 todo.sort((a,b)=>a.r-b.r||a.k.test.localeCompare(b.k.test));let first=null,done=0;const base=new Map;const dirs=[];for(let i=0;i<Math.min(par,todo.length);i++){dirs[i]=path.join(HERE,'tmp',`w${process.pid}-${i}`);fresh(root,dirs[i])}
 await pool(Math.min(par,todo.length),todo,async({k,u,v},w)=>{const cwd=dirs[w];say(k.id,'跑中');const t1=performance.now();
  const bkey=k.test;if(!base.has(bkey))base.set(bkey,run(cwd,testCmd(k.test),{trace:mode==='deps'}));const b=await base.get(bkey);
  let s,cause=null,fail=null,tr=null;const src=fs.readFileSync(path.join(cwd,k.file),'utf8');const n=src.split(k.old).length-1;
  if(b.rc!==0||!b.ev.length){s='NOT-RUN';cause='沒改之前就是紅的:先看程式或測試';fail=b.ev.find(e=>!e.ok)}
  else if(n!==1){s='NOT-RUN';cause=`刀過期:要改的字找到 ${n} 次`;fail={file:k.file}}
  else{fs.writeFileSync(path.join(cwd,k.file),src.replace(k.old,()=>k.new));const r=await run(cwd,testCmd(k.test),{timeout:6000,trace:mode==='deps'});fs.writeFileSync(path.join(cwd,k.file),src);tr=add(b.trace,r.trace);const red=r.ev.filter(e=>!e.ok);fail=red.find(e=>e.n===k.expect)??red[0]??null;
   if(r.to){s='NOT-RUN';cause='逾時'}else if(r.rc===0&&r.ev.length){s='SURVIVED';cause='測試沒抓到:補測試,或程式少一道檢查';fail={file:k.file,line:src.slice(0,src.indexOf(k.old)).split('\n').length,n:k.expect,expected:'測試要變紅',actual:'測試還是綠的'}}
   else if(red.some(e=>e.n===k.expect))s='BIT';else if(red.length){s='WRONG-RED';cause='紅在別條'}else{s='NOT-FALLEN';cause='刀壞了:改完跑不起來'}}
  const T=tree;const row={id:k.id,text:u.text,tool:TOOL,whole,good:s==='BIT'?1:0,s,secs:+((performance.now()-t1)/1000).toFixed(3),deps:tr?deps(T,tr):null,fail,cause,at:Date.now()};if(ledger)fs.appendFileSync(ledger,JSON.stringify(row)+'\n');res[k.id]={s,why:v.why,secs:row.secs,fail,cause};if(s!=='BIT'&&first===null)first=(performance.now()-t0)/1000;say(k.id,s,{fail,cause});if(stopAfter&&++done>=stopAfter)process.exit(9)});
 for(const d of dirs)fs.rmSync(d,{recursive:true,force:true});return{secs:(performance.now()-t0)/1000,first,res,ran:todo.length,reused:list.length-todo.length}}
