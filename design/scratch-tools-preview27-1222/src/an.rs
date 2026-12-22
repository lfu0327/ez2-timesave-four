// Second reader: takes what the stand-ins wrote down and what the source says, writes LIST2.jsonl / CONTROLS2.jsonl.
// std only. `an <tree> <rec> <steps.tsv> <scripts.txt> <out dir>`
use std::{collections::{BTreeMap,BTreeSet,HashMap,HashSet},fs,path::{Path,PathBuf},rc::Rc};
const SYS:[&str;3]=["linux","macos","windows"]; const UN:[&str;3]=["Linux","Darwin","MINGW64_NT-10.0"];
fn esc(s:&str)->String{let mut o=String::from("\"");for c in s.chars(){match c{'"'=>o.push_str("\\\""),'\\'=>o.push_str("\\\\"),'\n'=>o.push_str("\\n"),'\t'=>o.push_str("\\t"),'\r'=>o.push_str("\\r"),c if (c as u32)<0x20||c as u32==0x7f=>o.push_str(&format!("\\u{:04x}",c as u32)),c=>o.push(c)}}o.push('"');o}
// ---- the stand-in's own JSON lines ----
#[derive(Clone,PartialEq,Debug)] struct Call{p:String,l:String,cwd:String,a:Vec<String>}
fn jstr(b:&[char],i:&mut usize)->String{assert_eq!(b[*i],'"');*i+=1;let mut o=String::new();loop{let c=b[*i];*i+=1;match c{'"'=>return o,'\\'=>{let e=b[*i];*i+=1;match e{'n'=>o.push('\n'),'t'=>o.push('\t'),'r'=>o.push('\r'),'u'=>{let h:String=b[*i..*i+4].iter().collect();*i+=4;o.push(char::from_u32(u32::from_str_radix(&h,16).unwrap()).unwrap())},c=>o.push(c)}},c=>o.push(c)}}}
fn jline(l:&str)->Call{let b:Vec<char>=l.chars().collect();let mut i=1;let mut c=Call{p:String::new(),l:String::new(),cwd:String::new(),a:vec![]};loop{let k=jstr(&b,&mut i);assert_eq!(b[i],':');i+=1;if k=="a"{assert_eq!(b[i],'[');i+=1;while b[i]!=']'{if b[i]==','{i+=1}c.a.push(jstr(&b,&mut i))}i+=1}else{let v=jstr(&b,&mut i);match k.as_str(){"p"=>c.p=v,"l"=>c.l=v,_=>c.cwd=v}}if b[i]=='}'{return c}i+=1}}
// ---- cfg ----
#[derive(Clone,Copy,PartialEq,Debug)] enum T{Y,N,U}
fn cfg_eval(s:&str,sys:usize,feat:&dyn Fn(&str)->T,test:bool)->T{let c:Vec<char>=s.chars().collect();let mut i=0;let r=cfg_e(&c,&mut i,sys,feat,test);r}
fn ws(c:&[char],i:&mut usize){while *i<c.len()&&c[*i].is_whitespace(){*i+=1}}
fn cfg_e(c:&[char],i:&mut usize,sys:usize,feat:&dyn Fn(&str)->T,test:bool)->T{ws(c,i);let mut id=String::new();while *i<c.len()&&(c[*i].is_alphanumeric()||c[*i]=='_'){id.push(c[*i]);*i+=1}ws(c,i);
 if *i<c.len()&&c[*i]=='('{*i+=1;let mut v=vec![];loop{ws(c,i);if *i>=c.len(){break}if c[*i]==')'{*i+=1;break}if c[*i]==','{*i+=1;continue}let b=*i;v.push(cfg_e(c,i,sys,feat,test));if *i==b{*i+=1}}
  return match id.as_str(){"all"=>if v.contains(&T::N){T::N}else if v.contains(&T::U){T::U}else{T::Y},"any"=>if v.contains(&T::Y){T::Y}else if v.contains(&T::U){T::U}else{T::N},"not"=>match v.first(){Some(T::Y)=>T::N,Some(T::N)=>T::Y,_=>T::U},_=>T::U}}
 if *i<c.len()&&c[*i]=='='{*i+=1;ws(c,i);let mut v=String::new();if *i<c.len()&&c[*i]=='"'{*i+=1;while c[*i]!='"'{v.push(c[*i]);*i+=1}*i+=1}
  let b=|x:bool|if x{T::Y}else{T::N};return match id.as_str(){"target_os"=>b(v==SYS[sys]),"target_family"=>b(if v=="unix"{sys<2}else{sys==2}),"feature"=>feat(&v),"target_arch"|"target_env"|"target_pointer_width"=>T::U,_=>T::U}}
 match id.as_str(){"unix"=>if sys<2{T::Y}else{T::N},"windows"=>if sys==2{T::Y}else{T::N},"test"=>if test{T::Y}else{T::N},"debug_assertions"=>T::Y,_=>T::U}}
fn and(a:T,b:T)->T{if a==T::N||b==T::N{T::N}else if a==T::U||b==T::U{T::U}else{T::Y}}
// ---- Rust text, cut into tokens ----
#[derive(Clone,Copy,PartialEq,Debug)] enum K{Id,P,S,O}
fn toks(s:&str)->Vec<(K,usize,usize)>{let b=s.as_bytes();let n=b.len();let mut v=vec![];let mut i=0;while i<n{let c=b[i];let st=i;
 if c.is_ascii_whitespace(){i+=1;continue}
 if c==b'/'&&i+1<n&&b[i+1]==b'/'{while i<n&&b[i]!=b'\n'{i+=1}continue}
 if c==b'/'&&i+1<n&&b[i+1]==b'*'{let mut d=1;i+=2;while i<n&&d>0{if b[i..].starts_with(b"/*"){d+=1;i+=2}else if b[i..].starts_with(b"*/"){d-=1;i+=2}else{i+=1}}continue}
 // raw / byte strings
 let mut j=i;if b[j]==b'b'||b[j]==b'c'{j+=1}if j<n&&b[j]==b'r'{let mut k=j+1;while k<n&&b[k]==b'#'{k+=1}if k<n&&b[k]==b'"'{let h=k-j-1;let e=[&b"\""[..],&vec![b'#';h][..]].concat();i=k+1;while i<n&&!b[i..].starts_with(&e){i+=1}i=(i+e.len()).min(n);v.push((K::S,st,i));continue}}
 if c==b'"'||((c==b'b'||c==b'c')&&i+1<n&&b[i+1]==b'"'){if c!=b'"'{i+=1}i+=1;while i<n&&b[i]!=b'"'{if b[i]==b'\\'{i+=1}i+=1}i=(i+1).min(n);v.push((K::S,st,i));continue}
 if c==b'\''||(c==b'b'&&i+1<n&&b[i+1]==b'\''){if c==b'b'{i+=1}if i+1<n&&b[i+1]==b'\\'{i+=3;while i<n&&b[i]!=b'\''{i+=1}i+=1;v.push((K::O,st,i));continue}
  let ch=s[i+1..].chars().next().map_or(1,|c|c.len_utf8());if i+1+ch<n&&b[i+1+ch]==b'\''{i+=ch+2;v.push((K::O,st,i));continue}i+=1;while i<n&&(b[i].is_ascii_alphanumeric()||b[i]==b'_'){i+=1}v.push((K::O,st,i));continue}
 if c.is_ascii_alphabetic()||c==b'_'||c>=0x80{while i<n&&(b[i].is_ascii_alphanumeric()||b[i]==b'_'||b[i]>=0x80){i+=1}v.push((K::Id,st,i));continue}
 if c.is_ascii_digit(){while i<n&&(b[i].is_ascii_alphanumeric()||b[i]==b'_'){i+=1}v.push((K::O,st,i));continue}
 i+=1;v.push((K::P,st,i));}v}
#[derive(Debug)] struct Fun{name:String,at:usize,end:usize,attrs:Vec<String>}
#[derive(Debug)] struct ModD{name:String,at:usize,path:Option<String>,attrs:Vec<String>}
struct Src{rt:Vec<(usize,usize,String)>,text:String,cfgs:Vec<(usize,usize,String)>,inl:Vec<(usize,usize,String)>,funs:Vec<Fun>,mods:Vec<ModD>,incl:Vec<(usize,String)>}
fn attr_cfg(a:&str)->Option<&str>{let t=a.trim();let r=t.strip_prefix("cfg")?.trim_start();r.strip_prefix('(').and_then(|r|r.strip_suffix(')'))}
fn parse(p:&Path)->Option<Src>{let text=fs::read_to_string(p).ok()?;let t=toks(&text);let g=|i:usize|->&str{t.get(i).map_or("",|x|&text[x.1..x.2])};
 let close=|mut i:usize|->usize{let mut d=0i32;while i<t.len(){if t[i].0==K::P{match g(i){"("|"["|"{"=>d+=1,")"|"]"|"}"=>{d-=1;if d==0{return i}},_=>{}}}i+=1}t.len()-1};
 let item_end=|i:usize|->usize{let mut k=i;while matches!(g(k),"pub"|"async"|"unsafe"|"extern"|"default")||g(k)=="("&&g(k-1)=="pub"||t.get(k).map_or(false,|x|x.0==K::S)&&g(k-1)=="extern"{if g(k)=="("{k=close(k)+1}else{k+=1}}
  let w=g(k);let semi=matches!(w,"let"|"use"|"static"|"type")||(w=="const"&&g(k+1)!="fn"&&g(k+1)!="unsafe"&&g(k+1)!="{");let decl=matches!(w,"fn"|"impl"|"struct"|"enum"|"trait"|"mod"|"macro_rules"|"union"|"const");
  let mut j=i;while j<t.len(){if t[j].0==K::P{match g(j){"("|"["=>{j=close(j)}"{"=>{j=close(j);if !semi&&!(g(j+1)=="else"){return t[j].2}}"}"|")"|"]"=>return t[j].1,";"=>return t[j].2,"," if !semi&&!decl=>return t[j].2,_=>{}}}j+=1}text.len()};
 let mut s=Src{rt:vec![],cfgs:vec![],inl:vec![],funs:vec![],mods:vec![],incl:vec![],text:String::new()};let mut pend:Vec<String>=vec![];let mut pst=0;let mut i=0;
 while i<t.len(){
  if g(i)=="#"&&t[i].0==K::P&&(g(i+1)=="["||(g(i+1)=="!"&&g(i+2)=="[")){let inner=g(i+1)=="!";let o=if inner{i+2}else{i+1};let c=close(o);let a=text[t[o].2..t[c].1].to_string();
   if inner{if let Some(x)=attr_cfg(&a){ // the enclosing block, or the file
      let mut d=0;let mut b=i;let (mut st,mut en)=(0,text.len());while b>0{b-=1;if t[b].0==K::P{match g(b){"}"=>d+=1,"{"=>{if d==0{st=t[b].1;en=t[close(b)].2;break}d-=1},_=>{}}}}s.cfgs.push((st,en,x.to_string()))}}
   else{if pend.is_empty(){pst=t[i].1}pend.push(a)}i=c+1;continue}
  if !pend.is_empty(){let e=item_end(i);for a in &pend{if let Some(x)=attr_cfg(a){s.cfgs.push((pst,e,x.to_string()))}}}
  // an item keyword with its attributes
  let mut k=i;while matches!(g(k),"pub"|"async"|"unsafe"|"extern"|"const"|"default")||(g(k)=="("&&k>0&&g(k-1)=="pub")||(k>0&&t.get(k).map_or(false,|x|x.0==K::S)&&g(k-1)=="extern"){if g(k)=="("{k=close(k)+1}else{k+=1}}
  if g(k)=="fn"&&t.get(k+1).map_or(false,|x|x.0==K::Id){let e=item_end(i);s.funs.push(Fun{name:g(k+1).into(),at:t[k].1,end:e,attrs:pend.clone()});pend.clear();i=k+2;continue}
  if g(k)=="mod"&&t.get(k+1).map_or(false,|x|x.0==K::Id){if g(k+2)==";"{let path=pend.iter().find_map(|a|{let r=a.trim().strip_prefix("path")?.trim_start().strip_prefix('=')?.trim();Some(r.trim_matches('"').to_string())});s.mods.push(ModD{name:g(k+1).into(),at:t[k].1,path,attrs:pend.clone()})}else if g(k+2)=="{"{s.inl.push((t[k].1,t[close(k+2)].2,g(k+1).into()))}pend.clear();i=k+3;continue}
  if g(i)=="include"&&g(i+1)=="!"&&t.get(i+3).map_or(false,|x|x.0==K::S){s.incl.push((t[i].1,g(i+3).trim_matches('"').to_string()))}
  pend.clear();i=k.max(i+1);}
 for i in 0..t.len(){if t[i].0!=K::Id||g(i)!="if"{continue}let mut j=i+1;let mut cs:Vec<(usize,usize)>=vec![];let mut from=i+1;let mut or=false;while j<t.len()&&g(j)!="{"{match g(j){"("|"["=>j=close(j),"&" if g(j+1)=="&"=>{cs.push((from,j));j+=1;from=j+1},"|" if g(j+1)=="|"=>{or=true;j+=1},";"|"}"=>break,_=>{}}j+=1}if j>=t.len()||g(j)!="{"||or{continue}cs.push((from,j));let e=close(j);
  for (a,b) in &cs{let neg=g(*a)=="!";let k=if neg{a+1}else{*a};if g(k)=="cfg"&&g(k+1)=="!"&&g(k+2)=="("&&close(k+2)+1==*b{let x=text[t[k+2].2..t[close(k+2)].1].to_string();let (pos,ne)=if neg{(format!("not({x})"),x)}else{(x.clone(),format!("not({x})"))};s.rt.push((t[j].2,t[e].2,pos));
   if cs.len()==1{if g(e+1)=="else"&&g(e+2)=="{"{s.rt.push((t[e+2].1,t[close(e+2)].2,ne.clone()))}
    let mut d=0;let mut last=None;for q in j..=e{if t[q].0==K::P{match g(q){"{"|"("|"["=>d+=1,"}"|")"|"]"=>d-=1,_=>{}}}else if d==1&&g(q)=="return"{last=Some(q)}}
    if let Some(q)=last{let mut z=q;let mut dd=0;while z<e{match g(z){"{"|"("|"["=>dd+=1,"}"|")"|"]"=>dd-=1,";" if dd==0=>break,_=>{}}z+=1}if z+1>=e{let mut dep=0;let mut b=i;while b>0{b-=1;if t[b].0==K::P{match g(b){"}"=>dep+=1,"{"=>{if dep==0{break}dep-=1},_=>{}}}}s.rt.push((t[e].2,t[close(b)].2,ne))}}}}}}
 s.text=text;Some(s)}
impl Src{fn cfg_at(&self,p:usize)->Vec<String>{self.cfgs.iter().filter(|c|c.0<=p&&p<c.1).map(|c|c.2.clone()).collect()}fn mod_at(&self,p:usize)->Vec<String>{self.inl.iter().filter(|c|c.0<=p&&p<c.1).map(|c|c.2.clone()).collect()}}
// ---- packages and their module trees ----
#[derive(Clone)] struct Ctx{file:PathBuf,cfgs:Vec<String>,modp:Vec<String>}
struct Target{kind:&'static str,name:String,files:Vec<Ctx>,req:Vec<String>}
struct Pkg{dir:PathBuf,feats:HashSet<String>,targets:Vec<Target>,build:Option<PathBuf>}
struct World{root:PathBuf,cache:HashMap<PathBuf,Option<Rc<Src>>>,pk:BTreeMap<String,Pkg>}
fn norm(p:&Path)->PathBuf{let mut o=PathBuf::new();for c in p.components(){match c{std::path::Component::ParentDir=>{o.pop();}std::path::Component::CurDir=>{}c=>o.push(c)}}o}
impl World{
 fn src(&mut self,p:&Path)->Option<Rc<Src>>{let p=norm(p);if let Some(s)=self.cache.get(&p){return s.clone()}let s=parse(&p).map(Rc::new);self.cache.insert(p,s.clone());s}
 fn walk(&mut self,file:&Path,rootish:bool,cfgs:Vec<String>,modp:Vec<String>,out:&mut Vec<Ctx>,dep:usize){if dep>30{return}let file=norm(file);let Some(s)=self.src(&file)else{return};out.push(Ctx{file:file.clone(),cfgs:cfgs.clone(),modp:modp.clone()});
  let dir=file.parent().unwrap().to_path_buf();let stem=file.file_stem().unwrap().to_string_lossy().to_string();let own=if rootish||stem=="mod"{dir.clone()}else{dir.join(&stem)};
  for m in &s.mods{let mut c=cfgs.clone();c.extend(s.cfg_at(m.at));let inl=s.mod_at(m.at);let mut mp=modp.clone();mp.extend(inl.clone());mp.push(m.name.clone());
   if let Some(pp)=&m.path{let mut d=if inl.is_empty(){dir.clone()}else{own.clone()};for x in &inl{d=d.join(x)}self.walk(&d.join(pp),true,c,mp,out,dep+1)}
   else{let mut d=own.clone();for x in &inl{d=d.join(x)}let a=d.join(format!("{}.rs",m.name));let b=d.join(&m.name).join("mod.rs");if a.exists(){self.walk(&a,false,c,mp,out,dep+1)}else if b.exists(){self.walk(&b,true,c,mp,out,dep+1)}else{eprintln!("mod not found: {} in {}",m.name,file.display())}}}
  for (at,p) in &s.incl{let q=norm(&dir.join(p));if q.exists(){let mut c=cfgs.clone();c.extend(s.cfg_at(*at));let mut mp=modp.clone();mp.extend(s.mod_at(*at));self.walk(&q,true,c,mp,out,dep+1)}}
 }
 fn load(&mut self){let mut ds:Vec<PathBuf>=vec![self.root.join("xtask")];for e in fs::read_dir(self.root.join("crates")).unwrap(){ds.push(e.unwrap().path())}for d in ds.clone(){if let Ok(r)=fs::read_dir(&d){for e in r.flatten(){if e.path().is_dir()&&e.path().join("Cargo.toml").exists(){ds.push(e.path())}}}}ds.sort();
  for d in ds{let Ok(t)=fs::read_to_string(d.join("Cargo.toml"))else{continue};let mut sec=String::new();let mut name=String::new();let mut feats:HashSet<String>=HashSet::new();let mut fmap:HashMap<String,Vec<String>>=HashMap::new();let mut decl:Vec<(String,String,String,Vec<String>)>=vec![];let mut auto_t=true;let mut auto_b=true;let mut acc=String::new();
   for l in t.lines(){let l=l.trim();if l.starts_with('#')||l.is_empty(){continue}let l=if acc.is_empty(){l.to_string()}else{format!("{acc} {l}")};if l.contains('=')&&l.matches('[').count()>l.matches(']').count(){acc=l;continue}acc.clear();
    if l.starts_with('['){sec=l.trim_matches(|c|c=='['||c==']').to_string();if l.starts_with("[[")||l=="[lib]"{decl.push((sec.clone(),String::new(),String::new(),vec![]))}continue}
    let Some((k,v))=l.split_once('=')else{continue};let (k,v)=(k.trim(),v.trim());let q=v.split('#').next().unwrap().trim().trim_matches('"').to_string();let list=||v.split('"').skip(1).step_by(2).map(String::from).collect::<Vec<_>>();
    match sec.as_str(){"package"=>match k{"name"=>name=q,"autotests"=>auto_t=q!="false","autobins"=>auto_b=q!="false",_=>{}},"features"=>{fmap.insert(k.into(),list());}
     "bin"|"test"|"lib"|"example"|"bench"=>{let x=decl.last_mut().unwrap();match k{"name"=>x.1=q,"path"=>x.2=q,"required-features"=>x.3=list(),_=>{}}}_=>{}}}
   let mut st=fmap.get("default").cloned().unwrap_or_default();while let Some(f)=st.pop(){if feats.insert(f.clone()){if let Some(m)=fmap.get(&f){st.extend(m.clone())}}}
   let mut tg:Vec<(&'static str,String,PathBuf,Vec<String>)>=vec![];
   let lib=decl.iter().find(|x|x.0=="lib").filter(|x|!x.2.is_empty()).map(|x|d.join(&x.2)).unwrap_or(d.join("src/lib.rs"));if lib.exists(){tg.push(("lib",name.clone(),lib,vec![]))}
   let mut used=HashSet::new();for x in &decl{if x.0=="bin"||x.0=="test"{let p=if x.2.is_empty(){if x.0=="test"{let a=d.join(format!("tests/{}.rs",x.1));if a.exists(){a}else{d.join(format!("tests/{}/main.rs",x.1))}}else{let a=d.join(format!("src/bin/{}.rs",x.1));if a.exists(){a}else{d.join("src/main.rs")}}}else{norm(&d.join(&x.2))};used.insert(p.clone());tg.push((if x.0=="bin"{"bin"}else{"test"},x.1.clone(),p,x.3.clone()))}}
   if auto_b{let m=d.join("src/main.rs");if m.exists()&&!used.contains(&m){tg.push(("bin",name.clone(),m,vec![]))}if let Ok(r)=fs::read_dir(d.join("src/bin")){for e in r.flatten(){let p=e.path();let q=if p.is_dir(){p.join("main.rs")}else{p.clone()};if q.extension().map_or(false,|x|x=="rs")&&q.exists()&&!used.contains(&q){tg.push(("bin",p.file_stem().unwrap().to_string_lossy().into(),q,vec![]))}}}}
   if auto_t{if let Ok(r)=fs::read_dir(d.join("tests")){for e in r.flatten(){let p=e.path();let q=if p.is_dir(){p.join("main.rs")}else{p.clone()};if q.extension().map_or(false,|x|x=="rs")&&q.exists()&&!used.contains(&q){tg.push(("test",p.file_stem().unwrap().to_string_lossy().into(),q,vec![]))}}}}
   let mut targets=vec![];for (k,n,p,r) in tg{let mut f=vec![];self.walk(&p,true,vec![],vec![],&mut f,0);targets.push(Target{kind:k,name:n,files:f,req:r})}
   let b=d.join("build.rs");self.pk.insert(name,Pkg{dir:d.clone(),feats,targets,build:if b.exists(){Some(b)}else{None}});}}
}
#[derive(Clone)] struct TestRef{path:String,file:PathBuf,cfgs:Vec<String>,attrs:Vec<String>,at:usize,end:usize,target:String,req:Vec<String>}
fn main(){let a:Vec<String>=std::env::args().collect();let root=fs::canonicalize(&a[1]).unwrap();let rec=PathBuf::from(&a[2]);let out=PathBuf::from(&a[5]);
 let mut w=World{root:root.clone(),cache:HashMap::new(),pk:BTreeMap::new()};w.load();
 // every test of every target
 let mut tests:HashMap<(String,String,String),Vec<TestRef>>=HashMap::new();let mut allfn:HashMap<String,Vec<String>>=HashMap::new();let mut incl:HashMap<PathBuf,Vec<(String,Ctx)>>=HashMap::new();
 for (pn,p) in &w.pk{for t in &p.targets{for c in &t.files{incl.entry(c.file.clone()).or_default().push((format!("{pn}/{}/{}",t.kind,t.name),c.clone()));let s=w.cache[&c.file].clone().unwrap();for f in &s.funs{allfn.entry(f.name.clone()).or_default().push(c.file.strip_prefix(&root).unwrap().display().to_string());
   if f.attrs.iter().any(|x|{let x=x.trim();x=="test"||x.split(|c|c=='('||c==' ').next().unwrap().ends_with("::test")}){let mut m=c.modp.clone();m.extend(s.mod_at(f.at));m.push(f.name.clone());let mut cf=c.cfgs.clone();cf.extend(s.cfg_at(f.at));tests.entry((pn.clone(),t.kind.into(),t.name.clone())).or_default().push(TestRef{path:m.join("::"),file:c.file.clone(),cfgs:cf,attrs:f.attrs.clone(),at:f.at,end:f.end,target:format!("{}:{}",t.kind,t.name),req:t.req.clone()})}}}}}
 eprintln!("packages {} targets {} tests {}",w.pk.len(),w.pk.values().map(|p|p.targets.len()).sum::<usize>(),tests.values().map(|v|v.len()).sum::<usize>());
 // closure of aibd (path dependencies, any table but dev)
 let mut dep:BTreeMap<String,Vec<(String,String)>>=BTreeMap::new();for (n,p) in &w.pk{let t=fs::read_to_string(p.dir.join("Cargo.toml")).unwrap();let mut sec=String::new();for l in t.lines(){let l=l.trim();if l.starts_with('['){sec=l.to_string();if let Some(x)=l.trim_matches(|c|c=='['||c==']').rsplit_once("dependencies."){dep.entry(n.clone()).or_default().push((x.1.into(),sec.clone()))}}else if sec.contains("dependencies"){let k=l.split(|c:char|c=='='||c=='.'||c.is_whitespace()).next().unwrap();if w.pk.contains_key(k){dep.entry(n.clone()).or_default().push((k.into(),sec.clone()))}}}}
 let mut mainset:BTreeSet<String>=BTreeSet::new();let mut st=vec!["aibd".to_string()];while let Some(x)=st.pop(){if mainset.insert(x.clone()){for (d,s) in dep.get(&x).into_iter().flatten(){if !s.contains("dev-dependencies")&&w.pk.contains_key(d){st.push(d.clone())}}}}
 fs::write(out.join("out/main-crates.txt"),mainset.iter().cloned().collect::<Vec<_>>().join("\n")).unwrap();
 // sources of calls
 struct S{script:String,job:String,os:String,step:String,recs:[PathBuf;3],inline:Option<[bool;3]>,off:usize,own:bool}
 let mut srcs:Vec<S>=vec![];
 for f in fs::read_to_string(&a[4]).unwrap().lines(){let t=fs::read_to_string(root.join(f)).unwrap();let (mut os,mut job)=("macos".to_string(),"rust".to_string());let mut said=false;for l in t.lines().take(10){if let Some(r)=l.strip_prefix("# aib-knives: "){let r=r.split_whitespace().next().unwrap_or("");if let Some(v)=r.strip_prefix("os="){os=v.into();said=true}if let Some(v)=r.strip_prefix("job="){job=v.into()}}}
  if !said&&!f.starts_with("crates/"){os="(none)".into();} if !f.starts_with("crates/")&&!t.lines().take(10).any(|l|l.contains("aib-knives: job=")){job="(none)".into()}
  let n=f.replace('/',"+");let own=f.ends_with("check-win-job-knives.sh")||f.ends_with("mainline-green-knives.sh");let d=if own||f.ends_with("knives-errorcode.sh"){"s"}else{"a"};
  srcs.push(S{script:f.into(),job,os,step:String::new(),recs:[0,1,2].map(|i|rec.join(d).join(format!("{n}@{}",UN[i]))),inline:None,off:0,own})}
 for l in fs::read_to_string(&a[3]).unwrap().lines(){let c:Vec<&str>=l.split('\t').collect();let b=c[0].rsplit('/').next().unwrap();let r=[0,1,2].map(|i|rec.join("w").join(format!("{b}@{}",UN[i])));if !rec.join("w").join(format!("{b}@Linux.rc")).exists(){continue}
  let iff=c[5];let on=if iff.contains("runner.os == 'macOS'"){[false,true,false]}else if iff.contains("runner.os == 'Windows'"){[false,false,true]}else if iff.contains("runner.os != 'Windows'"){[true,true,false]}else if iff.is_empty()&&c[7].contains("ubuntu-latest"){[true,false,false]}else{panic!("if? {l}")};
  srcs.push(S{script:c[1].into(),job:c[2].into(),os:"(none)".into(),step:c[4].into(),recs:r,inline:Some(on),off:c[3].parse().unwrap(),own:false})}
 let mut lines=vec![];let mut ctl=vec![];let mut sus=vec![];let mut skipn=vec![];let mut cnt:BTreeMap<String,usize>=BTreeMap::new();let mut nof:HashMap<String,usize>=HashMap::new();let mut odd=vec![];let mut soft:Vec<String>=vec![];
 let ovr:Vec<(String,String,String,String,String)>=fs::read_to_string(&a[6]).unwrap().lines().filter(|l|!l.is_empty()).map(|l|{let c:Vec<&str>=l.split('\t').collect();(c[0].into(),c[1].into(),c[2].into(),c[3].into(),c[4].into())}).collect();
 let is_knife=|c:&Call|c.p.starts_with("python")&&c.a.iter().any(|x|x.ends_with("knife.py")||x.ends_with("knife-build.py"))&&!c.a.iter().any(|x|x=="--self-test")||c.p=="ownknife";
 let is_ctl=|c:&Call|c.a.iter().any(|x|x=="knife-control")||(c.a.iter().any(|x|x.ends_with("knife-build.py"))&&c.a.iter().any(|x|x.contains("ErrorCode::ALL.len() as u8")));
 for s in &srcs{let mut got:Vec<Vec<Call>>=vec![];for r in &s.recs{got.push(fs::read_to_string(r).unwrap_or_default().lines().map(jline).collect())}
  // one row out of three runs
  let mut m:Vec<(Call,[bool;3])>=got[0].iter().map(|c|(c.clone(),[true,false,false])).collect();
  for k in 1..3{let b=&got[k];let mut o:Vec<(Call,[bool;3])>=vec![];let (mut i,mut j)=(0,0);let same=|x:&Call,y:&Call|x.p==y.p&&x.l==y.l&&x.a==y.a;while i<m.len()||j<b.len(){if i<m.len()&&j<b.len()&&same(&m[i].0,&b[j]){let mut r=m[i].clone();r.1[k]=true;o.push(r);i+=1;j+=1}else if i<m.len()&&!b[j.min(b.len())..].iter().any(|y|same(&m[i].0,y)){o.push(m[i].clone());i+=1}else if j<b.len(){let mut r=[false;3];r[k]=true;o.push((b[j].clone(),r));j+=1}else{o.push(m[i].clone());i+=1}}m=o}
  for (c,mut reach) in m{if let Some(on)=s.inline{for i in 0..3{reach[i]&=on[i]}}
   let line=c.l.split_whitespace().rev().nth(if c.l.split_whitespace().count()>2{2}else{0}).and_then(|x|x.parse::<usize>().ok()).unwrap_or(0)+if s.off>0{s.off-1}else{0};
   let rs=|r:&[bool;3]|format!("[{}]",(0..3).filter(|i|r[*i]).map(|i|esc(SYS[i])).collect::<Vec<_>>().join(","));
   if is_ctl(&c){let n=nof.entry(format!("ctl {}",s.script)).or_insert(0);*n+=1;ctl.push(format!("{{\"script\":{},\"n\":{},\"kind\":\"control\",\"line\":{},\"os_header\":{},\"job\":{},\"reached\":{},\"argv\":[{}]}}",esc(&s.script),n,line,esc(&s.os),esc(&s.job),rs(&reach),std::iter::once(&c.p).chain(&c.a).map(|x|esc(x)).collect::<Vec<_>>().join(",")));continue}
   if !is_knife(&c){if !(c.p=="uname"||c.p=="git"){odd.push(format!("{}\t{} {}",s.script,c.p,c.a.join(" ").replace('\n',"\\n").chars().take(120).collect::<String>()))}continue}
   let n=nof.entry(s.script.clone()).or_insert(0);*n+=1;let n=*n;
   let (file,old,new,exp,cmd,mut kind);
   if s.own{if s.script.contains("win-job"){file="crates/aib-sys/src/job.rs".to_string();exp=c.a[1].clone();old=c.a[2].clone();new=c.a[3].clone();cmd=["timeout","900","cargo","test","-q","-p","aib-sys","--locked","--",&c.a[1]].map(String::from).to_vec()}else{file="scripts/release/mainline-green.sh".to_string();old=c.a[1].clone();new=c.a[2].clone();exp=c.a[3].clone();cmd=vec!["bash".into(),"mainline-green-test.sh".into(),c.a[3].clone()]}kind="own"}
   else{let k=c.a.iter().position(|x|x.ends_with("knife.py")||x.ends_with("knife-build.py")).unwrap();let cut=c.a.iter().position(|x|x=="--").unwrap_or(c.a.len());let mut pos=vec![];let mut e=String::new();let mut i=k+1;let bad=cut==c.a.len();while i<cut{if c.a[i]=="--expect-fail"||c.a[i]=="--expect-error"{e=c.a.get(i+1).cloned().unwrap_or_default();i+=2}else if let Some(v)=c.a[i].strip_prefix("--expect-fail="){e=v.into();i+=1}else{pos.push(c.a[i].clone());i+=1}}
    if pos.len()!=3||bad{sus.push(format!("{}#{n}\tnot three words before the options: {}",s.script,pos.len()))}pos.resize(3,String::new());file=pos[0].strip_prefix("./").unwrap_or(&pos[0]).to_string();old=pos[1].clone();new=pos[2].clone();exp=e;cmd=c.a.get(cut+1..).unwrap_or(&[]).to_vec();kind=if c.a[k].ends_with("knife-build.py"){"build"}else{"knife"}}
   if s.inline.is_some(){kind="inline"}
   if !c.cwd.contains("/run"){sus.push(format!("{}#{n}\tran in {}",s.script,c.cwd))}
   let mut bad:Vec<String>=vec![];let mut why:Vec<String>=vec![];
   let txt=fs::read_to_string(root.join(&file)).ok();let hits=txt.as_ref().map_or(0,|t|if old.is_empty(){0}else{t.matches(&old).count()});if txt.is_none(){bad.push(format!("no such file {file}"))}else if hits!=1{bad.push(format!("old text found {hits} times"))}if old==new{bad.push("old and new are the same".into())}
   for x in &cmd{if x.trim()!=x||(x.contains(char::is_whitespace)&&cmd[0]!="bash"){bad.push(format!("a space inside a command word: {x:?}"))}}
   // the test it names
   let mut can=[T::U;3];let mut region=[T::Y;3];let mut judged=true;let mut run_targets:Vec<String>=vec![];let mut hitinfo:Vec<(PathBuf,usize,usize)>=vec![];let mut tested=String::new();
   let ci=cmd.iter().position(|x|x=="cargo");
   if let Some(ci)=ci{let mut pk=String::new();let mut sel:Vec<(String,String)>=vec![];let mut fl:Vec<String>=vec![];let mut extra:Vec<String>=vec![];let mut nodef=false;let mut i=ci+2;let mut har=false;let mut inc_ign=false;let mut only_ign=false;let mut exact=false;
    while i<cmd.len(){let x=cmd[i].as_str();if har{match x{"--include-ignored"=>inc_ign=true,"--ignored"=>only_ign=true,"--exact"=>exact=true,"--test-threads"|"--skip"=>i+=1,x if x.starts_with("--")=>{},x=>fl.push(x.into())}}else{match x{"--"=>har=true,"-p"|"--package"=>{i+=1;pk=cmd[i].clone()}"--test"=>{i+=1;sel.push(("test".into(),cmd[i].clone()))}"--bin"=>{i+=1;sel.push(("bin".into(),cmd[i].clone()))}"--lib"=>sel.push(("lib".into(),"".into())),"--bins"=>sel.push(("bin".into(),"".into())),"--tests"=>{sel.push(("lib".into(),"".into()));sel.push(("bin".into(),"".into()));sel.push(("test".into(),"".into()))}"--features"=>{i+=1;extra.extend(cmd[i].split(',').map(String::from))}"--no-default-features"=>nodef=true,"--locked"|"-q"|"--quiet"|"--offline"=>{},x if x.starts_with("--test=")=>sel.push(("test".into(),x[7..].into())),x if x.starts_with('-')=>bad.push(format!("option not read: {x}")),x=>fl.push(x.into())}}i+=1}
    let Some(p)=w.pk.get(&pk)else{bad.push(format!("no such package {pk:?}"));emit(&mut lines,&mut sus,&mut cnt,s.script.as_str(),n,&file,&old,&new,&exp,&cmd,&s.os,&s.job,&rs(&reach),"not checked",&bad,&why,"other",kind,&s.step,line,"");continue};
    let feat=|f:&str|if extra.iter().any(|x|x==f)||(!nodef&&p.feats.contains(f)){T::Y}else{T::N};
    if cmd.get(ci+1).map(String::as_str)==Some("build"){for q in 0..3{can[q]=T::Y}tested="(build)".into()}
    else{if sel.is_empty()&&s.own==false{bad.push("no --lib / --bin / --test".into())}
     for (k,nm) in &sel{if !nm.is_empty()&&!p.targets.iter().any(|t|t.kind==k&&&t.name==nm){bad.push(format!("no target --{k} {nm} in {pk}"))}}
     let mut pool:Vec<TestRef>=vec![];for t in &p.targets{if sel.is_empty()||sel.iter().any(|(k,nm)|t.kind==k&&(nm.is_empty()||&t.name==nm)){if let Some(v)=tests.get(&(pk.clone(),t.kind.into(),t.name.clone())){pool.extend(v.iter().cloned())}}}
     let run:Vec<&TestRef>=pool.iter().filter(|t|fl.is_empty()||fl.iter().any(|f|if exact{&t.path==f}else{t.path.contains(f.as_str())})).collect();
     let hit:Vec<&TestRef>=run.iter().copied().filter(|t|t.path.contains(&exp)).collect();
     if hit.is_empty(){judged=false;let anyw=allfn.get(exp.rsplit("::").next().unwrap());bad.push(format!("no such test in what the command runs ({} run; a fn of that name: {})",run.len(),anyw.map_or("nowhere".into(),|v|{let mut v=v.clone();v.dedup();v.truncate(3);v.join(",")})))}
     else{for q in 0..3{let mut best=T::N;for t in &hit{let mut v=T::Y;for c in &t.cfgs{v=and(v,cfg_eval(c,q,&feat,true))}for r in &t.req{v=and(v,feat(r))}
         let mut ig=t.attrs.iter().any(|x|{let x=x.trim();x=="ignore"||x.starts_with("ignore ")||x.starts_with("ignore=")});for at in &t.attrs{if let Some(r)=at.trim().strip_prefix("cfg_attr"){let r=r.trim().trim_start_matches('(').trim_end_matches(')');let mut d=0;let cut=r.char_indices().find(|(_,c)|{match c{'('=>d+=1,')'=>d-=1,_=>{}}d==0&&*c==','}).map(|x|x.0).unwrap_or(r.len());if r[cut..].contains("ignore")&&cfg_eval(&r[..cut],q,&feat,true)==T::Y{ig=true}}}
         if ig&&!inc_ign&&!only_ign{v=T::N}if only_ign&&!ig{v=T::N}if v==T::Y||(v==T::U&&best==T::N){best=v}}can[q]=best}
       tested=hit.iter().map(|t|format!("{}|{}|{}|{}",t.file.strip_prefix(&root).unwrap().display(),t.path,t.at,t.end)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(";");let _=&hit[0].target;run_targets=hit.iter().map(|t|t.target.clone()).collect();hitinfo=hit.iter().map(|t|(t.file.clone(),t.at,t.end)).collect();
       if (0..3).any(|q|can[q]!=T::Y){why.push(format!("test {}: cfg {}",hit[0].path,hit.iter().flat_map(|t|t.cfgs.iter().chain(t.attrs.iter().filter(|a|a.contains("ignore")))).filter(|c|c.as_str()!="test").cloned().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(" & ")))}
     }}
    if let (false,Some(h0))=(hitinfo.is_empty(),hitinfo.first()){let fp=norm(&root.join(&file));if file.ends_with(".rs"){let mut clo:BTreeSet<String>=BTreeSet::new();let mut st=vec![pk.clone()];while let Some(x)=st.pop(){if clo.insert(x.clone()){for (d,sec) in dep.get(&x).into_iter().flatten(){if x==pk||!sec.contains("dev-dependencies"){st.push(d.clone())}}}}
      let kinds:BTreeSet<String>=run_targets.iter().cloned().collect();let cxs=incl.get(&fp).cloned().unwrap_or_default();let ok=cxs.iter().any(|(t,_)|{let v:Vec<&str>=t.split('/').collect();if v[0]==pk{v[1]=="lib"||kinds.contains(&format!("{}:{}",v[1],v[2]))||(v[1]=="bin"&&kinds.iter().any(|k|k.starts_with("test:")))}else{clo.contains(v[0])&&v[1]=="lib"}});
      let tx=w.cache.get(&h0.0).and_then(|x|x.clone()).unwrap();let bn=fp.file_name().unwrap().to_string_lossy().to_string();if !ok{soft.push(format!("{}#{n}\t{}\t{} test names the file: {}",s.script,file,cmd.join(" "),tx.text.contains(&bn)));}}}
    // the edited text: compiled on which systems
    if hits==1&&file.ends_with(".rs"){let t=txt.as_ref().unwrap();let at=t.find(&old).unwrap();let fp=norm(&root.join(&file));if let (Some(cx),Some(sr))=(incl.get(&fp),w.cache.get(&fp).and_then(|x|x.clone())){let mut det=BTreeSet::new();
       // where inside the old text the change is
       let pre=old.bytes().zip(new.bytes()).take_while(|(a,b)|a==b).count();let at2=(at+pre).min(at+old.len().saturating_sub(1));let lead=old.len()-old.trim_start().len();let at2=at2.max(at+lead.min(old.len().saturating_sub(1)));
       for q in 0..3{let mut best=T::N;for (_,c) in cx{let mut v=T::Y;for e in c.cfgs.iter().chain(sr.cfg_at(at2).iter()).chain(sr.rt.iter().filter(|r|r.0<=at2&&at2<r.1).map(|r|&r.2)){let r=cfg_eval(e,q,&|_|T::Y,true);if r!=T::Y{det.insert(e.clone());}v=and(v,r)}if v==T::Y||(v==T::U&&best==T::N){best=v}}region[q]=best}
       if region!=[T::Y;3]&&hitinfo.iter().any(|(f,a,b)|{let tx=w.cache.get(f).and_then(|x|x.clone()).unwrap();let bn=format!("{}\"",fp.file_name().unwrap().to_string_lossy());let body=&tx.text[*a..*b];body.contains("include_str!(")&&body.contains(&bn)}){region=[T::Y;3];why.push("the test reads this source file as text (include_str!), so where the code is compiled does not matter".into())}
       if (0..3).any(|q|region[q]!=T::Y){why.push(format!("edited code: cfg {}",det.into_iter().collect::<Vec<_>>().join(" & ")))}}
      else if w.pk.values().any(|p|p.build.as_ref().map_or(false,|b|b==&fp)){why.push("edited file is a build.rs".into())}else{why.push("edited .rs file is in no module tree (read as text, or unused)".into())}}
   }else if cmd.first().map_or(false,|x|x=="node"){let sc=cmd.iter().find(|x|x.ends_with("js")).cloned().unwrap_or_default();match fs::read_to_string(root.join(&sc)){Ok(t)=>{let q=t.contains(&exp)||(t.contains("::")&&t.contains(exp.rsplit("::").next().unwrap()));if q{can=[T::Y;3]}else{judged=false;bad.push(format!("name {exp} not in {sc}"))}tested=sc}Err(_)=>{judged=false;bad.push(format!("no such file {sc}"))}}}
   else{let sc=cmd.iter().find(|x|x.contains('.')).cloned().unwrap_or_default();let sp=if s.script.contains("mainline"){format!("scripts/release/{sc}")}else{sc};match fs::read_to_string(root.join(&sp)){Ok(t)=>{if t.contains(&exp){can=[T::Y;3]}else{why.push(format!("name {exp} not written in {sp}"));judged=false}tested=sp}Err(_)=>{bad.push(format!("no such file {sp}"));judged=false}}}
   let r:[T;3]=[0,1,2].map(|q|and(can[q],region[q]));let over=ovr.iter().find(|o|s.script.ends_with(&o.0)&&(o.1=="*"||o.1==n.to_string())&&(o.2=="*"||exp.contains(&o.2)));
   let word=|r:&[T;3]|if r.contains(&T::U){"not checked"}else{match (r[0]==T::Y,r[1]==T::Y,r[2]==T::Y){(true,true,true)=>"any",(true,true,false)=>"unix",(false,true,false)=>"mac_only",(true,false,false)=>"linux_only",(false,false,true)=>"windows_only",(false,false,false)=>"nowhere",(true,false,true)=>"linux+windows",(false,true,true)=>"mac+windows"}};
   let v:&str=if let Some(o)=over{why.push(format!("read by hand: {}",o.4));&o.3}else if !judged{"not checked"}else{word(&r)};if v=="nowhere"{bad.push(format!("no system has both the test ({}) and the edited code ({})",word(&can),word(&region)))}
   if judged&&word(&can)!=word(&region)&&word(&region)!="any"{why.push(format!("test {} / edited code {}",word(&can),word(&region)))}
   let pkg_of=w.pk.iter().filter(|(_,p)|norm(&root.join(&file)).starts_with(&p.dir)).max_by_key(|(_,p)|p.dir.as_os_str().len()).map(|x|x.0.clone()).unwrap_or_default();
   let class=if file.starts_with("apps/web/")||cmd.first().map_or(false,|x|x=="node"){"page"}else if mainset.contains(&pkg_of){"main"}else{"other"};
   skipn.push(format!("{}\t{n}\t{v}\t{}\t{}\t{tested}",s.script,s.os,rs(&reach)));
   emit(&mut lines,&mut sus,&mut cnt,s.script.as_str(),n,&file,&old,&new,&exp,&cmd,&s.os,&s.job,&rs(&reach),v,&bad,&why,class,kind,&s.step,line,&pkg_of);
  }}
 fs::write(out.join("LIST2.jsonl"),lines.join("\n")+"\n").unwrap();fs::write(out.join("CONTROLS2.jsonl"),ctl.join("\n")+"\n").unwrap();fs::write(out.join("out/suspects.tsv"),sus.join("\n")+"\n").unwrap();fs::write(out.join("out/tests.tsv"),skipn.join("\n")+"\n").unwrap();fs::write(out.join("out/other-calls.tsv"),odd.join("\n")+"\n").unwrap();
 fs::write(out.join("out/soft.tsv"),soft.join("\n")+"\n").unwrap();
 println!("knives {} controls {} suspects {}",lines.len(),ctl.len(),sus.len());for (k,v) in cnt{println!("{k}\t{v}")}
}
#[allow(clippy::too_many_arguments)]
fn emit(lines:&mut Vec<String>,sus:&mut Vec<String>,cnt:&mut BTreeMap<String,usize>,script:&str,n:usize,file:&str,old:&str,new:&str,exp:&str,cmd:&[String],os:&str,job:&str,reached:&str,can:&str,bad:&[String],why:&[String],class:&str,kind:&str,step:&str,line:usize,pkg:&str){
 for b in bad{sus.push(format!("{script}#{n}\t{b}"))}
 let mut w:Vec<String>=bad.iter().map(|b|format!("SUSPECT: {b}")).collect();w.extend(why.iter().cloned());
 lines.push(format!("{{\"script\":{},\"n\":{n},\"line\":{line},\"file\":{},\"old\":{},\"new\":{},\"expect_fail\":{},\"cmd\":[{}],\"os_header\":{},\"job\":{},\"reached\":{reached},\"can_run\":{},\"why\":{},\"class\":{},\"kind\":{},\"cmd_kind\":{},\"crate\":{}{}}}",esc(script),esc(file),esc(old),esc(new),esc(exp),cmd.iter().map(|x|esc(x)).collect::<Vec<_>>().join(","),esc(os),esc(job),esc(can),esc(&w.join("; ")),esc(class),esc(kind),esc(cmd.iter().find(|x|x.as_str()!="timeout"&&x.as_str()!="900").map_or("",|x|x)),esc(pkg),if step.is_empty(){String::new()}else{format!(",\"step\":{}",esc(step))}));
 for k in [format!("kind {kind}"),format!("class {class}"),format!("reached {reached}"),format!("can_run {can}")]{*cnt.entry(k).or_insert(0)+=1}}
