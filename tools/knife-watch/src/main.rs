//! knife-watch:在引擎外面看著跑刀。照安全席 12-23 00:54 的條件:
//! 沒咬到、連續 3 支不同測試沒跑成、基準紅了,就停下**自己開的**那幾個;
//! 離上一次綠的基準超過 10 分鐘的 BIT 不算;頁面批 22:50 到 00:10 不跑。
//! 不改引擎,不自己判咬不咬。引擎 743dd662f2 不會自己停,也不會照 10 分鐘重查基準
//! (runner.rs 的 run_batch_in:下一把指令相同就跳過)。
//!
//!   knife-watch run --xtask X --repo R --commit C --host H --out 夾 [--pages] [--streams 3] 批.sh…
//!   knife-watch same A.jsonl B.jsonl          兩種跑法逐把一樣嗎
//!   knife-watch total --plan 計畫.json --lists lists/after-swap [--unused 沒用過的台] 全部編號.txt 夾…   以總單子逐把對;基準紅過的要咬到兩次才算
//!   knife-watch why --want lists/after-swap/want-<前8碼>.tsv 夾…   頁面刀紅的那一條是不是刀檔寫的那一條(看 why.rs)
//!   knife-watch cut …                         換了提交,照舊單子重排(看 cut.rs)
//!   knife-watch go / status …                 一台 Mac 的整串(看 go.rs)
//!
//! 結束碼:0 全部咬到而且都算數;1 有的不算;2 用法或讀檔錯;3 中途停了。
mod cut;
mod go;
mod json;
mod more;
mod rest;
mod rules;
mod why;

use rules::{Live, Stop};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// 引擎放在自己工作夾裡的記號檔(runner.rs 的 MARKER_FILE)。
const MARKER: &str = ".aib-knife-root";
/// 這一趟自己的引擎建了哪些工作夾,一行一個。只清這裡面的。
const MINE: &str = "roots-mine.txt";

type R<T> = Result<T, String>;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = match a.first().map(String::as_str) {
        Some("run") => run(&a[1..]),
        Some("same") if a.len() == 3 => same(&a[1], &a[2]),
        Some("total") => {
            let (mut plan, mut unused, mut lists, mut i) = (None, "", None, 1);
            while let [k, v, ..] = &a[i.min(a.len())..] {
                match k.as_str() {
                    "--plan" => plan = Some(v.as_str()),
                    "--unused" => unused = v,
                    "--lists" => lists = Some(Path::new(v)),
                    _ => break,
                }
                i += 2;
            }
            match &a[i.min(a.len())..] {
                [ids, dirs @ ..] if !dirs.is_empty() => {
                    total(ids, dirs, plan, unused, lists)
                }
                _ => Err(
                    "total --plan 計畫.json --lists 名單的夾 [--unused 沒用過的台] 總單子 夾…"
                        .into(),
                ),
            }
        }
        Some("cut") => cut::cut(&a[1..]),
        Some("other") => cut::other(&a[1..]),
        Some("first") => cut::first(&a[1..]),
        Some("go") => go::go(&a[1..]),
        Some("status") => go::status(&a[1..]),
        Some("more") => more::more(&a[1..]),
        Some("why") => why::why(&a[1..]),
        Some("rest-look") if a.len() == 2 => rest::look(Path::new(&a[1])),
        Some("rest") => rest::rest(&a[1..]),
        _ => Err(
            "用法看檔頭:run / same / total / cut / other / first / go / status / rest / rest-look / more / why"
                .into(),
        ),
    };
    std::process::exit(r.unwrap_or_else(|e| {
        eprintln!("STOP {e}");
        2
    }));
}

fn read(p: &Path) -> R<String> {
    fs::read_to_string(p).map_err(|e| format!("{}:{e}", p.display()))
}
fn abs(p: &str) -> R<PathBuf> {
    std::path::absolute(p).map_err(|e| format!("{p}:{e}"))
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
fn clock() -> String {
    let t = (now() + 8 * 3600) % 86400;
    format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
}

#[derive(Clone)]
pub struct Job {
    xtask: PathBuf,
    repo: PathBuf,
    commit: String,
    host: String,
    out: PathBuf,
    pages: bool,
    /// 有這個檔就停下自己開的;檔裡寫為什麼
    stop: Option<PathBuf>,
    /// 到了頁面批不能跑的時段:true = 收尾結束,false = 等到 00:10
    quit_at_pause: bool,
}

#[derive(Default)]
struct Shared {
    /// 正在跑的(我們自己開的):批名 → 程序編號
    kids: BTreeMap<String, u32>,
    /// 確定是自己開的引擎建的工作夾
    roots: BTreeSet<PathBuf>,
    why: Option<String>,
}

/// 一把刀這一次的結果。why 空的 = 咬到而且算數。
#[derive(Debug, Clone, PartialEq)]
struct Res {
    batch: String,
    knife: String,
    why: &'static str,
}
const WHY: [&str; 8] = [
    "",
    "離綠的基準太久",
    "沒咬到",
    "紅在別處",
    "逾時",
    "沒跑成",
    "沒有列",
    "只紅在量時間",
];

struct Done {
    name: String,
    /// 頁面批:後面那一次基準是綠的嗎;還沒查就是 false
    tail: Option<bool>,
}

fn run(a: &[String]) -> R<i32> {
    let mut o: BTreeMap<&str, &str> = BTreeMap::new();
    let (mut lists, mut pages, mut i) = (Vec::new(), false, 0);
    while i < a.len() {
        match a[i].as_str() {
            "--pages" => pages = true,
            k @ ("--xtask" | "--repo" | "--commit" | "--host" | "--out" | "--streams") => {
                i += 1;
                o.insert(k, a.get(i).ok_or(format!("{k} 後面少東西"))?);
            }
            k if k.starts_with("--") => return Err(format!("不認得 {k}")),
            f => lists.push(PathBuf::from(f)),
        }
        i += 1;
    }
    let need = |k: &str| o.get(k).copied().ok_or(format!("少 {k}"));
    let j = Arc::new(Job {
        xtask: abs(need("--xtask")?)?,
        repo: abs(need("--repo")?)?,
        commit: need("--commit")?.to_owned(),
        host: need("--host")?.to_owned(),
        out: abs(need("--out")?)?,
        pages,
        stop: None,
        quit_at_pause: false,
    });
    let streams: usize = o
        .get("--streams")
        .map_or(Ok(1), |s| s.parse())
        .map_err(|_| "--streams 不是數字")?;
    if j.commit.len() != 40 || !j.commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("--commit 要完整 40 碼".into());
    }
    if lists.is_empty() {
        return Err("沒有給批".into());
    }
    let (why, res) = pass(&j, &lists, streams)?;
    Ok(match why {
        Some(_) => 3,
        None => i32::from(res.iter().any(|r| !r.why.is_empty())),
    })
}

/// 跑一趟:先全部排好、核過把數,才開始跑。回(中途為什麼停, 每一把的結果)。
fn pass(j: &Arc<Job>, lists: &[PathBuf], streams: usize) -> R<(Option<String>, Vec<Res>)> {
    if streams == 0 || streams > 3 || (streams > 1 && !j.pages) {
        return Err("只有頁面批可以同時跑,最多 3 批(安全席:要編譯的刀一次一批)".into());
    }
    fs::create_dir_all(&j.out).map_err(|e| format!("{}:{e}", j.out.display()))?;
    let mut names = Vec::new();
    for l in lists {
        let l = std::path::absolute(l).map_err(|e| e.to_string())?;
        let n = l
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("批名看不懂")?
            .to_owned();
        let want: BTreeSet<String> = read(&l.with_extension("ids"))?
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        plan(j, &n, Some(&l), Some(&want))?;
        names.push(n);
    }
    println!("{} 排好 {} 批,開始", clock(), names.len());
    let before = roots();
    let sh = Arc::new(Mutex::new(Shared {
        roots: before,
        ..Shared::default()
    }));
    let queue = Arc::new(Mutex::new(
        names.into_iter().collect::<std::collections::VecDeque<_>>(),
    ));
    let done: Arc<Mutex<Vec<Done>>> = Arc::default();
    let hs: Vec<_> = (0..streams)
        .map(|s| {
            let (j, sh, queue, done) = (j.clone(), sh.clone(), queue.clone(), done.clone());
            std::thread::spawn(move || {
                if let Err(e) = stream(&j, s + 1, &sh, &queue, &done) {
                    stop_all(&sh, &e);
                }
            })
        })
        .collect();
    for h in hs {
        if h.join().is_err() {
            stop_all(&sh, "監看程式自己出錯");
        }
    }
    let why = sh.lock().map_err(|_| "鎖壞了")?.why.clone();
    clean(&j.out.join(MINE));
    let done = done.lock().map_err(|_| "鎖壞了")?;
    let res = report(j, &done, why.as_deref())?;
    Ok((why, res))
}

/// 一條線:一批接一批。頁面批用下一批開頭的基準,當上一批的批尾檢查。
fn stream(
    j: &Job,
    no: usize,
    sh: &Mutex<Shared>,
    queue: &Mutex<std::collections::VecDeque<String>>,
    done: &Mutex<Vec<Done>>,
) -> R<()> {
    let mut last: Option<String> = None;
    loop {
        if stopped(sh) {
            return Ok(());
        }
        let quit = j.pages && j.quit_at_pause && rules::page_wait(now()).is_some();
        if j.pages && !quit {
            while let Some(s) = rules::page_wait(now()) {
                if stopped(sh) {
                    return Ok(());
                }
                println!(
                    "{} 第 {no} 條等到 00:10 再跑頁面批,還有 {} 分",
                    clock(),
                    s / 60 + 1
                );
                std::thread::sleep(Duration::from_secs(s.min(600)));
            }
        }
        let next = if quit {
            None
        } else {
            queue.lock().map_err(|_| "鎖壞了")?.pop_front()
        };
        let Some(n) = next else {
            // 最後一批的批尾:拿它的第一把再開一次,只用引擎開頭那次基準
            if let (true, Some(l)) = (j.pages, &last) {
                let t = format!("tail-{no}");
                one_knife(j, l, &t)?;
                let green = one(j, &t, sh)?;
                mark(done, l, green)?;
            }
            return Ok(());
        };
        let green = one(j, &n, sh)?;
        if let Some(l) = &last {
            mark(done, l, green)?;
        }
        done.lock().map_err(|_| "鎖壞了")?.push(Done {
            name: n.clone(),
            tail: j.pages.then_some(false),
        });
        last = Some(n);
    }
}

fn mark(done: &Mutex<Vec<Done>>, name: &str, green: bool) -> R<()> {
    if let Some(d) = done
        .lock()
        .map_err(|_| "鎖壞了")?
        .iter_mut()
        .find(|d| d.name == name)
    {
        if d.tail.is_some() {
            d.tail = Some(green);
        }
    }
    Ok(())
}

fn stopped(sh: &Mutex<Shared>) -> bool {
    sh.lock().map_or(true, |s| s.why.is_some())
}

/// 乾淨環境:會指到真資料的、會蓋掉編譯設定的都拿掉。
fn engine(j: &Job, exe: &Path) -> Command {
    let mut c = Command::new(exe);
    for (k, _) in std::env::vars_os() {
        let n = k.to_string_lossy().to_ascii_uppercase();
        if n == "CARGO_BUILD_JOBS" {
            continue; // 同時編幾個,不影響結果
        }
        if [
            "EZ2_",
            "AIB_",
            "AIBD_",
            "AIB27K_",
            "XDG_",
            "CLAUDE_",
            "GIT_",
            "CARGO_BUILD_",
            "CARGO_PROFILE_",
        ]
        .iter()
        .any(|p| n.starts_with(p))
            || [
                "TZ",
                "CODEX_HOME",
                "COPILOT_HOME",
                "GH_TOKEN",
                "CARGO_ENCODED_RUSTFLAGS",
                "RUSTC_WRAPPER",
                "CARGO_TARGET_DIR",
            ]
            .contains(&n.as_str())
        {
            c.env_remove(k);
        }
    }
    c.env("RUSTFLAGS", "-D warnings")
        .current_dir(&j.repo)
        .stdin(Stdio::null());
    c
}

fn plan(j: &Job, name: &str, list: Option<&Path>, want: Option<&BTreeSet<String>>) -> R<()> {
    let d = j.out.join(name);
    fs::create_dir(&d).map_err(|e| format!("{}:{e}(已經有就不蓋)", d.display()))?;
    let p = d.join("plan.json");
    let o = engine(j, &j.xtask)
        .args([
            "knife-fleet",
            "plan",
            "--commit",
            &j.commit,
            "--os",
            "macos",
        ])
        .args(["--hosts", &format!("{}:macos", j.host)])
        .args(
            list.map(|l| [std::ffi::OsStr::new("--subset"), l.as_os_str()])
                .into_iter()
                .flatten(),
        )
        .arg("--out")
        .arg(&p)
        .output()
        .map_err(|e| format!("引擎開不了:{e}"))?;
    if !o.status.success() {
        return Err(format!(
            "{name} 排不出來:{}",
            String::from_utf8_lossy(&o.stderr)
        ));
    }
    let got: BTreeSet<String> = rules::read_plan(&read(&p)?)?.into_keys().collect();
    if want.is_some_and(|w| *w != got) {
        return Err(format!("{name}:計畫和單子的刀不一樣"));
    }
    Ok(())
}

/// 從一批的單子拿第一把,做成只有一把的批。
fn one_knife(j: &Job, from: &str, name: &str) -> R<()> {
    let p = rules::read_plan(&read(&j.out.join(from).join("plan.json"))?)?;
    let first = p
        .keys()
        .find(|k| !k.contains('-'))
        .ok_or("那一批沒有刀")?
        .clone();
    let t = cut::render(
        &json::parse(&read(&j.out.join(from).join("plan.json"))?)?,
        std::slice::from_ref(&first),
    )?;
    let l = j.out.join(format!("{name}.sh"));
    fs::write(&l, t).map_err(|e| e.to_string())?;
    plan(j, name, Some(&l), Some(&BTreeSet::from([first])))
}

/// 跑一批,看著它印的字。回:開頭的基準是不是綠的。
fn one(j: &Job, name: &str, sh: &Mutex<Shared>) -> R<bool> {
    let d = j.out.join(name);
    let plan = rules::read_plan(&read(&d.join("plan.json"))?)?;
    let log = fs::File::create(d.join("run.out")).map_err(|e| e.to_string())?;
    let mut c = engine(j, &j.xtask);
    c.args(["knife-fleet", "run", "--repo", ".", "--host", &j.host])
        .arg("--plan")
        .arg(d.join("plan.json"))
        .arg("--ledger")
        .arg(d.join("ledger.jsonl"))
        .args(["--run-id", &format!("{name}-{}", j.host)])
        .stdout(Stdio::piped())
        .stderr(log.try_clone().map_err(|e| e.to_string())?);
    let mut kid: Child;
    {
        // 開和登記同一把鎖,停的時候才不會漏掉剛開的
        let mut s = sh.lock().map_err(|_| "鎖壞了")?;
        if s.why.is_some() {
            return Ok(false);
        }
        kid = c.spawn().map_err(|e| format!("引擎開不了:{e}"))?;
        s.kids.insert(name.to_owned(), kid.id());
    }
    println!("{} {name} 開始,{} 把", clock(), plan.len());
    let (mut live, mut log) = (Live::default(), log);
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    if let Some(out) = kid.stdout.take() {
        std::thread::spawn(move || {
            for l in BufReader::new(out).split(b'\n').map_while(Result::ok) {
                if tx.send(String::from_utf8_lossy(&l).into_owned()).is_err() {
                    return;
                }
            }
        });
    }
    // 引擎結束了就算完,不等還握著輸出的別的程式
    let mut st = None;
    let mut looked = std::time::Instant::now();
    loop {
        // 引擎一直印字時也要看得到有人要求停
        if looked.elapsed() >= Duration::from_secs(1) {
            looked = std::time::Instant::now();
            note_roots(j, sh)?;
            if let Some(w) = j.stop.as_deref().and_then(|p| fs::read_to_string(p).ok()) {
                stop_all(sh, w.trim());
            }
        }
        match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(l) => {
                writeln!(log, "{l}").map_err(|e| e.to_string())?;
                if let Some(s) = live.line(&l, &plan) {
                    let w = match s {
                        Stop::Survived(k) => format!("{name}:{k} 沒咬到"),
                        Stop::ThreeNotRun(t) => {
                            format!("{name}:連續太多把沒跑成:{}", t.join("、"))
                        }
                        Stop::BaselineRed(k) => format!("{name}:{k} 的基準紅了"),
                    };
                    stop_all(sh, &w);
                }
            }
            Err(e) => {
                if st.is_some() {
                    break;
                }
                // 收屍和從名單拿掉用同一把鎖:編號放掉以後就不會再去停它
                let mut s = sh.lock().map_err(|_| "鎖壞了")?;
                st = kid.try_wait().map_err(|e| e.to_string())?;
                if st.is_some() {
                    s.kids.remove(name);
                }
                drop(s);
                if e == std::sync::mpsc::RecvTimeoutError::Disconnected {
                    std::thread::sleep(Duration::from_millis(200));
                }
            }
        }
    }
    let st = st.map_or("?".to_owned(), |s| s.to_string());
    println!("{} {name} 結束 {st}", clock());
    let rows = ledger(&d)?;
    Ok(rows.first().is_some_and(|r| r.base > 0.0))
}

fn ledger(d: &Path) -> R<Vec<rules::Row>> {
    let p = d.join("ledger.jsonl");
    if !p.exists() {
        return Ok(Vec::new());
    }
    let t = read(&p)?;
    // 斷電時最後一行可能只寫一半:沒有換行的那一行不算
    let whole = t.rfind('\n').map_or("", |i| &t[..=i]);
    rules::read_ledger(whole).map_err(|e| format!("{}:{e}", p.display()))
}

/// 這一批裡基準紅過的指令。
fn red_in(d: &Path, plan: &BTreeMap<String, rules::Knife>) -> BTreeSet<Vec<String>> {
    let t = fs::read(d.join("run.out")).unwrap_or_default();
    rules::reds(&String::from_utf8_lossy(&t), plan)
}

fn stop_all(sh: &Mutex<Shared>, why: &str) {
    let mut s = match sh.lock() {
        Ok(s) => s,
        Err(e) => e.into_inner(),
    };
    if s.why.is_none() {
        println!("{} 停:{why}", clock());
        s.why = Some(why.to_owned());
    }
    for (n, p) in &s.kids {
        println!("{} 停下自己開的 {n}(程序 {p})", clock());
        kill_tree(*p);
    }
}

/// 引擎沒有接停止的訊號,所以連它開的測試一起停。先凍住,再列一次子孫,列到沒有新的才停。
#[cfg(unix)]
fn kill_tree(root: u32) {
    let send = |sig: &str, ids: &BTreeSet<u32>| {
        for p in ids {
            let _ = Command::new("/bin/kill")
                .args([sig, &p.to_string()])
                .stderr(Stdio::null())
                .status();
        }
    };
    let mut all = BTreeSet::from([root]);
    for _ in 0..20 {
        send("-STOP", &all);
        let Ok(o) = Command::new("ps")
            .args(["-axww", "-o", "pid=,ppid="])
            .output()
        else {
            break;
        };
        let t = String::from_utf8_lossy(&o.stdout).into_owned();
        let pairs: Vec<(u32, u32)> = t
            .lines()
            .filter_map(|l| {
                let mut w = l.split_whitespace();
                Some((w.next()?.parse().ok()?, w.next()?.parse().ok()?))
            })
            .collect();
        let n = all.len();
        loop {
            let m = all.len();
            for (p, pp) in &pairs {
                if all.contains(pp) {
                    all.insert(*p);
                }
            }
            if all.len() == m {
                break;
            }
        }
        if all.len() == n {
            break;
        }
    }
    send("-KILL", &all);
}

#[cfg(windows)]
fn kill_tree(root: u32) {
    let _ = Command::new("taskkill")
        .args(["/T", "/F", "/PID", &root.to_string()])
        .status();
}

/// 暫存夾裡引擎的工作夾。
fn roots() -> BTreeSet<PathBuf> {
    fs::read_dir(std::env::temp_dir())
        .map(|d| {
            d.flatten()
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .strip_prefix("aib-knife-root-")
                        .is_some_and(|t| t.len() == 16 && t.bytes().all(|b| b.is_ascii_hexdigit()))
                })
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default()
}

/// 新出現的工作夾,只有在這台沒有別人的引擎在跑時才認得出是自己的;認不出就不記,也就不會清。
fn note_roots(j: &Job, sh: &Mutex<Shared>) -> R<()> {
    let mut s = sh.lock().map_err(|_| "鎖壞了")?;
    let new: Vec<PathBuf> = roots().difference(&s.roots).cloned().collect();
    if new.is_empty() {
        return Ok(());
    }
    let kids: BTreeSet<u32> = s.kids.values().copied().collect();
    if only_ours(&kids) {
        let t: String = new.iter().map(|p| format!("{}\n", p.display())).collect();
        go::append(&j.out.join(MINE), &t)?;
    }
    s.roots.extend(new);
    Ok(())
}

/// 這台現在跑著的引擎都是自己開的嗎。看不到程序清單就當作不是。
fn only_ours(kids: &BTreeSet<u32>) -> bool {
    let Ok(o) = Command::new("ps")
        .args(["-axww", "-o", "pid=,ppid=,comm="])
        .output()
    else {
        return false;
    };
    let t = String::from_utf8_lossy(&o.stdout).into_owned();
    let rows: Vec<(u32, u32, &str)> = t
        .lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let (p, pp) = (w.next()?.parse().ok()?, w.next()?.parse().ok()?);
            Some((p, pp, w.next()?.rsplit('/').next()?))
        })
        .collect();
    !rows.is_empty()
        && rows
            .iter()
            .filter(|(_, _, c)| ["aib-xtask", "aib-knife"].contains(c))
            .all(|(p, pp, _)| kids.contains(p) || kids.contains(pp))
}

/// 被停掉的引擎來不及清自己的工作夾。只清記下來是自己的、裡面的記號和夾名對得上的。
fn clean(list: &Path) {
    let Ok(t) = fs::read_to_string(list) else {
        return;
    };
    let there = roots();
    for p in t.lines().map(PathBuf::from) {
        let tok = p
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix("aib-knife-root-"))
            .filter(|t| t.len() == 16 && t.bytes().all(|b| b.is_ascii_hexdigit()));
        let Some(tok) = tok else {
            continue; // 斷電時寫到一半的
        };
        kill_in(&format!("/aib-knife-root-{tok}/")); // 夾已經清掉了,裡面開的程式還可能活著
        if !there.contains(&p) {
            continue;
        }
        if fs::read_to_string(p.join(MARKER)).ok().as_deref() != Some(tok) {
            println!("留著沒清(記號對不上):{}", p.display());
            continue;
        }
        writable(&p);
        if let Err(e) = fs::remove_dir_all(&p) {
            println!("留著沒清({e}):{}", p.display());
        } else {
            println!("清掉被停掉那批的工作夾:{}", p.display());
        }
    }
}

/// 測試留下、脫離出去的程式:執行檔就在自己那個工作夾裡的才停。不停的話,之後會被當成「有人在用」。
fn kill_in(root: &str) {
    #[cfg(unix)]
    for col in ["comm=", "args="] {
        // Mac 的 comm 是完整路徑,Linux 只有名字,要看指令列的第一個字
        let Ok(o) = Command::new("ps")
            .args(["-axww", "-o", &format!("pid=,{col}")])
            .output()
        else {
            return;
        };
        for l in String::from_utf8_lossy(&o.stdout).lines() {
            let Some((p, c)) = l.trim().split_once(' ') else {
                continue;
            };
            let exe = if col == "comm=" {
                c
            } else {
                c.split_whitespace().next().unwrap_or("")
            };
            if let (true, Ok(p)) = (exe.contains(root), p.parse()) {
                println!("停下自己留下的 {p}");
                kill_tree(p);
            }
        }
    }
    #[cfg(not(unix))]
    let _ = root;
}

/// 有的測試會留下唯讀的夾,不先打開就刪不掉,一次可能留 9 GB。連結不跟。
fn writable(root: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut todo = vec![root.to_path_buf()];
        while let Some(p) = todo.pop() {
            let Ok(m) = fs::symlink_metadata(&p) else {
                continue;
            };
            if !m.is_dir() {
                continue;
            }
            if m.permissions().mode() & 0o700 != 0o700 {
                let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o700));
            }
            todo.extend(
                fs::read_dir(&p)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path()),
            );
        }
    }
    #[cfg(not(unix))]
    let _ = root;
}

fn report(j: &Job, done: &[Done], why: Option<&str>) -> R<Vec<Res>> {
    let mut t = String::from(
        "批\t把數\t咬到而且算數\t咬到但不算\t沒咬到\t紅在別處\t逾時\t沒跑成\t沒有列\t只紅在量時間\n",
    );
    let mut all = Vec::new();
    for d in done {
        let dir = j.out.join(&d.name);
        let plan = rules::read_plan(&read(&dir.join("plan.json"))?)?;
        let rows = ledger(&dir)?;
        let red = red_in(&dir, &plan);
        let v: BTreeSet<String> = rules::void(&rows, &plan, d.tail, &red)
            .into_iter()
            .collect();
        let mut got: BTreeMap<&str, usize> = BTreeMap::new();
        for r in &rows {
            let c = match r.status.as_str() {
                "BIT" if plan.get(&r.knife).is_some_and(|k| rules::only_clock(r, k)) => 7,
                "BIT" => usize::from(v.contains(&r.knife)),
                // 基準紅了而沒跑的,不是這把刀的結果:下一趟再跑
                "NOT-RUN" if plan.get(&r.knife).is_some_and(|k| red.contains(&k.cmd)) => 6,
                "SURVIVED" => 2,
                "NOT-FALLEN" => 3,
                "TIMEOUT" => 4,
                _ => 5,
            };
            if !plan.contains_key(&r.knife) || got.insert(&r.knife, c).is_some() {
                return Err(format!("{}:{} 不在計畫裡或有兩列", d.name, r.knife));
            }
        }
        let mut n = [0usize; WHY.len()];
        for k in plan.keys() {
            let c = got.get(k.as_str()).copied().unwrap_or(6);
            n[c] += 1;
            all.push(Res {
                batch: d.name.clone(),
                knife: k.clone(),
                why: WHY[c],
            });
        }
        let n: Vec<String> = n.iter().map(ToString::to_string).collect();
        t += &format!("{}\t{}\t{}\n", d.name, plan.len(), n.join("\t"));
    }
    let todo: String = all
        .iter()
        .filter(|r| !r.why.is_empty())
        .map(|r| format!("{}\t{}\t{}\n", r.batch, r.knife, r.why))
        .collect();
    let w = |f: String, s: &str| fs::write(j.out.join(&f), s).map_err(|e| format!("{f}:{e}"));
    let stamp = now();
    w(format!("summary-{stamp}.tsv"), &t)?;
    w(format!("todo-{stamp}.tsv"), &todo)?;
    print!("{t}");
    if !todo.is_empty() {
        println!(
            "還不能算的 {} 把,名單在 todo-{stamp}.tsv",
            todo.lines().count()
        );
    }
    if let Some(w) = why {
        println!("中途停了:{w}");
    }
    Ok(all)
}

fn same(a: &str, b: &str) -> R<i32> {
    let (x, y) = (
        rules::read_ledger(&read(Path::new(a))?)?,
        rules::read_ledger(&read(Path::new(b))?)?,
    );
    let d = rules::same(&x, &y);
    d.iter().for_each(|l| println!("不一樣 {l}"));
    println!("{} 把對 {} 把,不一樣 {}", x.len(), y.len(), d.len());
    Ok(i32::from(!d.is_empty() || x.is_empty()))
}

/// 以總單子逐把對。每一把要剛好有一次算數的 BIT;todo 名單裡的那一次不算。
fn total(
    ids: &str,
    dirs: &[String],
    plan: Option<&str>,
    unused: &str,
    lists: Option<&Path>,
) -> R<i32> {
    // 一行一把,編號在哪一欄都可以(領批表在最後,引擎不排的名單在最前);沒有編號的行跳過
    let id = |w: &&str| {
        let (b, n) = w.split_once('-').unwrap_or((w, "2"));
        b.len() == 17
            && b.starts_with('k')
            && b[1..].bytes().all(|c| c.is_ascii_hexdigit())
            && n.parse::<u32>().is_ok()
    };
    let mut want: BTreeSet<String> = BTreeSet::new();
    // 沒有編號的刀(名單上寫 -):照分類數,不能靜靜跳過
    let mut bare: BTreeMap<String, usize> = BTreeMap::new();
    for (n, l) in read(Path::new(ids))?.lines().enumerate() {
        if let Some(k) = l.split_whitespace().find(id) {
            want.insert(k.to_owned());
        } else if let Some(w) = l.strip_prefix("-\t") {
            *bare.entry(w.to_owned()).or_default() += 1;
        } else if !(l.trim().is_empty() || l.starts_with('#')) {
            return Err(format!("{ids} 第 {} 行沒有編號,看不懂:{l}", n + 1));
        }
    }
    if want.is_empty() {
        return Err(format!("{ids} 裡沒有編號"));
    }
    let (mut scripts, mut short) = (true, false);
    let mut same: Option<(String, &String)> = None;
    let (mut sheet, mut gave) = (None, Vec::new());
    let mut parked: BTreeSet<String> = BTreeSet::new();
    let mut ok: BTreeMap<String, usize> = BTreeMap::new();
    // 補跑(rest)的夾:名單上的,和在那裡面算數的
    let (mut again, mut good) = (BTreeSet::new(), BTreeSet::new());
    let plan = plan
        .map(|p| rules::read_plan(&read(Path::new(p))?))
        .transpose()?;
    let (mut red, mut runs) = (more::Reds::new(plan.as_ref()), more::Runs::default());
    let mut told: BTreeSet<String> = BTreeSet::new();
    for d in dirs {
        let d = Path::new(d);
        // go 的夾:它自己記了哪幾把算數
        if d.join("same.txt").exists() {
            // 提交、引擎三台要是同一份
            let t = read(&d.join("same.txt"))?;
            let t = t.lines().take(3).collect::<Vec<_>>().join(" ");
            match &same {
                Some((x, w)) if *x != t => {
                    return Err(format!("{} 和 {w} 的提交或引擎不一樣", d.display()))
                }
                _ => same = Some((t, &dirs[0])),
            }
            // 斷在一半、沒收好的那一趟,裡面沒咬到的還沒記下來
            for p in fs::read_dir(d.join("passes"))
                .map_err(|e| format!("{}:{e}", d.display()))?
                .flatten()
            {
                if !p.path().join("closed").exists() {
                    return Err(format!(
                        "{} 斷在一半還沒收好:先在那台 go-on",
                        p.path().display()
                    ));
                }
            }
            runs.add(d)?;
            red.read(d)?;
            // 每個夾要跑的,總單子上一把都不能少
            let own = read(&d.join("order.tsv"))?;
            let is_rest = read(&d.join("same.txt"))?.lines().nth(3) == Some("rest");
            let todo: BTreeSet<String> = if is_rest {
                rest::mine(&own)
            } else {
                own.lines()
                    .filter_map(|l| l.split_whitespace().find(id).map(str::to_owned))
                    .collect()
            };
            for k in todo.iter().filter(|k| !want.contains(*k)) {
                println!("總單子少了 {k}");
                short = true;
            }
            if is_rest {
                // 引擎不排的那個夾:自己跑的刀檔也要都過
                if rest::own_rows(&own)? && bare.get(rest::OWN) == Some(&rest::rows()) {
                    bare.remove(rest::OWN);
                }
                parked.extend(rest::seen_bad(d).0);
                again.extend(todo);
                good.extend(go::valid(d)?);
                for (n, st) in rest::scripts(d)? {
                    if st != rest::Script::Ok {
                        println!("自己跑的刀檔 {n}:{}", st.word());
                        scripts = false;
                    }
                }
            }
            let f = d.join("F-01-逐把看.tsv");
            if f.exists() && !more::is_try(d)? {
                sheet = Some(go::sha(&f)?);
            }
            gave.extend(
                fs::read_to_string(d.join("f01.txt"))
                    .ok()
                    .filter(|t| !t.is_empty()),
            );
            parked.extend(go::first(&d.join("parked.tsv"))?);
            told.extend(go::valid(d)?);
            for k in red.counted(d)? {
                *ok.entry(k).or_default() += 1;
            }
            continue;
        }
        let mut void = BTreeSet::new();
        let mut batches = BTreeSet::new();
        for e in fs::read_dir(d)
            .map_err(|e| format!("{}:{e}", d.display()))?
            .flatten()
        {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with("todo-") {
                for l in read(&e.path())?.lines() {
                    let mut w = l.split('\t');
                    if let (Some(b), Some(k)) = (w.next(), w.next()) {
                        void.insert((b.to_owned(), k.to_owned()));
                    }
                }
            } else if n.starts_with("summary-") {
                batches.extend(
                    read(&e.path())?
                        .lines()
                        .skip(1)
                        .filter_map(|l| l.split('\t').next().map(str::to_owned)),
                );
            }
        }
        for b in &batches {
            for r in ledger(&d.join(b))? {
                if r.status == "BIT" && !void.contains(&(b.clone(), r.knife.clone())) {
                    *ok.entry(r.knife).or_default() += 1;
                }
            }
        }
    }
    // 不知道指令,就不知道那個指令的基準紅過沒有
    let lost: Vec<&String> = told.iter().filter(|k| !red.cmd.contains_key(*k)).collect();
    if let Some(k) = lost.first() {
        return Err(format!(
            "{} 把查不到是哪個指令(例 {k}):要給 --plan,而且要是同一個提交全部的計畫",
            lost.len()
        ));
    }
    parked.extend(std::mem::take(&mut red.parked));
    let mut away = red.away(unused);
    if same.is_some() {
        let l = lists.ok_or("要給 --lists(放 more-*.tsv 的夾):才知道有沒有漏給補跑的夾")?;
        away.extend(red.forgot(l)?);
    }
    away.iter().for_each(|l| println!("{l}"));
    for l in &red.odd {
        println!("要人看,對照刀印的不對過:{l}");
    }
    // 有一台沒咬到過,就算別台咬到也要人看
    ok.retain(|k, _| !parked.contains(k));
    parked.iter().for_each(|k| println!("要人看 {k}"));
    // 排進補跑的,要在補跑那邊也咬到;基準紅過的指令,要在兩個夾各咬到一次
    let (mut weak, mut pages) = (Vec::new(), 0);
    ok.retain(|k, n| {
        let not = again.contains(k) && !good.contains(k);
        let red_once = red.once_red(k) && *n < 2;
        pages += usize::from(red.page_red(k));
        if not {
            weak.push(format!("補跑沒過 {k}"));
        } else if red_once {
            weak.push(format!("基準紅過、只咬到一次 {k}"));
        }
        !not && !red_once
    });
    weak.iter().for_each(|l| println!("{l}"));
    red.lost
        .iter()
        .for_each(|k| println!("基準紅過、不知道是哪個指令(要給 --plan)的 {k}"));
    for d in &red.no_try {
        println!("{d} 旁邊沒有先試 20 把的 try 夾:那時的基準紅過看不到。pack 的檔要整包解開,給裡面的 run");
    }
    if pages > 0 {
        println!("頁面刀有 {pages} 把的基準紅過:都是在頁面批裡算數的(那一批前後基準都綠),沒有另外再跑一次");
    }
    let miss: Vec<_> = want.iter().filter(|k| !ok.contains_key(*k)).collect();
    let wrong = gave.iter().any(|g| Some(g) != sheet.as_ref());
    if wrong {
        println!("另外兩台給的 F-01 單子 sha256 不是現在這張:給錯了,或看過以後又重跑過,要重看");
    }
    let extra: Vec<_> = ok.keys().filter(|k| !want.contains(*k)).collect();
    let twice = ok.values().filter(|n| **n > 1).count();
    miss.iter().for_each(|k| println!("還沒有 {k}"));
    for (w, n) in &bare {
        println!("沒點名:{w} {n} 把沒有編號,這裡看不到跑了沒");
    }
    extra.iter().for_each(|k| println!("單子上沒有 {k}"));
    println!(
        "總單子 {},算數的 {},還沒有 {},多出來 {},咬到不只一次 {twice}",
        want.len(),
        ok.len(),
        miss.len(),
        extra.len()
    );
    Ok(i32::from(
        wrong
            || short
            || !parked.is_empty()
            || !red.lost.is_empty()
            || !red.no_try.is_empty()
            || !red.odd.is_empty()
            || !away.is_empty()
            || !scripts
            || !bare.is_empty()
            || !miss.is_empty()
            || !extra.is_empty(),
    ))
}
