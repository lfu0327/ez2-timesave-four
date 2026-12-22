// makes the sample apps: small (1 module), big1 (1 module, 10 features), big10 (core + 10 modules)
import fs from 'node:fs';import path from 'node:path';
const T='tpl',V='2.2.21';
const w=(p,s)=>{fs.mkdirSync(path.dirname(p),{recursive:true});fs.writeFileSync(p,s)};
const build=(plug,deps)=>`${plug}
kotlin { jvmToolchain(21) }
dependencies {
${deps}    testImplementation("junit:junit:4.13.2")
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.10.2")
}
tasks.test { useJUnit() }
`;
const CO='    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.10.2")\n';
const src=(d,sub,to,pkg)=>{for(const f of fs.readdirSync(`${T}/${d}`))w(`${to}/${f}`,fs.readFileSync(`${T}/${d}/${f}`,'utf8').replaceAll('shop.PKG','shop.'+pkg))};
const core=m=>{src('core','',m+'/src/main/kotlin/shop/core','core');src('coreT','',m+'/src/test/kotlin/shop/core','core');for(const l of['en','zh'])w(`${m}/src/main/resources/lang/${l}.properties`,fs.readFileSync(`${T}/res/${l}.properties`))};
const feat=(m,p)=>{src('feat','',`${m}/src/main/kotlin/shop/${p}`,p);src('featT','',`${m}/src/test/kotlin/shop/${p}`,p)};
const base=(o,mods)=>{fs.rmSync(o,{recursive:true,force:true});w(o+'/settings.gradle.kts',`pluginManagement { repositories { mavenCentral() } }
plugins { }
dependencyResolutionManagement { repositories { mavenCentral() } }
rootProject.name = "shop"
include(${mods.map(m=>`":${m}"`).join(', ')})
`);w(o+'/build.gradle.kts',`plugins { kotlin("jvm") version "${V}" apply false }\n`);w(o+'/gradle.properties','org.gradle.jvmargs=-Xmx3g\nkotlin.code.style=official\nappVersion=1.0.0\n')};
const P='plugins { kotlin("jvm") }';
base('small',['app']);w('small/app/build.gradle.kts',build(P,CO));core('small/app');feat('small/app','m0');
base('big1',['app']);w('big1/app/build.gradle.kts',build(P,CO));core('big1/app');for(let i=0;i<10;i++)feat('big1/app','m'+i);
const ms=[...Array(10)].map((_,i)=>'m'+i);base('big10',['core',...ms]);w('big10/core/build.gradle.kts',build(P,''));core('big10/core');for(const m of ms){w(`big10/${m}/build.gradle.kts`,build(P,'    implementation(project(":core"))\n'+CO));feat('big10/'+m,m)}

// big1s: same as big1, every test waits 50 ms first (stands in for slow tests, e.g. ones that start a fake phone)
fs.rmSync('big1s',{recursive:true,force:true});fs.cpSync('big1','big1s',{recursive:true});for(const f of fs.globSync('big1s/app/src/test/**/*Test.kt')){const x=fs.readFileSync(f,'utf8');fs.writeFileSync(f,x.replace(/(class \w+Test) \{/,'$1 {\n    @org.junit.Before fun slow() = Thread.sleep(50)\n'))}
fs.writeFileSync('big1s/app/build.gradle.kts',fs.readFileSync('big1s/app/build.gradle.kts','utf8').replace('useJUnit()','useJUnit(); maxParallelForks = 3'));
