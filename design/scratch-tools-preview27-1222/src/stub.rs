// Stand-in for every outside program a knife script calls: writes down its arguments, runs nothing.
use std::io::Write;
fn esc(s: &str) -> String { let mut o=String::from("\""); for c in s.chars() { match c { '"'=>o.push_str("\\\""), '\\'=>o.push_str("\\\\"), '\n'=>o.push_str("\\n"), '\t'=>o.push_str("\\t"), '\r'=>o.push_str("\\r"), c if (c as u32)<0x20 || c as u32==0x7f =>o.push_str(&format!("\\u{:04x}",c as u32)), c=>o.push(c)} } o.push('"'); o }
fn main(){
  let a: Vec<String> = std::env::args_os().map(|x| x.into_string().unwrap_or_else(|b| format!("NOT-UTF8:{}", b.to_string_lossy()))).collect();
  let p = a[0].rsplit('/').next().unwrap_or("").to_string();
  let v = |k:&str| std::env::var(k).unwrap_or_default();
  let args = &a[1..];
  let rec = v("KREC");
  let line = format!("{{\"p\":{},\"l\":{},\"cwd\":{},\"a\":[{}]}}\n", esc(&p), esc(&v("KLINE")), esc(&std::env::current_dir().map(|d|d.display().to_string()).unwrap_or_default()), args.iter().map(|s|esc(s)).collect::<Vec<_>>().join(","));
  if rec.is_empty() { eprintln!("stub: no KREC"); std::process::exit(99) }
  std::fs::OpenOptions::new().create(true).append(true).open(&rec).and_then(|mut f| f.write_all(line.as_bytes())).unwrap_or_else(|e| { eprintln!("stub: {e}"); std::process::exit(98) });
  if p=="git" && args.iter().any(|x| x=="--show-toplevel") { println!("{}", v("PWD")); return }
  if p=="python3" && v("PY_C")=="1" && args.len()>2 && args[0]=="-I" && args[1]=="-c" { use std::os::unix::process::CommandExt; let e=std::process::Command::new("/usr/bin/python3").args(args).exec(); eprintln!("{e}"); std::process::exit(97) }
  let has = |s:&str| args.iter().any(|x| x.ends_with(s));
  if p=="uname" { match args.first().map(String::as_str) { None|Some("-s")=>println!("{}", v("FAKE_UNAME")), Some("-m")=>println!("{}", if v("FAKE_UNAME")=="Darwin" {"arm64"} else {"x86_64"}), Some("-r")=>println!("1.0"), _=>println!("{}", v("FAKE_UNAME")) } return }
  if p.starts_with("python") && (has("knife.py")||has("knife-build.py")) {
    // the one negative arm the scripts expect to miss (rc 1): knives-errorcode.sh E0
    if has("knife-build.py") && args.iter().any(|x| x.contains("ErrorCode::ALL.len() as u8")) { println!("KNIFE-BUILD x: MISSES"); std::process::exit(1) }
    println!("KNIFE x: BITES rc=101 failed=['x']"); return }
  if let Ok(o)=std::env::var(format!("STUB_OUT_{}", p.replace(['-','.'],"_"))) { println!("{o}") }
  if let Ok(o)=std::env::var(format!("STUB_RC_{}", p.replace(['-','.'],"_"))) { std::process::exit(o.parse().unwrap_or(0)) }
}
