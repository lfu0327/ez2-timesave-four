// throwaway measuring prototype, not product code. JVM: read compiled classes, follow every name they mention.
// node ktsel.mjs <root> <module> <ledger> <out> <cpfile> ; writes "<test class> <key> <why>" for the ones to run
import fs from 'node:fs';import path from 'node:path';import {createHash} from 'node:crypto';
const sha=b=>createHash('sha256').update(b).digest('hex').slice(0,24);
// what a class may mention outside the project and still be judged; anything else => always run
const OK=[/^java\/lang\/(Object|String|StringBuilder|StringBuffer|CharSequence|Character|Number|Integer|Long|Short|Byte|Boolean|Double|Float|Void|Math|Enum|Record|Comparable|Iterable|Throwable|AutoCloseable|Override|Deprecated|FunctionalInterface|\w*Exception|\w*Error|invoke\/\w+(\$\w+)?|annotation\/\w+|runtime\/\w+)$/,
 /^java\/util\/(Collection|List|ArrayList|LinkedList|Map|Map\$Entry|HashMap|LinkedHashMap|TreeMap|Set|HashSet|LinkedHashSet|TreeSet|Iterator|ListIterator|Comparator|Collections|Arrays|Objects|NoSuchElementException|Optional|EnumMap|EnumSet|function\/\w+|regex\/\w+)$/,
 /^kotlin\/(?!io\/|random\/|system\/|time\/|concurrent\/|reflect\/full)/,/^kotlin\/io\/(CloseableKt|TextStreamsKt|ByteStreamsKt)$/,/^kotlinx\/coroutines\/(?!debug)/,/^org\/junit\/(Test|Assert|Before|After|BeforeClass|AfterClass|Rule|Ignore|FixMethodOrder|Assume)(\$\w+)?$/,/^org\/jetbrains\/annotations\//,/^java\/io\/(InputStream|Reader|InputStreamReader|BufferedReader|Closeable|Serializable|IOException)$/,/^\[/,/^java\/nio\/charset\/Charset$/];
if(process.env.AIB_SLOW)OK.push(/^java\/lang\/Thread$/);
const NEVER=/^kotlin\/collections\/CollectionsKt\.(shuffled|random)|\.shuffle|^java\/util\/Collections\.shuffle|^java\/lang\/Math\.random/;
const CLASS_OK=new Set(['getName','getSimpleName','hashCode','desiredAssertionStatus','isInstance','cast']),CLASS_RES=new Set(['getResourceAsStream','getResource']);
export function parse(b){let p=10;const n=b.readUInt16BE(8),c=[null];for(let i=1;i<n;i++){const t=b[p];if(t===1){const l=b.readUInt16BE(p+1);c[i]={t,s:b.toString('utf8',p+3,p+3+l)};p+=3+l}else if(t===7||t===8||t===16||t===19||t===20){c[i]={t,a:b.readUInt16BE(p+1)};p+=3}else if(t===15){p+=4}else if(t===5||t===6){p+=9;i++}else{c[i]={t,a:b.readUInt16BE(p+1),b:b.readUInt16BE(p+3)};p+=5}}
 const u=i=>c[i].s;const cls=[],ref=[],utf=[];for(const x of c){if(!x)continue;if(x.t===1)utf.push(x.s);if(x.t===7)cls.push(u(x.a));if(x.t===9||x.t===10||x.t===11)ref.push([u(c[x.a].a),u(c[x.b].a)])}return{cls,ref,utf}}
const walk=(d,o=[])=>{let e;try{e=fs.readdirSync(d,{withFileTypes:true})}catch{return o}for(const x of e){const p=path.join(d,x.name);x.isDirectory()?walk(p,o):o.push(p)}return o};
export function select(root,mod,cp){ // cp: runtime classpath, in order
 const own=new Map,res=[],jars=[];for(const e of cp){let ds=[e];if(e.startsWith(root)&&e.endsWith('.jar')){const m=path.dirname(path.dirname(path.dirname(e)));ds=[m+'/build/classes/kotlin/main',m+'/build/classes/java/main',m+'/build/resources/main']}else if(!e.startsWith(root)){jars.push(e);continue}
  for(const d of ds)for(const f of walk(d)){const r=path.relative(d,f);if(f.endsWith('.class')){const k=r.slice(0,-6);if(!own.has(k))own.set(k,f)}else if(!/\.kotlin_module$/.test(r))res.push(r+sha(fs.readFileSync(f)))}}
 const conf=walkConf(root).map(f=>path.relative(root,f)+sha(fs.readFileSync(f)));
 const TOOL=sha([process.env.JAVA_VER??'',process.env.TZ??'',process.env.LANG??'',process.env.LC_ALL??'',...jars.map(j=>j+fs.statSync(j).size),...conf].join('\n')),RES=sha(res.join('\n'));
 const memo=new Map;const info=k=>{if(memo.has(k))return memo.get(k);const b=fs.readFileSync(own.get(k));const x=parse(b);const dep=new Set,why=[];let r=false;
  for(const s of x.utf)for(const m of s.matchAll(/[\p{L}\w$]+(?:[\/.][\p{L}\w$]+)*/gu)){let q=m[0].replaceAll('.','/');if(own.has(q))dep.add(q);if(/^L./.test(q)&&own.has(q.slice(1)))dep.add(q.slice(1))}
  for(const c of x.cls)if(!own.has(c)&&c!=='java/lang/Class'&&c!=='java/lang/System'&&c!=='java/util/Locale'&&!OK.some(o=>o.test(c)))why.push(c);
  for(const[c,m]of x.ref){if(c==='java/lang/Class'){if(CLASS_RES.has(m))r=true;else if(!CLASS_OK.has(m))why.push(c+'.'+m)}else if(c==='java/lang/System'&&m!=='arraycopy')why.push(c+'.'+m);else if(c==='java/util/Locale'){if(!['ROOT','ENGLISH','US'].includes(m))why.push(c+'.'+m)}else if(NEVER.test(c+'.'+m))why.push(c+'.'+m)}
  const v={h:sha(b),dep,why,r,j:x.utf.some(u=>/junit\//.test(u))};memo.set(k,v);return v};
 const out=[];for(const[k,f]of own){if(!f.includes('/classes/kotlin/test/')&&!f.includes('/classes/java/test/'))continue;const self=parse(fs.readFileSync(f)).utf.some(u=>/^Lorg\/junit\//.test(u));if(k.includes('$')&&!self)continue;
  const seen=new Set,st=[k],why=[];let r=false,j=false;while(st.length){const x=st.pop();if(seen.has(x))continue;seen.add(x);const i=info(x);j||=i.j;why.push(...i.why.map(w=>x+' → '+w));r||=i.r;st.push(...i.dep)}
  if(!j)continue;out.push({cls:k.replaceAll('/','.'),key:sha([TOOL,k,r?RES:'-',...[...seen].sort().map(x=>x+info(x).h)].join('\n')),why,n:seen.size})}
 return out.sort((a,b)=>a.cls<b.cls?-1:1)}
function walkConf(root){const o=[];const w=(d,n)=>{for(const e of fs.readdirSync(d,{withFileTypes:true})){if(['build','.gradle','src','.git','.kotlin'].includes(e.name))continue;const p=path.join(d,e.name);if(e.isDirectory())n&&w(p,n-1);else o.push(p)}};w(root,3);return o.sort()}
export const load=l=>{try{return new Set(fs.readFileSync(l,'utf8').split('\n').filter(x=>x.endsWith(' 1')).map(x=>x.split(' ')[0]))}catch{return new Set}};
if(import.meta.filename===process.argv[1]){const[,,root,mod,ledger,out,cpf]=process.argv;const s=select(root,mod,fs.readFileSync(cpf,'utf8').split('\n').filter(Boolean));const old=load(ledger);const run=s.filter(x=>x.why.length||!old.has(x.key));fs.writeFileSync(out,run.map(x=>x.cls+' '+(x.why.length?'?':x.key)+' '+(x.why[0]??'')).join('\n'));fs.writeFileSync(out+'.skip',s.filter(x=>!run.includes(x)).map(x=>x.cls).join('\n'));fs.writeFileSync(out+'.n',`${run.length} ${s.length}`)}
