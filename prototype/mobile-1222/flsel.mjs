// throwaway measuring prototype, not product code. Flutter: which test files can this change reach?
import fs from 'node:fs';import path from 'node:path';import {createHash} from 'node:crypto';import {spawn} from 'node:child_process';
export const sha=b=>createHash('sha256').update(b).digest('hex').slice(0,24);
export const SDK='/WORK/fl/flutter';export const env={...process.env,FLUTTER_SUPPRESS_ANALYTICS:'true',PATH:SDK+'/bin:'+process.env.PATH,CI:''};
const TOOL=sha([fs.readFileSync(SDK+'/bin/cache/flutter.version.json'),process.platform,process.arch,process.env.TZ??'',process.env.LANG??'',process.env.LC_ALL??''].join('|'));
// outside code a test may touch and still be judged. anything else => always run
const OKLIB=/^(dart:(core|async|collection|convert|math|typed_data|ui)|package:(flutter|flutter_test)\/)/;
// words that make a result depend on time, chance or the machine
const WORDS=/\b(DateTime|Stopwatch|Random|Timer\.run|Platform|MethodChannel|EventChannel|BasicMessageChannel|SystemChannels|fromEnvironment|hasEnvironment|noSuchMethod|TimeOfDay|Isolate|compute|NetworkImage|matchesGoldenFile|shuffle)\b/;
// reads the import/export/part lines at the top the way the language does: nested comments, r'', '''x''', 'a' 'b'
export function heads(s){let i=0;const uris=[];const ws=()=>{for(;;){const c=s[i];if(c===undefined)return;if(/[\s\uFEFF]/.test(c)){i++;continue}if(s.startsWith('//',i)||(i===0&&s.startsWith('#!'))){const e=s.indexOf('\n',i);i=e<0?s.length:e;continue}if(s.startsWith('/*',i)){let d=1;i+=2;while(d&&i<s.length){if(s.startsWith('/*',i)){d++;i+=2}else if(s.startsWith('*/',i)){d--;i+=2}else i++}continue}return}};
 const str=()=>{let raw=false,k=i;if(s[k]==='r'){raw=true;k++}const q=s[k];if(q!=="'"&&q!=='"')return null;const t=s.startsWith(q+q+q,k)?q+q+q:q;k+=t.length;let o='';while(!s.startsWith(t,k)){if(k>=s.length)return{bad:1};if(!raw&&(s[k]==='\\'||s[k]==='$'))return{bad:1};o+=s[k++]}i=k+t.length;return{o}};
 for(;;){ws();if(s[i]==='@'){const m=/^@[\w.]+(\([^()]*\))?/.exec(s.slice(i));if(!m)return{uris,odd:'註記'};i+=m[0].length;continue}
  const m=/^(import|export|part|library|augment)\b/.exec(s.slice(i,i+10));if(!m)return{uris};i+=m[1].length;ws();if(m[1]==='augment')return{uris,odd:'augment'};
  if(m[1]==='part'&&/^of\b/.test(s.slice(i,i+3))){i+=2;ws()}
  let cur=null;for(;;){ws();if(i>=s.length)return{uris,odd:'沒有結尾'};if(s[i]===';'){i++;if(cur!==null)uris.push(cur);break}const t=(s[i]==="'"||s[i]==='"'||(s[i]==='r'&&/['"]/.test(s[i+1]??'')))?str():null;if(t){if(t.bad)return{uris,odd:'字串'};cur=(cur??'')+t.o;continue}if(cur!==null){uris.push(cur);cur=null}if(/[\w.,()=]/.test(s[i])){i++;continue}return{uris,odd:'符號 '+s[i]}}}}
const SKIP=new Set(['build','.dart_tool','.git','.idea']);
export class Proj{constructor(root){this.root=root;this.h=new Map;this.t=new Map;this.pk=new Map;
  const pc=path.join(root,'.dart_tool/package_config.json');const j=JSON.parse(fs.readFileSync(pc,'utf8'));for(const p of j.packages){const r=path.resolve(path.dirname(pc),p.rootUri.startsWith('file:')?new URL(p.rootUri).pathname:p.rootUri);this.pk.set(p.name,{root:r,lib:path.join(r,p.packageUri??'lib/'),local:!r.startsWith(SDK)&&!r.includes('/.pub-cache/')})}}
 text(f){if(!this.t.has(f)){let v=null;try{v=fs.readFileSync(f,'utf8')}catch{}this.t.set(f,v)}return this.t.get(f)}
 all(){if(this._a)return this._a;const o=[];const w=d=>{for(const e of fs.readdirSync(d,{withFileTypes:true})){if(SKIP.has(e.name)||e.name.startsWith('zz_aib'))continue;const p=path.join(d,e.name);e.isDirectory()?w(p):o.push(p)}};w(this.root);return this._a=o.sort()}
 others(){ // every file that is not Dart code, plus every flutter_test_config.dart
  return this._o??=sha([...this.all().filter(f=>!f.endsWith('.dart')||f.endsWith('flutter_test_config.dart')).map(f=>f+sha(fs.readFileSync(f))),fs.readFileSync(path.join(this.root,'.dart_tool/package_config.json'))].join('\n'))}
 closure(f){const seen=new Map,why=[];const st=[f];while(st.length){const x=st.pop();if(seen.has(x))continue;const s=this.text(x);seen.set(x,s===null?'-':sha(s));if(s===null)continue;
   const m=WORDS.exec(s);if(m)why.push(path.relative(this.root,x)+' 用到 '+m[1]); // comments and strings count too: better one run too many
   const h=heads(s);if(h.odd)why.push(path.relative(this.root,x)+' 看不懂開頭:'+h.odd);
   for(const v of h.uris){if(v==='')continue;
     if(v.startsWith('dart:')||v.startsWith('package:')){const n=/^package:([^/]+)\/(.*)/.exec(v);const p=n&&this.pk.get(n[1]);if(p?.local){st.push(path.join(p.lib,n[2]));continue}if(!OKLIB.test(v))why.push(path.relative(this.root,x)+' 引用 '+v)}
     else st.push(path.resolve(path.dirname(x),v))}}
  return{seen,why}}
 tests(){return this.all().filter(f=>f.startsWith(path.join(this.root,'test')+'/')&&f.endsWith('_test.dart'))}
 key(f){const c=this.closure(f);return{why:c.why,n:c.seen.size,key:sha([TOOL,this.others(),...[...c.seen].map(([a,b])=>path.relative(this.root,a)+b).sort()].join('\n'))}}
 dartKey(){return sha([TOOL,this.others(),...this.all().filter(f=>f.endsWith('.dart')).map(f=>f+sha(this.text(f)))].join('\n'))}}
export const load=l=>{const m=new Map;if(!l)return m;try{for(const s of fs.readFileSync(l,'utf8').split('\n'))if(s){const[k,v]=s.split(' ');m.set(k,v)}}catch{}return m};
export const exec=(cwd,cmd,args,on)=>new Promise(r=>{const c=spawn(cmd,args,{cwd,env,stdio:['ignore','pipe','pipe']});let o='';c.stdout.on('data',d=>{o+=d;on?.(String(d))});c.stderr.on('data',d=>o+=d);c.on('close',rc=>r({rc,out:o}))});
// run files; merged = one entry file. returns {file:good}, first red
export async function runTests(root,files,{merged=true,extra=[]}={}){const t0=performance.now();const res=Object.fromEntries(files.map(f=>[f,{n:0,bad:0}]));let first=null,entry=null,args;
 const rel=files.map(f=>path.relative(root,f));if(merged&&files.length>1){entry=path.join(root,'test/zz_aib_all_test.dart');fs.writeFileSync(entry,"import 'package:flutter_test/flutter_test.dart';\n"+rel.map((x,i)=>`import '${x.slice(5)}' as t${i};`).join('\n')+'\nvoid main() {\n'+rel.map((x,i)=>`  group('${x}::', t${i}.main);`).join('\n')+'\n}\n');args=['test/zz_aib_all_test.dart']}else args=rel;
 const suite=new Map,test=new Map;let buf='',done=null;const names=[];
 const {rc,out}=await exec(root,'flutter',['test','--no-pub','--reporter','json',...extra,...args],d=>{buf+=d;const L=buf.split('\n');buf=L.pop();for(const l of L){let e;try{e=JSON.parse(l)}catch{continue}if(Array.isArray(e))continue;
  if(e.type==='suite')suite.set(e.suite.id,path.resolve(root,e.suite.path));if(e.type==='testStart'){test.set(e.test.id,e.test)}
  if(e.type==='testDone'){const t=test.get(e.testID);if(!t)continue;const g=/^(test\/.*?_test\.dart)::/.exec(t.name);const f=entry?(g&&path.join(root,g[1])):suite.get(t.suiteID);if(e.result!=='success'){first??=(performance.now()-t0)/1000;names.push(t.name);if(f&&res[f])res[f].bad++;else for(const k in res)res[k].bad++}else if(!e.hidden&&f&&res[f]&&!e.skipped)res[f].n++}
  if(e.type==='done')done=e.success}});
 if(entry)fs.rmSync(entry,{force:true});return{rc,done,first,names,out,res:Object.fromEntries(Object.entries(res).map(([k,v])=>[k,done!==null&&v.n>0&&v.bad===0&&(rc===0||rc===1)])),secs:(performance.now()-t0)/1000}}
export async function plug(root,{ledger,merged=true,analyze=true}={}){const t0=performance.now();const p=new Proj(root),old=load(ledger);const todo=[],keys={},why={};let reused=0;const res={};
 for(const f of p.tests()){const k=p.key(f);keys[f]=k.key;if(!k.why.length&&old.get(k.key)==='1'){reused++;res[f]=true}else{todo.push(f);why[f]=k.why}}
 const sel=(performance.now()-t0)/1000;const ak=p.dartKey();const jobs=[];let ana=old.get('A'+ak)==='1'?'沿用':null;const lines=[];
 if(analyze&&!ana)jobs.push(exec(root,'dart',['analyze','--no-fatal-warnings']).then(r=>{ana=r.rc;if(r.rc===0)lines.push('A'+ak+' 1')}));let r=null;if(todo.length)jobs.push(runTests(root,todo,{merged}).then(x=>r=x));await Promise.all(jobs);
 if(r)for(const f of todo){res[f]=r.res[f];if(r.res[f]&&!why[f].length)lines.push(keys[f]+' 1')}
 if(ledger&&lines.length)fs.appendFileSync(ledger,lines.join('\n')+'\n');return{secs:(performance.now()-t0)/1000,sel,ran:todo.length,reused,res,why,first:r?.first==null?null:r.first+sel,ana}}
