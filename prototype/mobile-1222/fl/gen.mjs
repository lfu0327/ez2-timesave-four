// makes the sample Flutter apps: small (core + 1 feature, 15 test files) and big (core + 10 copied features, 105)
import fs from 'node:fs';import path from 'node:path';
const w=(p,s)=>{fs.mkdirSync(path.dirname(p),{recursive:true});fs.writeFileSync(p,s)};
const cp=(d,to,pkg)=>{for(const f of fs.readdirSync('tpl/'+d))w(`${to}/${f}`,fs.readFileSync(`tpl/${d}/${f}`,'utf8').replaceAll('PKG',pkg))};
for(const[o,n]of[['small',1],['big',10]]){fs.rmSync(o,{recursive:true,force:true});
 w(o+'/pubspec.yaml',`name: shop
publish_to: none
version: 1.0.0
environment:
  sdk: ^3.9.0
dependencies:
  flutter:
    sdk: flutter
dev_dependencies:
  flutter_test:
    sdk: flutter
flutter:
  uses-material-design: true
  assets:
    - assets/lang/
`);cp('core',o+'/lib/core','');cp('coreT',o+'/test/core','');cp('assets',o+'/assets/lang','');
 for(let i=0;i<n;i++){cp('feat',`${o}/lib/m${i}`,'m'+i);cp('featT',`${o}/test/m${i}`,'m'+i)}
 w(o+'/lib/main.dart',`import 'package:flutter/material.dart';

import 'core/i18n.dart';
${[...Array(n)].map((_,i)=>`import 'm${i}/cart.dart' as c${i};\nimport 'm${i}/list_page.dart' as p${i};`).join('\n')}

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final t = await I18n.load('zh');
  runApp(MaterialApp(home: PageView(children: [
${[...Array(n)].map((_,i)=>`    p${i}.ListPage(load: () async => const [], cart: c${i}.Cart(), t: t),`).join('\n')}
  ])));
}
`)}
