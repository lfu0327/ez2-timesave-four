// every mutation as "a change the user made": what the plugin says vs running every test file for real
import fs from 'node:fs';import path from 'node:path';import {execFileSync} from 'node:child_process';const {plug,runTests,Proj}=await import(process.argv[2]??'./flsel.mjs');
const D='/WORK/mob/wk/fz',L='/WORK/mob/wk/fz.l';fs.rmSync(D,{recursive:true,force:true});fs.rmSync(L,{force:true});execFileSync('cp',['-a','fl/small',D]);await plug(D,{ledger:L,analyze:false});
let re=0,tot=0,bad=0,red=0;const nd=[['改設定檔',()=>'pubspec.yaml',s=>s.replace('1.0.0','1.0.9')],['改翻譯:少一個字',()=>'assets/lang/zh.json',s=>s.replace('"cart": "購物車"','"cart": "cart"')],['翻譯檔壞掉',()=>'assets/lang/en.json',s=>s.replace('}','')]];
const KN=JSON.parse(fs.readFileSync('knives-fl.json')).map(k=>[k.id,()=>k.file,s=>s.replace(k.old,()=>k.new)]).concat(nd);
for(const[id,f,g]of KN){const p=D+'/'+f(),s=fs.readFileSync(p,'utf8');fs.writeFileSync(p,g(s));fs.copyFileSync(L,L+'2');const a=await plug(D,{ledger:L+'2',analyze:false});const z=await runTests(D,new Proj(D).tests(),{merged:false});fs.writeFileSync(p,s);
 const w=Object.keys(z.res).filter(k=>a.res[k]&&!z.res[k]);const fr=Object.keys(z.res).filter(k=>!a.res[k]&&z.res[k]);tot+=Object.keys(z.res).length;re+=a.reused;bad+=w.length;if(Object.values(z.res).some(x=>!x))red++;if(w.length||fr.length)console.log('★',id,'說過其實紅',w.map(x=>path.basename(x)),'說紅其實過',fr.map(x=>path.basename(x)))}
console.log(`改 ${KN.length} 次,其中 ${red} 次真的有紅;測試檔 ${tot} 次,沿用 ${re} 次,判錯 ${bad}`);
