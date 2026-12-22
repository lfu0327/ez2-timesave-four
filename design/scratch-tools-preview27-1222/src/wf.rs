// Small reader of workflow files: writes the run block of every step to <out>/<file>_<job>_<n>.sh and one tab line per step.
// Only what these files use: jobs at 2 spaces, steps as "- " items, `key: value`, block scalars `|`.
use std::fs;
fn ind(l:&str)->usize{l.len()-l.trim_start().len()}
fn main(){
  let a:Vec<String>=std::env::args().collect(); let out=&a[1];
  for f in &a[2..] {
    let t=fs::read_to_string(f).unwrap(); let ls:Vec<&str>=t.lines().collect(); let base=f.rsplit('/').next().unwrap();
    let (mut job,mut in_jobs,mut i)=(String::new(),false,0); let mut runs_on=String::new(); let mut job_if=String::new();
    let mut steps:Vec<(String,String,String,String,String,usize,Vec<String>,String)>=vec![]; // job,name,if,shell,run line..., env
    let mut step_ind=usize::MAX;
    while i<ls.len(){
      let l=ls[i]; let tr=l.trim_start(); let n=ind(l);
      if tr.is_empty()||tr.starts_with('#'){i+=1;continue}
      if n==0{in_jobs=l.starts_with("jobs:");i+=1;continue}
      if in_jobs&&n==2&&tr.ends_with(':'){job=tr.trim_end_matches(':').into();runs_on.clear();job_if.clear();step_ind=usize::MAX;i+=1;continue}
      if in_jobs&&n==4&&tr.starts_with("steps:"){step_ind=0;i+=1;continue}
      if in_jobs&&n==4&&tr.starts_with("runs-on:"){runs_on=tr[8..].trim().into()}
      if in_jobs&&n==4&&tr.starts_with("if:"){job_if=tr[3..].trim().into()}
      if step_ind!=usize::MAX && n<=4 {step_ind=usize::MAX}
      if step_ind==usize::MAX{i+=1;continue}
      let (mut kv,mut kn)=(tr,n);
      if let Some(r)=tr.strip_prefix("- "){ if step_ind==0{step_ind=n} if n==step_ind{steps.push((job.clone(),String::new(),String::new(),String::new(),format!("{} | job_if {}",runs_on,job_if),0,vec![],String::new()));} kv=r;kn=n+2; }
      if kn==step_ind+2 { if let Some((k,v))=kv.split_once(':'){ let s=steps.last_mut().unwrap(); let v=v.trim();
        // block scalar?
        let block=v.starts_with('|')||v.starts_with('>');
        let mut body=vec![]; let l0=i+2; let mut j=i+1;
        if block { while j<ls.len()&&(ls[j].trim().is_empty()||ind(ls[j])>kn){body.push(ls[j]);j+=1} let m=body.iter().filter(|x|!x.trim().is_empty()).map(|x|ind(x)).min().unwrap_or(0); let b:Vec<String>=body.iter().map(|x|if x.len()>=m{x[m..].to_string()}else{String::new()}).collect();
          if k=="run"{s.5=l0; s.6=b; if v.starts_with('>'){s.7=format!("FOLDED {}",s.7)}} else if k=="if"{s.2=b.join(" ")} i=j; continue }
        match k{"name"=>s.1=v.into(),"if"=>s.2=v.into(),"shell"=>s.3=v.into(),"run"=>{s.5=i+1;s.6=vec![v.into()]},_=>{}}
      }}
      i+=1;
    }
    for (n,s) in steps.iter().enumerate(){ if s.6.is_empty(){continue}
      let p=format!("{}/{}_{}_{:03}.sh",out,base,s.0,n); fs::write(&p,s.6.join("\n")+"\n").unwrap();
      println!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",p,f,s.0,s.5,s.1,s.2,s.3,s.4); }
  }
}
