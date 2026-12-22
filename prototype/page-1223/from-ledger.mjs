// A worked example for whoever writes the same in Rust (step 6); NOT product code.
// It turns what aib-timesave writes today (steps 1-4) into the page's one JSON.
//   node from-ledger.mjs <folder with rounds/*.jsonl> [folder of the knives' rounds] > page.json
// Three things only the program knows and this can only guess: whether a round is running (the lock),
// whether files changed since (the project itself), and `trust` (use Trust::of(history().shown)).
import fs from 'node:fs';import path from 'node:path';

const PLUGINS=[['grade','timesave-grade'],['precheck','timesave-precheck'],['shadow','timesave-shadow'],['hosts','timesave-hosts']];
const ENDED=['reused','bit','miss','wrong','norun','unsure'];
const ended=s=>ENDED.includes(s.state);
const fell=s=>['miss','wrong'].includes(s.state)||(s.state==='norun'&&s.why==='timed-out'); // trust.rs fell()
const PRECHECK_COULD_KNOW=['tool-not-installed'];                                           // a hang or a stop is not a thing ② missed

function read(dir){
 const at=path.join(dir,'rounds');if(!fs.existsSync(at))return[];
 return fs.readdirSync(at).filter(f=>/^\d{15}-\d+\.jsonl$/.test(f)).sort().map(f=>{
  const w={open:null,listed:[],items:new Map,every:[],start:new Map,marks:[],from:0,closed:false,saved:null,instead:null,asked:null,last:0,holes:0};
  for(const l of fs.readFileSync(path.join(at,f),'utf8').split('\n')){
   if(!l)continue;let o;try{o=JSON.parse(l)}catch{w.holes++;continue}
   const t=Date.parse(o.at);if(!Number.isFinite(t)||t>Date.now()+3e5){w.holes++;continue}
   w.last=Math.max(w.last,t);
   if(o.ev==='open'){w.open={...o,at:t};w.from=t}
   else if(o.ev==='list')w.listed.push(...o.items);
   else if(o.ev==='mark')w.marks.push(o.source);
   else if(o.ev==='go-on'){w.closed=false;w.from=t}          // may be days later: the pictures begin again here
   else if(o.ev==='close')w.closed=true;
   else if(['saved','instead','asked'].includes(o.ev))w[o.ev]=o;
   else if(o.ev==='state'){if(o.state==='run')w.start.set(o.id,t);const s={...o,at:t,start:w.start.get(o.id)??(o.seconds==null?t:t-o.seconds*1000)};w.items.set(o.id,s);w.every.push(s)}
  }
  return w}).filter(w=>w.open)}

const clock=t=>new Date(t).toLocaleTimeString('zh-TW',{hour:'2-digit',minute:'2-digit',hour12:false});
const secs=s=>s<60?`${+s.toFixed(1)} 秒`:`${Math.round(s/60)} 分`;
const name=w=>clock(w.open.at)+' 那一輪';
const taken=(w,p)=>w.asked?.plugins?.some(([n,word])=>n===p&&word==='taken')===true;
const saved=(w,p)=>w.saved?.plugins?.find(x=>x.name===p);
// it was at it when the round broke off: that one did not run (ledger.rs, `interrupted`)
const settle=(w,running)=>[...w.items.values()].map(s=>!running&&['base','run'].includes(s.state)?{...s,state:'norun',why:'interrupted'}:s);
const moved=w=>new Set(w.marks.filter(Boolean)).size>1;

/** "would save", never "saved": nothing is left out before step 5. */
function wouldSave(w,n,p){
 if(n==='grade'||!taken(w,p)||w.saved?.not_counted)return null;
 // test files run by themselves come on top of the command: only `instead` compares with what the project does alone
 const alone=[...w.items.values()].some(s=>s.one_file),x=alone?(n==='shadow'?w.instead?.saves:null):saved(w,p)?.saves;
 return x>=.05?`照做會省 ${secs(x)}`:null}

/** How often ③ was right, as trust.rs counts it: a wrong one always counts, a right one only in a whole round in which something had changed. */
function shadow(all){
 let right=0,wrong=0;
 for(const w of all){
  wrong+=w.every.filter(s=>ended(s)&&(s.would_same||s.guess?.same||s.guess?.by_record)&&fell(s)).length;
  if(!w.closed||w.saved?.not_counted||moved(w)||w.holes)continue;
  const said=[...w.items.values()].filter(s=>s.guess?.by_record);if(said.every(s=>s.state==='bit'))right+=said.length}
 return{checked:right+wrong,right}}

function now(w,knife,running){
 const it=settle(w,running),done=it.filter(ended),total=w.open.count,U=knife?'把':'項',left=total-done.length;
 let state=running?`正在跑第 ${Math.min(done.length+1,total)} ${U}`:left?(done.length?`停在第 ${done.length} ${U}，還有 ${left} ${U}沒跑`:'還沒開始'):'跑完';
 if(moved(w))state+='；跑的時候檔案變了，不算數';if(w.holes)state+=`；紀錄壞了 ${w.holes} 行`;
 return{name:knife?'刀':'平常檢查',host:'這台',state,running,done:done.length,total,ok:done.filter(s=>['bit','reused'].includes(s.state)).length,look:done.filter(s=>['miss','wrong','norun','unsure'].includes(s.state)).length}}

function result(s,knife){
 if(['bit','reused'].includes(s.state))return null;
 const w=s.state==='miss'?(knife?'沒抓到':'沒過'):{wrong:'紅了，但不是該紅的那一支',norun:s.why==='timed-out'?'太久，停掉了':'沒跑成',unsure:'不確定'}[s.state];
 const [file,line]=s.at_line?.[0]??[];return w+(file?`：${file}`+(line?` 第 ${line} 行`:''):'')}

function precheck(w,it,all){
 const on=taken(w,'timesave-precheck'),said=it.filter(s=>s.would_not_run),missed=on?it.filter(s=>s.state==='norun'&&!s.would_not_run&&PRECHECK_COULD_KNOW.includes(s.why)):[];
 const order=[...it].sort((a,b)=>a.start-b.start),need=t=>{const[k,...r]=t.split(' '),n=r.join(' ');return k.startsWith('text')?`${n} 裡要改的那段字不是剛好一處`:k==='path'?`沒有 ${n}（還沒安裝？）`:`沒有程式 ${n}`};
 const row=(s,title,caught,res,why,note)=>({title,caught,result:res,why,note,rows:[{host:'這台',place:String(order.indexOf(s)+1),of:String(w.open.count),before:s.start>=w.from?secs((s.start-w.from)/1000):null,cost:s.seconds==null?null:secs(s.seconds),kept:null}]});
 return{rounds_seen:all.length,ran:it.filter(s=>s.state!=='reused').length,waited_less:null,blocked:null,warned:on?said.length:null,missed:on?missed.length:null,blocked_saved:null,
  missed_wasted:missed.reduce((a,s)=>a+(s.seconds??0),0)||null,checked:said.length,right:said.filter(s=>s.state==='norun').length,stops:null,rounds:[],by_file:[],
  list:[...said.map(s=>row(s,`提醒：${s.label}`,true,s.state==='norun'?'真的沒跑成':s.state==='bit'?'說錯，它過了':result(s,false),need(s.would_not_run),'這一版只提醒，照樣跑')),
        ...missed.map(s=>row(s,`沒跑成：${s.label}`,false,'沒跑成',(s.last_lines??[]).join(' '),'開跑前沒有先說'))]}}

export function page(dir,knives,running=false){
 const T=read(dir),K=knives?read(knives):[],all=[...T,...K].sort((a,b)=>a.last-b.last);
 if(!all.length)return{v:1,kind:'timesave-page'};
 const r=all.at(-1),knife=K.includes(r),it=settle(r,running).filter(ended).sort((a,b)=>a.at-b.at),g=saved(r,'timesave-grade');
 const word=Object.fromEntries(r.asked?.plugins??[]),reuse=taken(r,'timesave-shadow');
 return{v:1,kind:'timesave-page',last_ms:r.last,unreachable:[],detail:null,
  plugins:PLUGINS.map(([n,p])=>({name:n,on:!['not-installed','off'].includes(word[p]??'not-installed'),say:wouldSave(r,n,p)})),
  totals:{estimated:null,unknown_rounds:all.filter(w=>!w.saved||w.saved.not_counted).length,steady_rounds:null},
  days:[],                                                    // nothing is really saved before step 5
  items:all.flatMap(w=>[...w.items.values()].filter(s=>ended(s)&&s.seconds!=null).map(s=>({label:s.label,round:name(w),plugin:'shadow',from_ms:s.start,to_ms:s.at,saved:null,spent:s.seconds,count:1}))),
  shadow:shadow(T),
  round:{name:name(r),kind:knife?'knife':'test',reuse:it.some(s=>s.state==='reused'),runs:it.map(s=>({label:s.label,secs:s.seconds??null,reused:s.state==='reused',can_reuse:reuse&&s.state==='bit'&&!!(s.would_same||s.guess?.same||s.guess?.by_record),result:result(s,knife)}))},
  hosts_round:{name:name(r),hosts:[{name:'這台',runs:it.filter(s=>s.at>=r.from).map(s=>({end_ms:s.at,secs:s.seconds??null}))}]},
  precheck:precheck(r,it,all),
  now:[[T,false],[K,true]].flatMap(([l,k])=>l.length?[now(l.at(-1),k,running&&l.at(-1)===r)]:[]),
  grade:{round:name(r),items:[],total:r.open.count,touched:null,ran_already:null,rest:null,always:null,must:null,not_here:null,idle:null,after:null,avg_hours:null,wrong:null,wrong_fixed:false,
   sooner:taken(r,'timesave-grade')&&!r.saved?.not_counted&&g?.saves>0?g.saves:null,sample:null},
  release:null,hosts:null,learn:null}}
if(process.argv[1]&&import.meta.url.endsWith(encodeURI(path.basename(process.argv[1]))))console.log(JSON.stringify(page(process.argv[2],process.argv[3]),null,1));
