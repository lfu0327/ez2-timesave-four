import fs from 'node:fs';import vm from 'node:vm';
for(const f of ['fix','patched']){const s=fs.readFileSync(`out/${f}.html`,'utf8');for(const m of s.matchAll(/<script>([\s\S]*?)<\/script>/g))new vm.Script(m[1],{filename:f});console.log(f,'ok')}
