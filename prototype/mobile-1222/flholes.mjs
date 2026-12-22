// trick questions: is an old green wrongly reused? node flholes.mjs [selector file]
import fs from 'node:fs';import path from 'node:path';import {execFileSync} from 'node:child_process';
const {plug,runTests,Proj,env}=await import(process.argv[2]??'./flsel.mjs');const B='/WORK/mob/wk/fh',D=B+'/app',L=B+'/l';
const w=(p,x)=>{const f=path.join(D,p);fs.mkdirSync(path.dirname(f),{recursive:true});fs.writeFileSync(f,x)};const H="import 'package:flutter_test/flutter_test.dart';\n";
const T=(imp,body)=>w('test/a_test.dart',H+imp+`\nvoid main() {\n${body}\n}\n`);const V=`test('x', () => expect(v, 1));`;
const C={
 '測試讀專案裡的檔(dart:io)':[()=>{w('d.txt','1');T("import 'dart:io';","test('x', () => expect(File('d.txt').readAsStringSync(), '1'));")},()=>w('d.txt','2')],
 '畫面資源改了(assets)':[()=>{w('assets/lang/a.json','1');T("import 'package:flutter/services.dart';","TestWidgetsFlutterBinding.ensureInitialized();\ntest('x', () async => expect(await rootBundle.loadString('assets/lang/a.json'), '1'));")},()=>w('assets/lang/a.json','2')],
 '同一台另一個資料夾的套件(path)':[()=>{w('../dep/pubspec.yaml','name: dep\nenvironment:\n  sdk: ^3.9.0\n');w('../dep/lib/dep.dart','const v = 1;');w('pubspec.yaml',fs.readFileSync(D+'/pubspec.yaml','utf8').replace('dev_dependencies:','  dep:\n    path: ../dep\ndev_dependencies:'));execFileSync('flutter',['pub','get'],{cwd:D,env,stdio:'ignore'});T("import 'package:dep/dep.dart';",V)},()=>w('../dep/lib/dep.dart','const v = 2;')],
 'part 拆開的檔':[()=>{w('lib/a.dart',"part 'b.dart';");w('lib/b.dart',"part of 'a.dart';\nconst v = 1;");T("import 'package:shop/a.dart';",V)},()=>w('lib/b.dart',"part of 'a.dart';\nconst v = 2;")],
 '轉手匯出(export 兩層)':[()=>{w('lib/a.dart',"export 'b.dart';");w('lib/b.dart',"export 'c.dart' show v;");w('lib/c.dart','const v = 1;');T("import 'package:shop/a.dart';",V)},()=>w('lib/c.dart','const v = 2;')],
 '看平台選檔(條件引用)':[()=>{w('lib/a.dart',"export 's.dart' if (dart.library.io) 'i.dart';");w('lib/s.dart','const v = 0;');w('lib/i.dart','const v = 1;');T("import 'package:shop/a.dart';",V)},()=>w('lib/i.dart','const v = 2;')],
 '後來多了 flutter_test_config.dart':[()=>T('',"test('x', () => expect(debugDefaultTargetPlatformOverride, null));".replace('debugDefault',"debugDefault"))||w('test/a_test.dart',H+"import 'package:flutter/foundation.dart';\nvoid main() {\n  test('x', () => expect(debugDefaultTargetPlatformOverride, null));\n}\n"),()=>w('test/flutter_test_config.dart',"import 'dart:async';\nimport 'package:flutter/foundation.dart';\nFuture<void> testExecutable(FutureOr<void> Function() m) async {\n  debugDefaultTargetPlatformOverride = TargetPlatform.iOS;\n  await m();\n}\n")],
 '看時鐘':[()=>T('',"test('x', () => expect(DateTime.now().year > 2000, true));"),()=>{}],
 '字串裡有 /* 把後面的看時鐘藏起來':[()=>{w('n.txt','x');T('',"const g = 'a/*';\ntest('x', () => expect(DateTime.now().year > 2000 && g != '*/', true));")},()=>{},'must-run'],
 '包兩層的註解後面接引用':[()=>{w('lib/a.dart',"/* a /* b */ c */ export 'c.dart';\n");w('lib/c.dart','const v = 1;');T("import 'package:shop/a.dart';",V)},()=>w('lib/c.dart','const v = 2;')],
 '引用的字拆成兩段(相鄰字串)':[()=>{w('lib/c.dart','const v = 1;');T("import 'package:shop/' 'c.dart';",V)},()=>w('lib/c.dart','const v = 2;')],
 '改內容但保留檔案時間':[()=>{w('lib/c.dart','const v = 1;');T("import 'package:shop/c.dart';",V)},()=>{const t=fs.statSync(D+'/lib/c.dart');w('lib/c.dart','const v = 2;');fs.utimesSync(D+'/lib/c.dart',t.atime,t.mtime)}],
 '連結指到別的檔':[()=>{w('lib/r1.dart','const v = 1;');w('lib/r2.dart','const v = 2;');fs.symlinkSync('r1.dart',D+'/lib/c.dart');T("import 'package:shop/c.dart';",V)},()=>{fs.unlinkSync(D+'/lib/c.dart');fs.symlinkSync('r2.dart',D+'/lib/c.dart')}],
 '一支靠另一支先跑才會過(合成一支才綠)':[()=>{w('lib/g.dart','int v = 0;');w('test/a0_test.dart',H+"import 'package:shop/g.dart';\nvoid main() {\n  test('set', () {\n    v = 1;\n    expect(v, 1);\n  });\n}\n");T("import 'package:shop/g.dart';",V)},()=>{}],
};
const only=process.argv[3];const out=[];for(const[n,[pre,chg]]of Object.entries(C)){if(only&&!n.includes(only))continue;fs.rmSync(B,{recursive:true,force:true});fs.mkdirSync(B,{recursive:true});execFileSync('cp',['-a','fl/small',D]);for(const x of['lib','test','build'])fs.rmSync(D+'/'+x,{recursive:true,force:true});fs.mkdirSync(D+'/test');pre();const tests=()=>new Proj(D).tests();
 let a,b,z;try{a=await plug(D,{ledger:L,analyze:false});chg();b=await plug(D,{ledger:L,analyze:false})}catch(e){out.push([n,'程式當掉:'+e.message.slice(0,80)]);console.log(out.at(-1).join(' | '));continue}
 z=await runTests(D,tests(),{merged:false});const g=Object.values(b.res).every(Boolean),t=Object.values(z.res).every(Boolean);const why=Object.values(b.why).flat()[0]??'';
 out.push([n,'第一次:'+(Object.values(a.res).every(Boolean)?'過':'紅'),b.ran?`重跑 ${b.ran}`:'沿用','外掛說:'+(g?'過':'紅'),'真的跑:'+(t?'過':'紅'),g&&!t?'★判錯':n.includes('時鐘')&&!b.ran?'★該重跑卻沿用':'對',why]);console.log(out.at(-1).join(' | '))}
fs.writeFileSync('out-fl-holes'+(process.argv[2]?'-v2':'')+'.json',JSON.stringify(out,null,1));
