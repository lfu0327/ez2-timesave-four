// throwaway: records what a test really read. Only for measuring.
const fs=require('node:fs'),path=require('node:path'),mod=require('node:module'),cp=require('node:child_process'),net=require('node:net'),crypto=require('node:crypto'),wt=require('node:worker_threads'),os=require('node:os');
const out=process.env.TS_TRACE; if(out&&wt.isMainThread){
const root=fs.realpathSync(process.cwd());const F=new Set,D=new Set,M=new Set,E={},O=new Set,W=new Set;
const real={w:fs.writeFileSync,ex:fs.existsSync};
const P=p=>{try{if(p instanceof URL)p=require('node:url').fileURLToPath(p);if(Buffer.isBuffer(p))p=p.toString();if(typeof p!=='string')return null;p=path.resolve(p);for(const w of W)if(p===w||p.startsWith(w+path.sep))return null;return p}catch{return null}};
let inside=0;const user=()=>{const s=(new Error).stack.split('\n');for(let i=3;i<s.length;i++){if(s[i].includes('hook.cjs'))continue;return !/\(?node:/.test(s[i])}return false};
const note=(set,a)=>{const p=P(a);if(p)set.add(p)};
const wrap=(o,n,pre)=>{const f=o[n];if(typeof f!=='function')return;const g=function(...a){if(!inside)pre(a);return f.apply(this,a)};Object.assign(g,f);o[n]=g};
for(const o of [fs,fs.promises]){
 for(const n of ['readFileSync','readFile','createReadStream'])wrap(o,n,a=>note(real.ex(a[0] instanceof URL?a[0]:String(a[0]))?F:M,a[0]));
 for(const n of ['open','openSync'])wrap(o,n,a=>{const fl=a[1];if(fl===undefined||fl==='r'||fl===0)note(real.ex(a[0])?F:M,a[0]);else{const p=P(a[0]);if(p)W.add(p)}});
 for(const n of ['readdirSync','readdir','opendirSync','opendir'])wrap(o,n,a=>note(D,a[0]));
 for(const n of ['existsSync','accessSync','access','statSync','stat','lstatSync','lstat','realpathSync','realpath'])wrap(o,n,a=>{const p=P(a[0]);if(!p)return;if(!real.ex(p))M.add(p);else S.add(p)});
 for(const n of ['writeFileSync','writeFile','mkdirSync','mkdir','createWriteStream','appendFileSync','appendFile'])wrap(o,n,a=>{const p=P(a[0]);if(p)W.add(p)});
 for(const n of ['cpSync','cp','copyFileSync','copyFile','symlinkSync','symlink','renameSync','rename'])wrap(o,n,()=>O.add('copies or links files'));
}
const S=new Set;const mk=fs.mkdtempSync;fs.mkdtempSync=(...a)=>{const r=mk(...a);W.add(path.resolve(r));return r};
for(const n of ['spawn','spawnSync','exec','execSync','execFile','execFileSync','fork'])wrap(cp,n,a=>O.add('starts another program'));
const C=net.Socket.prototype.connect;net.Socket.prototype.connect=function(...a){let h=Array.isArray(a[0])?a[0][0]:a[0];const host=typeof h==='object'&&h?h.host:a[1];if(h&&h.path||!(host===undefined||/^(127\.|localhost$|::1$)/.test(String(host))))O.add('uses the network');return C.apply(this,a)};
for(const n of ['randomBytes','randomUUID','randomInt','getRandomValues'])wrap(crypto,n,()=>{if(user())O.add('uses random numbers')});
const mr=Math.random;Math.random=()=>{if(user())O.add('uses random numbers');return mr()};
const RD=Date;const ND=function(...a){if(!new.target){O.add('reads the clock');return RD()}if(a.length===0&&user())O.add('reads the clock');return Reflect.construct(RD,a,new.target===ND?RD:new.target)};ND.prototype=RD.prototype;ND.now=()=>{if(user())O.add('reads the clock');return RD.now()};ND.parse=RD.parse;ND.UTC=RD.UTC;globalThis.Date=ND;
const pn=performance.now.bind(performance);performance.now=()=>{if(user())O.add('reads the clock');return pn()};
for(const n of ['hostname','cpus','userInfo','networkInterfaces','freemem','loadavg','uptime','homedir'])wrap(os,n,()=>{if(user())O.add('reads this machine')});
const W0=wt.Worker;wt.Worker=class extends W0{constructor(...a){O.add('starts a worker');super(...a)}};
const env=process.env;process.env=new Proxy(env,{get(t,k){if(typeof k==='string'&&user())E[k]=t[k]??null;return t[k]},has(t,k){if(typeof k==='string'&&user())E[k]=t[k]??null;return k in t},ownKeys(t){if(user())O.add('reads every setting');return Reflect.ownKeys(t)},set(t,k,v){t[k]=v;return true},getOwnPropertyDescriptor(t,k){return Reflect.getOwnPropertyDescriptor(t,k)}});
const near=(s,c)=>{try{if(/^node:/.test(s)||mod.builtinModules.includes(s)){if(/sqlite|wasi/.test(s))O.add('uses a built-in that reads files by itself');return}
const from=c&&c.parentURL&&c.parentURL.startsWith('file:')?path.dirname(require('node:url').fileURLToPath(c.parentURL)):root;const miss=p=>{if(!real.ex(p))M.add(p)};
if(/^\.{1,2}(\/|$)|^\//.test(s)){const b=path.resolve(from,s);for(const e of ['','.js','.json','.node','/package.json','/index.js','/index.json','/index.node'])miss(b+e)}
else if(!/^file:/.test(s)){const name=s.startsWith('@')?s.split('/').slice(0,2).join('/'):s.split('/')[0];let d=from;for(;;){miss(path.join(d,'node_modules',name));if(d===root||d===path.dirname(d))break;d=path.dirname(d)}}}catch{}};
mod.registerHooks({resolve(s,c,n){near(s,c);try{return n(s,c)}catch(e){O.add('an import was not found');throw e}},load(u,c,n){if(u.startsWith('file:'))note(F,new URL(u));return n(u,c)}});
mod.syncBuiltinESMExports();
process.on('exit',()=>{inside=1;const rel=p=>{const r=path.relative(root,p);return r.startsWith('..')?p:r.split(path.sep).join('/')};
 real.w(out,JSON.stringify({files:[...F].map(rel),dirs:[...D].map(rel),miss:[...M].map(rel),stat:[...S].map(rel),env:E,opaque:[...O]}))});
}
