// For every named test: platform words in its body, or in functions of the same file (or tests/support) that it calls (two levels).
use std::{collections::*,fs};
fn main(){let a:Vec<String>=std::env::args().collect();let root=&a[1];let pats=["new(\"/bin/sh\")","new(\"sh\")","new(\"bash\")","PermissionsExt","/bin/sleep","SKIP","skip:","skipped","cfg!(","consts::OS","codesign","sandbox-exec","launchctl","zsh","osascript","/usr/bin/security","\"security\"","swift","xcrun","powershell","/proc/","systemctl","\"bwrap","id -u","geteuid","getuid","/opt/homebrew","Library/","\"sw_vers","dscl","otool","\"lsof","\"ps\"","\"flock","\"python3","\"node\"","\"git\"","\"bash\"","\"jq\"","\"openssl","\"ssh","\"tar\"","#[cfg"];
 let mut n:BTreeMap<(String,String),(usize,usize,usize)>=BTreeMap::new();
 for l in fs::read_to_string(&a[2]).unwrap().lines(){let c:Vec<&str>=l.split('\t').collect();for t in c[5].split(';'){let p:Vec<&str>=t.split('|').collect();if p.len()==4{let e=n.entry((p[0].into(),p[1].into())).or_insert((p[2].parse().unwrap(),p[3].parse().unwrap(),0));e.2+=1}}}
 let mut cache:HashMap<String,(String,HashMap<String,String>)>=HashMap::new();
 for ((f,t),(s,e,k)) in &n{let en=cache.entry(f.clone()).or_insert_with(||{let x=fs::read_to_string(format!("{root}/{f}")).unwrap();let mut m=HashMap::new();
    let mut add=|x:&str|{let mut from=0;while let Some(i)=x[from..].find("fn "){let i=from+i;from=i+3;let nm:String=x[i+3..].chars().take_while(|c|c.is_alphanumeric()||*c=='_').collect();if nm.is_empty(){continue}let ls=x[..i].rfind('\n').map_or(0,|p|p+1);let ind=x[ls..].len()-x[ls..].trim_start_matches(' ').len();let endm=format!("\n{}}}",&" ".repeat(ind));let en=x[i..].find(&endm).map_or(x.len(),|p|i+p);let pre=x[..ls].trim_end().rsplit('\n').next().unwrap_or("");m.entry(nm).or_insert_with(||format!("{pre}\n{}",&x[ls..en]));}};
    add(&x);(x.clone(),m)});
  let body=&en.0[*s..*e];let mut out=BTreeSet::new();for p in pats{if body.contains(p){out.insert(format!("B:{p}"));}}
  let mut seen=HashSet::new();let mut q=vec![(body.to_string(),0)];while let Some((b,d))=q.pop(){if d>=3{continue}let mut w=String::new();for c in b.chars(){if c.is_alphanumeric()||c=='_'{w.push(c)}else{if c=='('&&!w.is_empty()&&seen.insert(w.clone()){if let Some(x)=en.1.get(&w){for p in ["SKIP","cfg!(","consts::OS","new(\"/bin/sh\")","new(\"sh\")","new(\"bash\")","/usr/bin/","/bin/sleep","PermissionsExt"]{if x.contains(p){out.insert(format!("H:{w}:{p}"));}}q.push((x.clone(),d+1))}}w.clear()}}}
  if !out.is_empty(){println!("{f}\t{t}\t{k}\t{}",out.into_iter().collect::<Vec<_>>().join(" "))}}
}
