import fs from 'node:fs';import {execFileSync,spawnSync} from 'node:child_process';
const D='/WORK/mob/wk/kz',L='/WORK/mob/wk/kz.l';fs.rmSync(D,{recursive:true,force:true});fs.rmSync(L,{force:true});execFileSync('cp',['-a','kt/small',D]);
const g=(a,l)=>{const r=spawnSync('gradle',[...a,'--console=plain','-q','--configuration-cache','--continue'],{cwd:D,encoding:'utf8',env:{...process.env,AIB_LEDGER:l,AIB_SEL:'/WORK/mob/ktsel.mjs'}});return{rc:r.status,red:[...new Set([...(r.stdout+r.stderr).matchAll(/^(\w+Test) > .* FAILED/gm)].map(m=>m[1]))].sort().join()}};const P=()=>{fs.copyFileSync(L,L+'2');return g(['aibTest','-I','/WORK/mob/aib.init.gradle'],L+'2')};
fs.writeFileSync(L,'');g(['aibTest','-I','/WORK/mob/aib.init.gradle'],L);let re=0,tot=0,bad=0,red=0;
const nd=[['設定',"gradle.properties",s=>s.replace('1.0.0','1.0.9')],['翻譯','app/src/main/resources/lang/zh.properties',s=>s.replace('購物車','cart')],['翻譯壞','app/src/main/resources/lang/en.properties',s=>s.replace('buy=','byu=')]];
const KN=JSON.parse(fs.readFileSync('knives-kt.json')).map(k=>[k.id,k.file,s=>s.replace(k.old,()=>k.new)]).concat(nd);
for(const[id,f,h]of KN){const p=D+'/'+f,s=fs.readFileSync(p,'utf8');fs.writeFileSync(p,h(s));const a=P();const[x,y]=fs.readFileSync(D+'/app/build/aib/run.txt.n','utf8').split(' ');const z=g(['test','--rerun'],L);fs.writeFileSync(p,s);tot+=+y;re+=y-x;if(z.rc)red++;if(a.red!==z.red||(a.rc===0)!==(z.rc===0)){bad++;console.log('★',id,'外掛紅:',a.red,'真的紅:',z.red)}}
console.log(`改 ${KN.length} 次,其中 ${red} 次真的有紅;測試類別 ${tot} 次,沿用 ${re} 次,不同 ${bad}`);
