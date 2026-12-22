import {check} from './ts4.mjs';import fs from 'node:fs';fs.rmSync('tmp/l.jsonl',{force:true});
for(const i of [1,2]){const r=await check('site',{ledger:'tmp/l.jsonl'});console.log(r.secs.toFixed(2),r.ran,r.reused);for(const[k,v]of Object.entries(r.res))console.log(' ',k,v.s,v.why,v.secs?.toFixed(2)??'',v.fail?JSON.stringify(v.fail):'')}
