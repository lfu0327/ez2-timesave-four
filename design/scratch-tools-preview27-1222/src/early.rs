use std::{collections::*,fs};
fn main(){let a:Vec<String>=std::env::args().collect();let mut n:BTreeMap<(String,usize,usize),(String,usize)>=BTreeMap::new();
 for l in fs::read_to_string(&a[2]).unwrap().lines(){let c:Vec<&str>=l.split('\t').collect();for t in c[5].split(';'){let p:Vec<&str>=t.split('|').collect();if p.len()==4{n.entry((p[0].into(),p[2].parse().unwrap(),p[3].parse().unwrap())).or_insert((p[1].into(),0)).1+=1}}}
 for ((f,s,e),(t,k)) in &n{let x=fs::read_to_string(format!("{}/{f}",a[1])).unwrap();let b=&x[*s..*e];
  // `return;` / `return }` in the test's own body, not inside a closure, thread or async block
  let mut fr=0;while let Some(i)=b[fr..].find("return"){let i=fr+i;fr=i+6;let r=b[i+6..].trim_start();if !(r.starts_with(';')||r.starts_with('}')||r.starts_with("eprintln")||r.starts_with("println")){continue}
   let mut st=i.saturating_sub(230);while !b.is_char_boundary(st){st+=1}println!("## {f}\t{t}\tx{k}\n{}return",&b[st..i]);}}}
