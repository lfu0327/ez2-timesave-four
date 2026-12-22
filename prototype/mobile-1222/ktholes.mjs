// trick questions for the JVM selector
import fs from 'node:fs';import path from 'node:path';import {execFileSync,spawnSync} from 'node:child_process';
const D='/WORK/mob/wk/kh',L='/WORK/mob/wk/kh.l';const w=(p,x)=>{const f=path.join(D,p);fs.mkdirSync(path.dirname(f),{recursive:true});fs.writeFileSync(f,x)};
const M='app/src/main/kotlin/shop/',T='app/src/test/kotlin/shop/',RS='app/src/main/resources/';const t=(body,imp='')=>w(T+'ATest.kt',`package shop\nimport org.junit.Assert.*\nimport org.junit.Test\n${imp}\nclass ATest {\n  @Test fun x() { ${body} }\n}\n`);
const env={...process.env,AIB_LEDGER:L,AIB_SEL:'/WORK/mob/ktsel.mjs'};const g=(a,e={})=>{const r=spawnSync('gradle',[...a,'--console=plain','-q','--configuration-cache'],{cwd:D,env:{...env,...e},encoding:'utf8'});return{rc:r.status,o:r.stdout+r.stderr}};
const P=(e)=>g(['aibTest','-I','/WORK/mob/aib.init.gradle'],e);const N=e=>g(['test','--rerun'],e);const n=()=>{const f=D+'/app/build/aib/run.txt.n';return fs.existsSync(f)?fs.readFileSync(f,'utf8'):'?'};
const C={
 '測試讀專案裡的檔':[()=>{w('app/d.txt','1');t('assertEquals("1", File("d.txt").readText())','import java.io.File')},()=>w('app/d.txt','2')],
 '資源檔改了':[()=>{w(RS+'a.txt','1');w(M+'R.kt','package shop\nobject R { fun a() = R::class.java.getResourceAsStream("/a.txt")!!.bufferedReader().readText() }');t('assertEquals("1", R.a())')},()=>w(RS+'a.txt','2')],
 '多了一個資源檔':[()=>{w(M+'R.kt','package shop\nobject R { fun a() = R::class.java.getResourceAsStream("/b.txt") }');t('assertNull(R.a())')},()=>w(RS+'b.txt','2')],
 '用名字找類別(整個名字)':[()=>{w(M+'P.kt','package shop\nclass P { override fun toString() = "1" }');t('assertEquals("1", Class.forName("shop.P").getDeclaredConstructor().newInstance().toString())')},()=>w(M+'P.kt','package shop\nclass P { override fun toString() = "2" }')],
 '用名字找類別(拼出來的)':[()=>{w(M+'P.kt','package shop\nclass P { override fun toString() = "1" }');t('val n = listOf("shop", "P").joinToString("."); assertEquals("1", Class.forName(n).getDeclaredConstructor().newInstance().toString())')},()=>w(M+'P.kt','package shop\nclass P { override fun toString() = "2" }')],
 '常數抄進別的檔(const val)':[()=>{w(M+'K.kt','package shop\nconst val K = 1');w(M+'U.kt','package shop\nfun u() = K');t('assertEquals(1, u())')},()=>w(M+'K.kt','package shop\nconst val K = 2')],
 'inline 函式':[()=>{w(M+'K.kt','package shop\ninline fun k(f: (Int) -> Int) = f(1)');w(M+'U.kt','package shop\nfun u() = k { it }');t('assertEquals(1, u())')},()=>w(M+'K.kt','package shop\ninline fun k(f: (Int) -> Int) = f(2)')],
 '測試寫在上層類別(繼承來的)':[()=>{w(M+'K.kt','package shop\nfun k() = 1');w(T+'Base.kt','package shop\nimport org.junit.Assert.*\nimport org.junit.Test\nabstract class Base { @Test fun x() { assertEquals(1, k()) } }');w(T+'ATest.kt','package shop\nclass ATest : Base()')},()=>w(M+'K.kt','package shop\nfun k() = 2')],
 '外掛清單檔(META-INF/services)':[()=>{w(M+'S.kt','package shop\ninterface S { fun v(): Int }\nclass S1 : S { override fun v() = 1 }\nclass S2 : S { override fun v() = 2 }');w(RS+'META-INF/services/shop.S','shop.S1');t('assertEquals(1, ServiceLoader.load(S::class.java).first().v())','import java.util.ServiceLoader')},()=>w(RS+'META-INF/services/shop.S','shop.S2')],
 '環境變數':[()=>t('assertEquals("1", System.getenv("AIB_X"))'),()=>{},{AIB_X:'1'},{AIB_X:'2'}],
 '時區(沒有直接寫看時鐘)':[()=>t('assertEquals(0, GregorianCalendar(2020, 0, 1).timeInMillis % 86400000L)','import java.util.GregorianCalendar'),()=>{},{TZ:'UTC'},{TZ:'Asia/Taipei'}],
 '看時鐘':[()=>t('assertTrue(Instant.now().epochSecond > 0)','import java.time.Instant'),()=>{}],
 '換語言地區(預設 Locale)':[()=>t('assertEquals("1.5", String.format("%.1f", 1.5))'),()=>w('gradle.properties',fs.readFileSync(D+'/gradle.properties','utf8')+'\n'),{},{LC_ALL:'C'}],
 '一支靠另一支先跑才會過':[()=>{w(M+'G.kt','package shop\nobject G { var v = 0 }');w(T+'A0Test.kt','package shop\nimport org.junit.Assert.*\nimport org.junit.Test\nclass A0Test { @Test fun x() { G.v = 1; assertEquals(1, G.v) } }');t('assertEquals(1, G.v)')},()=>{}],
 '我們跑過以後,用戶自己打 gradle test':null};
const out=[];const say=r=>{out.push(r);console.log(r.join(' | '))};
const reset=()=>{fs.rmSync(D,{recursive:true,force:true});fs.rmSync(L,{force:true});execFileSync('cp',['-a','kt/small',D]);for(const x of['app/src','app/build','build','.gradle'])fs.rmSync(D+'/'+x,{recursive:true,force:true})};
for(const[k,c]of Object.entries(C)){reset();
 if(!c){w(M+'K.kt','package shop\nfun k() = 1');t('assertEquals(1, k())');P();w(M+'K.kt','package shop\nfun k() = 2');const a=P();const b=g(['test']);say([k,'外掛:'+(a.rc?'紅':'過'),'接著 gradle test:'+(b.rc?'紅':'過'),b.rc?'對':'★被誤當成跑過']);continue}
 const[pre,chg,e1={},e2=e1]=c;pre();const a=P(e1);const n1=n();chg();fs.rmSync(D+'/app/build/aib/run.txt.n',{force:true});const b=P(e2),n2=n();const z=N(e2);const why=fs.existsSync(D+'/app/build/aib/run.txt')?fs.readFileSync(D+'/app/build/aib/run.txt','utf8').split('\n')[0].split(' ').slice(2).join(' '):'';
 say([k,'第一次:'+(a.rc?'紅':'過'),n1,'第二次要跑 '+n2,'外掛說:'+(b.rc?'紅':'過'),'真的跑:'+(z.rc?'紅':'過'),b.rc===0&&z.rc!==0?'★判錯':k==='看時鐘'&&n2[0]==='0'?'★該重跑卻沿用':'對',why]);if(a.rc)console.log(a.o.slice(0,400))}
fs.writeFileSync('out-kt-holes.json',JSON.stringify(out,null,1));
