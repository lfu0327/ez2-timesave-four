// places the safety review said the hook cannot see: is the old green wrongly reused?
import fs from 'node:fs';import path from 'node:path';import {run,testCmd,Tree,deps,verdict,TOOL} from './ts4.mjs';import {execFileSync} from 'node:child_process';
const D='tmp/holes';const H="import { test } from 'node:test';import assert from 'node:assert/strict';import * as fs from 'node:fs';\n";
const C={
 '讀內建資料庫 node:sqlite':[()=>execFileSync(process.execPath,['--no-warnings','-e',"const{DatabaseSync:D}=require('node:sqlite');const d=new D('a.db');d.exec('create table if not exists t(x);delete from t;insert into t values(1)')"],{cwd:D}),H+"import{DatabaseSync}from'node:sqlite';test('x',()=>{assert.equal(new DatabaseSync('a.db').prepare('select x from t').get().x,1)})",()=>execFileSync(process.execPath,['--no-warnings','-e',"const{DatabaseSync:D}=require('node:sqlite');new D('a.db').exec('update t set x=2')"],{cwd:D})],
 'process.loadEnvFile 讀 .env':[()=>w('.env','A_B=1'),H+"test('x',()=>{process.loadEnvFile('.env');assert.equal(process.env.A_B,'1')})",()=>w('.env','A_B=2')],
 '插隊的檔(require ./foo,後來多了 foo.js)':[()=>{w('foo/index.js','module.exports=1')},H+"import{createRequire}from'node:module';test('x',()=>{assert.equal(createRequire(import.meta.url)('../foo'),1)})",()=>w('foo.js','module.exports=2')],
 '近一層多了 node_modules':[()=>w('node_modules/zz/index.js','module.exports=1'),H+"import{createRequire}from'node:module';test('x',()=>{assert.equal(createRequire(import.meta.url)('zz'),1)})",()=>w('tests/node_modules/zz/index.js','module.exports=2')],
 '子程式讀的檔':[()=>w('d.txt','1'),H+"import{execFileSync}from'node:child_process';test('x',()=>{assert.equal(execFileSync('cat',['d.txt'])+'','1')})",()=>w('d.txt','2')],
 '看時鐘':[()=>{},H+"test('x',()=>{assert.ok(Date.now()>0)})",()=>{}],
 '改內容但保留檔案時間':[()=>w('d.txt','1'),H+"test('x',()=>{assert.equal(fs.readFileSync('d.txt','utf8'),'1')})",()=>{const t=fs.statSync(D+'/d.txt');w('d.txt','2');fs.utimesSync(D+'/d.txt',t.atime,t.mtime)}],
 '問過不存在的檔':[()=>{},H+"test('x',()=>{assert.equal(fs.existsSync('later'),false)})",()=>w('later','1')],
 '列資料夾':[()=>w('l/a','1'),H+"test('x',()=>{assert.equal(fs.readdirSync('l').length,1)})",()=>w('l/b','1')],
 '用連結讀檔':[()=>{w('r1','1');w('r2','2');try{fs.unlinkSync(D+'/lnk')}catch{};fs.symlinkSync('r1',D+'/lnk')},H+"test('x',()=>{assert.equal(fs.readFileSync('lnk','utf8'),'1')})",()=>{fs.unlinkSync(D+'/lnk');fs.symlinkSync('r2',D+'/lnk')}]};
const w=(p,x)=>{fs.mkdirSync(path.dirname(path.join(D,p)),{recursive:true});fs.writeFileSync(path.join(D,p),x)};
const out=[];for(const[n,[pre,src,chg]]of Object.entries(C)){fs.rmSync(D,{recursive:true,force:true});w('package.json','{"type":"module"}');w('foo/package.json','{}');w('node_modules/zz/package.json','{}');w('tests/node_modules/keep','');w('package-lock.json','{}');w('tsconfig.json','{}');pre();w('tests/a.test.js',src);const u={kind:'test',text:'t'};const r=await run(D,testCmd('tests/a.test.js'));const row={good:r.rc===0&&r.ev.length?1:0,tool:TOOL,text:'t',deps:r.trace&&deps(new Tree(D),r.trace)};
 if(!row.good){out.push([n,'第一次就沒過',r.out.slice(0,200)]);continue}chg();const v=verdict(new Tree(D),row,u,'deps');const z=await run(D,testCmd('tests/a.test.js'),{trace:false});out.push([n,v.ok?'沿用':'重跑',v.why,'真的跑:'+(z.rc===0?'過':'紅'),v.ok&&z.rc!==0?'★判錯':'對'])}
fs.writeFileSync('out-holes.json',JSON.stringify(out,null,1));for(const o of out)console.log(o.join(' | '));
