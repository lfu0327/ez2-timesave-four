// first red when the broken test sits last in the list (m9), big app
import fs from 'node:fs';import {execFileSync} from 'node:child_process';import {plug,runTests,Proj} from './flsel.mjs';
const D='/WORK/mob/wk/fr',L=D+'.l';fs.rmSync(D,{recursive:true,force:true});fs.rmSync(L,{force:true});execFileSync('cp',['-a','fl/big',D]);await plug(D,{ledger:L,analyze:false});
const p=D+'/lib/m9/stock.dart',s=fs.readFileSync(p,'utf8');fs.writeFileSync(p,s.replace('i.stock < 5','i.stock <= 5'));const all=()=>new Proj(D).tests();const G={};
for(let i=0;i<3;i++){const q=[['一般做法',()=>runTests(D,all(),{merged:false})],['合成一支',()=>runTests(D,all())],['碰得到的先跑',()=>{fs.copyFileSync(L,L+'2');return plug(D,{ledger:L+'2',analyze:false,merged:false})}]];if(i%2)q.reverse();for(const[k,f]of q)(G[k]??=[]).push((await f()).first)}
for(const[k,v]of Object.entries(G)){v.sort((a,b)=>a-b);console.log(k,v.map(x=>x.toFixed(2)).join('、'))}
