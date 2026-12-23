//! 一台 Mac 的整串:對照 → 照單子一批接一批 → 頁面先比兩種跑法 → 逾時的單獨補跑。
//! 斷了、停了,再叫一次就接著跑;算過數的不重跑。
//!
//!   knife-watch go --xtask X --knife Y --repo R --commit C --host H --lane 1 --order 單子.tsv
//!                  --controls 對照夾 --out 夾 --hook 指令檔 [--f01 逐把單子的雜湊]
//!   knife-watch status --lane 1 --order 單子.tsv --out 夾
//!
//! 指令檔由 bash 叫:`指令檔 __hook before|after 這一趟的夾`。before 回 75 = 現在有人在用,等一下再問。
//! 夾裡的檔:valid.tsv 算數的;parked.tsv 要人看的;timeout.tsv 逾時、還沒單獨補跑的;
//! STOPPED 有就不跑,裡面寫為什麼;take、give 臨時多拿、少拿的批名。
//!
//! 結束碼:0 這台的都算數;1 跑完但有要人看的;2 用法或讀檔錯;3 停了。
use crate::cut::{lanes, page_batch, render, secs, Order};
use crate::json::{parse, V};
use crate::{abs, clean, clock, engine, ledger, now, pass, plan, read, red_in, rules, Job, Res, R};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

/// 頁面一趟幾批:三批同時,約半小時,中途斷了只丟這些。
const PAGE_CHUNK: usize = 12;
/// 同一批最多幾趟;還有不算的就停下來給人看。
const TRIES: usize = 4;
/// 有人在用這台,最多等多久。
const BUSY_MAX: u64 = 6 * 3600;
/// 27 這一輪一定要寫在每張收據上的話。別輪用 `--words 檔`。
const WORDS: &str = "維護者這次的例外(Andy 12-23 00:17「可以,換版後再跑」),安全席不同意。\n\
這個提交的 cargo-audit 是紅的:fips204 0.5.0,RUSTSEC-2026-0682(中 6.5)、RUSTSEC-2026-0707(低 3.7),aib-login-ticket 用到;處理方式由負責的人寫。\n\
擋不到:換家目錄擋不到鑰匙圈和 launchctl。\n";

pub struct Go {
    pub j: Job,
    pub knife: PathBuf,
    pub order: Order,
    pub lane: usize,
    pub controls: PathBuf,
    pub hook: PathBuf,
    pub f01: String,
    pub plan: V,
    pub words: String,
}

pub fn opts<'a>(a: &'a [String], known: &[&str]) -> R<BTreeMap<&'a str, &'a str>> {
    let mut o = BTreeMap::new();
    for p in a.chunks(2) {
        match p {
            [k, v] if known.contains(&k.as_str()) => o.insert(k.as_str(), v.as_str()),
            _ => return Err(format!("看不懂 {}", p.join(" "))),
        };
    }
    Ok(o)
}

/// 一行一筆,第一欄是編號。
pub fn table(p: &Path) -> R<Vec<Vec<String>>> {
    if !p.exists() {
        return Ok(Vec::new());
    }
    Ok(read(p)?
        .lines()
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect())
}
pub fn first(p: &Path) -> R<BTreeSet<String>> {
    Ok(table(p)?
        .into_iter()
        .filter_map(|r| r.into_iter().next())
        .collect())
}
/// 接在後面寫,寫完就落到磁碟。上次斷電留下的半行先收尾,不會和新的黏在一起。
pub fn append(p: &Path, t: &str) -> R<()> {
    let half = fs::read(p).is_ok_and(|b| b.last().is_some_and(|c| *c != b'\n'));
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
        .map_err(|e| format!("{}:{e}", p.display()))?;
    f.write_all(if half { b"\n" } else { b"" })
        .and_then(|()| f.write_all(t.as_bytes()))
        .and_then(|()| f.sync_all())
        .map_err(|e| format!("{}:{e}", p.display()))
}

/// 算數的刀,給總單子核對用。
pub fn valid(out: &Path) -> R<BTreeSet<String>> {
    Ok(State::load(out)?.valid)
}

/// 還要跑什麼。
#[derive(Default)]
struct State {
    valid: BTreeSet<String>,
    parked: BTreeSet<String>,
    late: BTreeSet<String>,
    tries: BTreeMap<String, usize>,
    take: BTreeSet<String>,
    give: BTreeSet<String>,
}

impl State {
    fn load(out: &Path) -> R<Self> {
        // 整趟不收的;先扣著、還沒放行的
        let mut not = first(&out.join("not-counted.tsv"))?;
        let go = first(&out.join("released.tsv"))?;
        not.extend(first(&out.join("held.tsv"))?.difference(&go).cloned());
        // 後來基準紅了,那一趟的那一把不算
        let void: BTreeSet<(String, String)> = table(&out.join("voided.tsv"))?
            .into_iter()
            .filter_map(|r| Some((r.first()?.clone(), r.get(1)?.clone())))
            .collect();
        let parked = first(&out.join("parked.tsv"))?;
        // 斷電時寫到一半的趟名對不到真的夾,那一行不算
        let there: BTreeSet<String> = subs(&out.join("passes")).iter().map(|p| tail(p)).collect();
        let mut tries = BTreeMap::new();
        for r in table(&out.join("tries.tsv"))? {
            *tries.entry(r[0].clone()).or_default() += 1;
        }
        Ok(State {
            valid: table(&out.join("valid.tsv"))?
                .into_iter()
                .filter(|r| r.len() == 4 && there.contains(&r[3]) && !not.contains(&r[3]))
                .filter(|r| !void.contains(&(r[0].clone(), r[3].clone())))
                .filter_map(|r| r.into_iter().next())
                .filter(|k| !parked.contains(k)) // 沒咬到過一次,就算別趟咬到也要人看
                .collect(),
            parked,
            late: first(&out.join("timeout.tsv"))?,
            tries,
            take: first(&out.join("take"))?,
            give: first(&out.join("give"))?,
        })
    }
    fn open(&self, k: &String) -> bool {
        !self.valid.contains(k) && !self.parked.contains(k) && !self.late.contains(k)
    }
    /// 等單獨補跑的。
    fn waits(&self, k: &String) -> bool {
        self.late.contains(k) && !self.valid.contains(k) && !self.parked.contains(k)
    }
    /// 這台的批,照單子的先後。
    fn mine<'a>(&self, o: &'a Order, lane: usize) -> Vec<&'a (String, Vec<String>)> {
        let l = lanes(o);
        o.batches
            .iter()
            .filter(|(b, _)| {
                (l[lane - 1].contains(b) || self.take.contains(b)) && !self.give.contains(b)
            })
            .collect()
    }
}

/// 下一趟跑什麼。
#[derive(Debug, PartialEq)]
enum Next {
    /// 批名;true = 只跑裡面頁面測試檔的那幾把(它們要避開換日)
    Knives(String, bool),
    Pages(Vec<String>),
    /// 逾時的,一把一把單獨補跑;頁面和要編譯的分開
    Late(Vec<String>),
    /// 剩下的現在都是不能跑的時段
    Wait,
    Done,
}

/// 一把是哪一種:(引擎當頁面跑的, 要避開換日的)
type Kind<'a> = &'a dyn Fn(&str) -> (bool, bool);

fn next(s: &State, o: &Order, lane: usize, page_ok: bool, blocked: bool, kind: Kind) -> Next {
    let mine = s.mine(o, lane);
    let left: Vec<&(String, Vec<String>)> = mine
        .iter()
        .filter(|(_, ks)| ks.iter().any(|k| s.open(k)))
        .copied()
        .collect();
    if left.first().is_some_and(|b| page_batch(&b.0)) && page_ok && !blocked {
        return Next::Pages(
            left.iter()
                .filter(|b| page_batch(&b.0))
                .take(PAGE_CHUNK)
                .map(|b| b.0.clone())
                .collect(),
        );
    }
    // F-01 逾時的馬上單獨補跑:另外兩台在等這張單子
    for (_, ks) in mine.iter().filter(|b| b.0.starts_with("F-")) {
        if ks.iter().any(|k| s.open(k)) {
            continue;
        }
        let late = |night: bool| -> Vec<String> {
            ks.iter()
                .filter(|k| s.waits(k) && kind(k).1 == night)
                .cloned()
                .collect()
        };
        let (day, night) = (late(false), late(true));
        if !day.is_empty() {
            return Next::Late(day);
        } else if !night.is_empty() {
            return if page_ok {
                Next::Late(night)
            } else {
                Next::Wait
            };
        }
    }
    let mut wait = false;
    for (b, ks) in left {
        if page_batch(b) {
            wait |= !blocked;
        } else if ks.iter().any(|k| s.open(k) && !kind(k).1) {
            return Next::Knives(b.clone(), false);
        } else if page_ok {
            return Next::Knives(b.clone(), true);
        } else if b.starts_with("F-") {
            return Next::Wait; // F-01 沒跑完,後面的不先跑
        } else {
            wait = true;
        }
    }
    if wait {
        return Next::Wait;
    }
    let ks: BTreeSet<&String> = mine.iter().flat_map(|b| &b.1).collect();
    let (mut page, mut night, mut late) = (Vec::new(), Vec::new(), Vec::new());
    for k in s.late.iter().filter(|k| ks.contains(k) && s.waits(k)) {
        match kind(k) {
            (true, _) => page.push(k.clone()),
            (_, true) => night.push(k.clone()),
            _ => late.push(k.clone()),
        }
    }
    if blocked {
        page.clear();
    }
    if !late.is_empty() {
        Next::Late(late)
    } else if night.is_empty() && page.is_empty() {
        Next::Done
    } else if !page_ok {
        Next::Wait
    } else if !night.is_empty() {
        Next::Late(night)
    } else {
        Next::Late(page)
    }
}

/// 引擎照出現的先後給同樣的刀編 kX、kX-2、kX-3,所以有 kX-3 就要把前面的一起放進去,而且排前面。
fn whole(ks: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in ks {
        let (b, n) = k.split_once('-').map_or((k.as_str(), 1), |(b, n)| {
            (b, n.parse::<usize>().unwrap_or(1))
        });
        for i in 1..=n {
            let id = if i == 1 {
                b.to_owned()
            } else {
                format!("{b}-{i}")
            };
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

impl Go {
    pub fn p(&self, n: &str) -> PathBuf {
        self.j.out.join(n)
    }
    pub fn say(&self, t: &str) {
        println!("{} {t}", clock());
        let _ = append(&self.p("progress.txt"), &format!("{} {t}\n", stamp()));
    }
    pub fn halt(&self, why: &str) -> R<i32> {
        self.say(&format!("停:{why}"));
        append(&self.p("STOPPED"), &format!("{} {why}\n", stamp()))?;
        Ok(3)
    }
    fn is_page(&self, k: &str) -> bool {
        let v = self.plan.get("knives").get(k);
        rules::is_page(
            v.get("file").str().unwrap_or(""),
            v.get("expect_fail").str().unwrap_or(""),
        )
    }

    /// 要避開換日的:頁面那支測試檔的,不管在哪一批。
    fn kind(&self, k: &str) -> (bool, bool) {
        let page = self.is_page(k);
        let cmd = self.plan.get("knives").get(k).get("cmd").strs();
        (page, page || rules::at_night(&cmd))
    }

    /// 回結束碼;75 = 現在不行,等。
    pub fn hook(&self, when: &str, dir: &Path) -> R<i32> {
        let o = Command::new("bash")
            .arg(&self.hook)
            .args(["__hook", when])
            .arg(dir)
            .output()
            .map_err(|e| format!("指令檔開不了:{e}"))?;
        let t =
            String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
        append(&dir.join(format!("hook-{when}.txt")), &t)?;
        Ok(o.status.code().unwrap_or(2))
    }

    /// 開跑前:等到沒有人在用。false = 有人要求停。
    pub fn ready(&self, dir: &Path) -> R<Option<String>> {
        let (mut told, t0) = (false, now());
        loop {
            if let Some(w) = self.asked() {
                return Ok(Some(w));
            }
            match self.hook("before", dir)? {
                0 => return Ok(None),
                75 => {
                    if !told {
                        self.say("現在有人在用這台,每 5 分鐘再看一次(看 hook-before.txt)");
                        told = true;
                    }
                    if now() - t0 > BUSY_MAX {
                        return Ok(Some(format!(
                            "等了 {} 小時還有人在用,看 {} 的 hook-before.txt",
                            BUSY_MAX / 3600,
                            tail(dir)
                        )));
                    }
                    self.nap(300);
                }
                _ => return Ok(Some(format!("開跑前的檢查沒過,看 {}", tail(dir)))),
            }
        }
    }
    fn nap(&self, s: u64) {
        for _ in 0..s / 2 {
            if self.asked().is_some() {
                return;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }
    pub fn asked(&self) -> Option<String> {
        let t = fs::read_to_string(self.j.stop.as_ref()?).ok()?;
        Some(if t.trim().is_empty() {
            "有人要求停".into()
        } else {
            t.trim().into()
        })
    }

    pub fn dir(&self, name: &str) -> R<PathBuf> {
        let base = self.p("passes");
        fs::create_dir_all(&base).map_err(|e| e.to_string())?;
        let n = fs::read_dir(&base).map_err(|e| e.to_string())?.count() + 1;
        let d = base.join(format!("{n:03}-{name}"));
        fs::create_dir(&d).map_err(|e| format!("{}:{e}", d.display()))?;
        Ok(d)
    }

    /// 一趟。回:中途為什麼停。算數的、要人看的都記進檔裡才回。
    fn go(
        &self,
        name: &str,
        lists: &[(String, Vec<String>)],
        pages: bool,
        streams: usize,
    ) -> R<(Option<String>, PathBuf)> {
        let d = self.dir(name)?;
        if let Some(w) = self.ready(&d)? {
            append(&d.join("closed"), "沒開跑\n")?;
            return Ok((Some(w), d));
        }
        // 等人用完可能等了很久:會撞到換日的,重看一次時間
        let late = |k: &String| self.kind(k).1;
        if lists.iter().flat_map(|x| &x.1).any(late)
            && rules::page_wait(now() + if pages { 0 } else { 1200 }).is_some()
        {
            let w = self.not_now(&d)?;
            return Ok((w, d));
        }
        let l = d.join("lists");
        fs::create_dir(&l).map_err(|e| e.to_string())?;
        let mut fs_ = Vec::new();
        for (n, ks) in lists {
            let ks = &whole(ks);
            let f = l.join(format!("{n}.sh"));
            fs::write(&f, render(&self.plan, ks)?).map_err(|e| e.to_string())?;
            fs::write(l.join(format!("{n}.ids")), ks.join("\n") + "\n")
                .map_err(|e| e.to_string())?;
            fs_.push(f);
        }
        let total: usize = lists.iter().map(|x| x.1.len()).sum();
        self.say(&format!(
            "開始 {name}:{} 批 {total} 把{}",
            lists.len(),
            if streams > 1 { ",三批同時" } else { "" }
        ));
        if name.starts_with("PAGES-three") {
            append(&self.p("held.tsv"), &format!("{}\n", tail(&d)))?;
        }
        let mut j = self.j.clone();
        j.out = d.clone();
        j.pages = pages;
        j.quit_at_pause = pages;
        let t0 = now();
        let got = pass(&Arc::new(j), &fs_, streams);
        let (why, res) = match got {
            Ok(x) => x,
            Err(e) => (Some(format!("監看程式出錯:{e}")), Vec::new()),
        };
        let w = self.close(&d, name, pages, why, &res, t0)?;
        Ok((w, d))
    }

    /// 排到了但時段過了:把租約還掉,這一趟當沒開。
    fn not_now(&self, d: &Path) -> R<Option<String>> {
        let rc = self.hook("after", d)?;
        append(&d.join("closed"), "沒開跑:時段過了\n")?;
        self.say("等到可以跑時,已經是不能跑頁面測試的時段,之後再排");
        Ok((rc != 0).then(|| format!("{}:還沒開跑,跑後的檢查就沒過", tail(d))))
    }

    /// 收尾:跑後的檢查過了,這一趟才算。
    fn close(
        &self,
        d: &Path,
        name: &str,
        pages: bool,
        why: Option<String>,
        res: &[Res],
        t0: u64,
    ) -> R<Option<String>> {
        let rc = self.hook("after", d)?;
        let pn = d
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?")
            .to_owned();
        let count = |w: &str| res.iter().filter(|r| r.why == w).count();
        let line = crate::WHY
            .iter()
            .map(|w| {
                format!(
                    "{} {}",
                    if w.is_empty() {
                        "咬到而且算數"
                    } else {
                        w
                    },
                    count(w)
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        self.receipt(d, name, &line, why.as_deref(), rc, t0)?;
        self.take_back(d)?;
        // 沒咬到、紅在別處的,不管在哪個夾(批尾再跑的那一把、帳本壞掉的也算)、這一趟收不收,都留給人看
        let bad: BTreeSet<String> = subs(d)
            .iter()
            .filter(|s| s.join("plan.json").exists())
            .flat_map(|s| {
                let b = tail(s);
                not_bitten(s)
                    .into_iter()
                    .map(move |(k, w)| format!("{k}\t{b}\t{w}\t{}\n", tail(d)))
            })
            .collect();
        append(&self.p("parked.tsv"), &bad.into_iter().collect::<String>())?;
        if rc != 0 {
            append(&self.p("not-counted.tsv"), &format!("{pn}\n"))?;
            append(&d.join("closed"), "跑後的檢查沒過,這一趟不收\n")?;
            return Ok(Some(format!(
                "{name}:跑後的檢查沒過,這一趟不收,看 {}{}",
                tail(d),
                why.map(|w| format!(";還有:{w}")).unwrap_or_default()
            )));
        }
        let (mut v, mut p, mut t) = (String::new(), String::new(), String::new());
        let again = name.starts_with("LATE");
        for r in res {
            let row = format!("{}\t{}\t{}\t{pn}\n", r.knife, r.batch, r.why);
            match r.why {
                "" => v += &row,
                "逾時" | "只紅在量時間" if !again => t += &row,
                // 基準紅了、連續沒跑成而停的:查完再跑一次,不算這把的結果
                "沒跑成" if why.is_some() => {}
                "沒跑成" | "逾時" | "只紅在量時間" => p += &row,
                _ => {} // 沒咬到的上面記了;太久、沒有列:下一趟再跑
            }
        }
        append(&self.p("valid.tsv"), &v)?;
        append(&self.p("parked.tsv"), &p)?;
        append(&self.p("timeout.tsv"), &t)?;
        if why.is_none() {
            let b: BTreeSet<&String> = res.iter().map(|r| &r.batch).collect();
            append(
                &self.p("tries.tsv"),
                &b.iter().map(|b| format!("{b}\t{pn}\n")).collect::<String>(),
            )?;
        }
        append(
            &d.join("closed"),
            &format!("{}\t{}\n", now() - t0, if pages { "頁面" } else { "編譯" }),
        )?;
        self.say(&format!("結束 {name}:{line};{} 分", (now() - t0) / 60));
        Ok(why)
    }

    /// 這一趟裡哪些指令的基準是紅的,而且這一趟自己沒有先綠過:
    /// 前一趟最後一次綠之後咬到的也不算。頁面批有批尾的綠,不用往前收。
    fn take_back(&self, d: &Path) -> R<()> {
        let mut red: BTreeSet<Vec<String>> = BTreeSet::new();
        let mut last = None;
        for s in subs(d) {
            let Ok(pl) = read(&s.join("plan.json")).and_then(|t| rules::read_plan(&t)) else {
                continue;
            };
            let rows = ledger(&s).unwrap_or_default();
            let n = red.len();
            red.extend(red_in(&s, &pl).into_iter().filter(|c| {
                !rows
                    .iter()
                    .any(|r| r.base > 0.0 && pl.get(&r.knife).is_some_and(|k| k.cmd == *c))
            }));
            if red.len() > n {
                last = Some(s);
            }
        }
        red.remove(&vec!["page".to_owned()]);
        if red.is_empty() {
            return Ok(());
        }
        let mut old: Vec<PathBuf> = subs(&self.p("passes"))
            .into_iter()
            .filter(|p| p <= &d.to_path_buf())
            .collect();
        old.reverse();
        for c in &red {
            let hit = old.iter().find_map(|p| {
                let ks: Vec<String> = subs(p)
                    .iter()
                    .filter(|s| Some(*s) != last.as_ref())
                    .filter_map(|s| {
                        let pl = rules::read_plan(&read(&s.join("plan.json")).ok()?).ok()?;
                        Some(rules::since_green(&ledger(s).ok()?, &pl, c))
                    })
                    .flatten()
                    .collect();
                (!ks.is_empty()).then(|| (tail(p), ks))
            });
            if let Some((p, ks)) = hit {
                let t: String = ks.iter().map(|k| format!("{k}\t{p}\n")).collect();
                append(&self.p("voided.tsv"), &t)?;
                self.say(&format!(
                    "基準紅了,{p} 裡上次綠之後的 {} 把不算,會重跑",
                    ks.len()
                ));
            }
        }
        Ok(())
    }

    pub fn receipt(
        &self,
        d: &Path,
        name: &str,
        line: &str,
        why: Option<&str>,
        rc: i32,
        t0: u64,
    ) -> R<()> {
        let mut t = format!(
            "趟 {} | {name} | 代號 {}\n提交 {} | 引擎 743dd662f2\naib-xtask sha256 {}\naib-knife sha256 {}\nknife-watch sha256 {}\n單子 sha256 {}\nF-01 逐把單子(另一席看過的)sha256 {}\n開始 {} | 結束 {}\n{line}\n",
            d.file_name().and_then(|n| n.to_str()).unwrap_or("?"),
            self.j.host,
            self.j.commit,
            sha(&self.j.xtask)?,
            sha(&self.knife)?,
            std::env::current_exe().map_err(|e| e.to_string()).and_then(|p| sha(&p))?,
            sha(&self.p("order.tsv"))?,
            if self.f01.is_empty() { "這台就是跑 F-01 的那台" } else { &self.f01 },
            at(t0),
            stamp(),
        );
        if let Some(w) = why {
            t += &format!("中途停了:{w}\n");
        }
        t += &format!(
            "跑後的檢查:{}\n",
            if rc == 0 {
                "過"
            } else {
                "沒過,這一趟不收"
            }
        );
        for h in ["hook-before.txt", "hook-after.txt"] {
            t += &fs::read_to_string(d.join(h)).unwrap_or_default();
        }
        for s in subs(d).iter().filter(|s| s.join("ledger.jsonl").exists()) {
            t += &format!(
                "帳本 {} sha256 {}\n",
                s.file_name().and_then(|n| n.to_str()).unwrap_or("?"),
                sha(&s.join("ledger.jsonl"))?
            );
        }
        t += &self.words;
        fs::write(d.join("receipt.txt"), t).map_err(|e| e.to_string())
    }

    /// 上次斷電或被砍掉的那一趟:要編譯的,離綠的基準夠近的照收;頁面的沒有批尾,整趟重跑。
    /// 沒咬到、紅在別處的一定留給人看,不能重跑成咬到就沒事。回 Some = 要停的原因。
    pub fn pick_up(&self) -> R<Option<String>> {
        let mut halt = None;
        for d in subs(&self.p("passes"))
            .iter()
            .filter(|d| !d.join("closed").exists())
        {
            kill_left(d, &self.knife);
            clean(&d.join(crate::MINE));
            let n = tail(d);
            let after = self.hook("after", d)? == 0;
            if !d.join("lists").exists() && !d.join("run.out").exists() {
                append(&d.join("closed"), "沒開跑\n")?; // 還在等人用完就斷了
                continue;
            }
            self.take_back(d)?;
            let (mut v, mut late, mut broken) = (String::new(), String::new(), false);
            let mut p: BTreeMap<String, String> = BTreeMap::new();
            for s in subs(d).iter().filter(|s| s.join("plan.json").exists()) {
                let b = tail(s);
                for (k, w) in not_bitten(s) {
                    p.insert(k.clone(), format!("{k}\t{b}\t{w}\t{n}\n"));
                }
                let got = read(&s.join("plan.json"))
                    .and_then(|t| rules::read_plan(&t))
                    .and_then(|pl| Ok((ledger(s)?, pl)));
                let Ok((rows, pl)) = got else {
                    broken = true; // 斷電時帳本壞了:這一批當沒跑過
                    continue;
                };
                let red = red_in(s, &pl);
                let bad: BTreeSet<String> =
                    rules::void(&rows, &pl, None, &red).into_iter().collect();
                for r in rows.iter().filter(|r| r.status == "BIT") {
                    if pl.get(&r.knife).is_some_and(|k| rules::only_clock(r, k)) {
                        late += &format!("{}\t{b}\t只紅在量時間\t{n}\n", r.knife);
                    } else if !bad.contains(&r.knife) {
                        v += &format!("{}\t{b}\t\t{n}\n", r.knife);
                    }
                }
            }
            if n.contains("control") || n.contains("probe") {
                p.clear(); // 這兩種本來就該沒咬到
            }
            if n.contains("PAGES")
                || n.contains("control")
                || n.contains("probe")
                || !after
                || broken
            {
                v.clear();
                late.clear();
                append(&self.p("not-counted.tsv"), &format!("{n}\n"))?;
            }
            append(&self.p("valid.tsv"), &v)?;
            append(&self.p("timeout.tsv"), &late)?;
            append(
                &self.p("parked.tsv"),
                &p.values().cloned().collect::<String>(),
            )?;
            append(&d.join("closed"), "上次斷了\n")?;
            self.say(&format!(
                "上次斷在 {n}{},收下 {} 把,要人看 {} 把,其他重跑",
                if broken { "(帳本壞了)" } else { "" },
                v.lines().count(),
                p.len()
            ));
            if !p.is_empty() {
                halt = Some(format!("上次斷在 {n} 時已經有沒咬到的,看 parked.tsv"));
            } else if !after {
                halt = Some(format!(
                    "上次斷在 {n},跑後的檢查沒過,看那個夾的 hook-after.txt"
                ));
            }
        }
        Ok(halt)
    }

    /// 不在單子上的刀(對照、先試)用 aib-knife 跑,一個檔一個,同時開。
    /// `spec`:檔是 JSON,不是刀檔。`look`:每印一整行就看一次,回 Some 就停。
    /// 回:(有人要求停, 每個檔印的字和結束碼是不是 0)。
    #[allow(clippy::type_complexity)]
    pub fn knives(
        &self,
        d: &Path,
        files: &[PathBuf],
        spec: bool,
        look: &mut dyn FnMut(&str) -> Option<String>,
    ) -> R<(Option<String>, Vec<(String, bool)>)> {
        let mut kids = Vec::new();
        let mut j = self.j.clone();
        j.out = d.to_path_buf();
        let sh = std::sync::Mutex::new(crate::Shared {
            roots: crate::roots(),
            ..crate::Shared::default()
        });
        for (i, f) in files.iter().enumerate() {
            let out = d.join(if i == 0 {
                "run.out".to_owned()
            } else {
                format!("run-{}.out", i + 1)
            });
            let log = fs::File::create(&out).map_err(|e| e.to_string())?;
            let kid = engine(&self.j, &self.knife)
                .arg("--repo")
                .arg(&self.j.repo)
                .args(["--from-commit", &self.j.commit])
                .args(spec.then_some("--spec"))
                .arg(f)
                .stdout(log.try_clone().map_err(|e| e.to_string())?)
                .stderr(log)
                .spawn()
                .map_err(|e| format!("aib-knife 開不了:{e}"))?;
            if let Ok(mut s) = sh.lock() {
                s.kids.insert(i.to_string(), kid.id());
            }
            kids.push((kid, out, None));
        }
        let mut stop = None;
        let mut read_to = vec![0usize; kids.len()];
        while kids.iter().any(|k| k.2.is_none()) {
            crate::note_roots(&j, &sh)?;
            for (k, _, st) in &mut kids {
                if st.is_none() {
                    *st = k.try_wait().map_err(|e| e.to_string())?;
                }
            }
            if stop.is_none() {
                stop = self.asked();
                for (i, (_, p, _)) in kids.iter().enumerate() {
                    let t = fs::read(p).unwrap_or_default();
                    let end = t.iter().rposition(|b| *b == b'\n').map_or(0, |n| n + 1);
                    let new = String::from_utf8_lossy(t.get(read_to[i]..end).unwrap_or(&[]));
                    for l in new.lines() {
                        stop = stop.or_else(|| look(l));
                    }
                    read_to[i] = end;
                }
                if stop.is_some() {
                    for (k, _, _) in kids.iter().filter(|k| k.2.is_none()) {
                        crate::kill_tree(k.id());
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        clean(&d.join(crate::MINE));
        let out = kids
            .iter()
            .map(|(_, p, st)| {
                let t = fs::read(p).map_err(|e| e.to_string())?;
                Ok((
                    String::from_utf8_lossy(&t).into_owned(),
                    st.is_some_and(|s| s.success()),
                ))
            })
            .collect::<R<Vec<_>>>()?;
        Ok((stop, out))
    }

    /// 三把對照。回 Some = 停的原因。頁面那把只在能跑頁面的時段跑。
    pub fn controls(&self, page_ok: bool) -> R<Option<String>> {
        self.controls_from(page_ok, 0)
    }
    fn controls_from(&self, page_ok: bool, again: usize) -> R<Option<String>> {
        let ok = first(&self.p("controls.tsv"))?;
        for (n, want) in [
            ("compile", "SURVIVED"),
            ("bites", "BIT"),
            ("page", "SURVIVED"),
        ] {
            if ok.contains(n) || (n == "page" && !page_ok) {
                continue;
            }
            let d = self.dir(&format!("control-{n}"))?;
            if let Some(w) = self.ready(&d)? {
                append(&d.join("closed"), "沒開跑\n")?;
                return Ok(Some(w));
            }
            if n == "page" && rules::page_wait(now()).is_some() {
                if let Some(w) = self.not_now(&d)? {
                    return Ok(Some(w));
                }
                continue;
            }
            let t0 = now();
            self.say(&format!("對照 {n}:應該是 {want}"));
            let f = self.controls.join(format!("{n}.sh"));
            let (stop, out) = self.knives(&d, &[f], false, &mut |_| None)?;
            let (t, ok) = &out[0];
            let all = rules::said(t);
            let got: Vec<&str> = all.iter().map(|x| x.0.as_str()).collect();
            let good = got == [want] && *ok == (want == "BIT");
            // 頁面那把只紅在量時間:是機器忙,再試,最多三次
            let busy = n == "page"
                && all.len() == 1
                && all[0].0 == "BIT"
                && all[0].2.iter().all(|f| rules::CLOCKY.contains(&f.as_str()));
            let rc = self.hook("after", &d)?;
            self.receipt(
                &d,
                &format!("對照 {n}"),
                &format!("要 {want},得到 {got:?}"),
                None,
                rc,
                t0,
            )?;
            append(&d.join("closed"), "對照\n")?;
            if stop.is_some() {
                return Ok(stop);
            }
            if rc != 0 {
                return Ok(Some(format!("對照 {n}:跑後的檢查沒過,看 {}", tail(&d))));
            }
            if !good && busy && again < 2 {
                self.say("對照 page 只紅在量時間那項,機器忙,再試一次");
                return self.controls_from(page_ok, again + 1);
            }
            if !good {
                return Ok(Some(format!(
                    "對照 {n} 不對:要 {want},得到 {got:?};引擎或環境有問題,全部不跑"
                )));
            }
            append(&self.p("controls.tsv"), &format!("{n}\t{want}\n"))?;
        }
        Ok(None)
    }

    /// 一批還沒跑的。`night`:Some(true) 只要避開換日的,Some(false) 只要其他的。
    fn left(&self, s: &State, b: &str, night: Option<bool>) -> (String, Vec<String>) {
        let ks = self.order.batches.iter().find(|x| x.0 == b).map(|x| &x.1);
        (
            b.to_owned(),
            ks.into_iter()
                .flatten()
                .filter(|k| s.open(k) && night.is_none_or(|n| n == self.kind(k).1))
                .cloned()
                .collect(),
        )
    }

    /// F-01 每一把都有最後的結果了,就要有給人看的單子;後來重跑過、內容變了就換新的。
    /// 有不是咬到的就停一次(試的時候沒咬到、帶過來的也算);人看過、go-on 才往下。
    fn f01_done(&self, s: &State) -> R<Option<String>> {
        for (b, ks) in s.mine(&self.order, self.lane) {
            if !b.starts_with("F-") || ks.iter().any(|k| s.open(k) || s.waits(k)) {
                continue;
            }
            self.f01_sheet(b, ks)?;
            let told = first(&self.p("f01-told.tsv"))?;
            let new: String = ks
                .iter()
                .filter(|k| s.parked.contains(*k) && !told.contains(*k))
                .map(|k| format!("{k}\n"))
                .collect();
            if !new.is_empty() {
                append(&self.p("f01-told.tsv"), &new)?;
                return Ok(Some(format!("{b} 不是全部咬到,看單子;後面先不跑")));
            }
        }
        Ok(None)
    }

    /// 頁面刀以前先看這台會不會自己紅:只改註解的刀,每一把都該沒咬到。
    /// 三批同時跑 60 把;忙得量時間那項紅太多,就改成一次一批再試 20 把。回這台一次幾批。
    fn probe(&self) -> R<Result<(), String>> {
        let one = read(&self.controls.join("page.sh"))?;
        let mark = "只收 1 張";
        if one.matches(mark).count() != 1 {
            return Err("對照 page.sh 看不懂,做不出只改註解的刀".into());
        }
        let line = one
            .lines()
            .find(|l| l.contains(mark))
            .ok_or("page.sh 沒有刀")?;
        for streams in [3usize, 1] {
            let d = self.dir(&format!("probe-{streams}"))?;
            if let Some(w) = self.ready(&d)? {
                append(&d.join("closed"), "沒開跑\n")?;
                return Ok(Err(w));
            }
            if rules::page_wait(now() + 600).is_some() {
                return Ok(self.not_now(&d)?.map_or(Ok(()), Err));
            }
            let l = d.join("lists");
            fs::create_dir(&l).map_err(|e| e.to_string())?;
            let mut fs_ = Vec::new();
            for b in 0..streams {
                let t: String = (0..20)
                    .map(|i| line.replace(mark, &format!("只收 {} 張", 2 + b * 20 + i)) + "\n")
                    .collect();
                let f = l.join(format!("probe-{}.sh", b + 1));
                fs::write(&f, format!("# aib-knife: os=any\n{t}")).map_err(|e| e.to_string())?;
                fs_.push(f);
            }
            self.say(&format!(
                "頁面刀以前先試:{} 把只改註解的,{streams} 批同時,都應該沒咬到",
                streams * 20
            ));
            let t0 = now();
            let (stop, out) = self.knives(&d, &fs_, false, &mut |_| None)?;
            let all: Vec<_> = out.iter().flat_map(|x| rules::said(&x.0)).collect();
            let slow = all
                .iter()
                .filter(|x| x.0 == "BIT" && x.2.iter().all(|f| rules::CLOCKY.contains(&f.as_str())))
                .count();
            let good = all.iter().filter(|x| x.0 == "SURVIVED").count();
            // 基準自己紅的時候整批都是 NOT-RUN,也算自己紅
            let lost = streams * 20 - (good + slow).min(streams * 20);
            let odd = all
                .iter()
                .filter(|x| x.0 == "BIT" || x.0 == "NOT-FALLEN")
                .count()
                - slow;
            let mut t = format!(
                "沒咬到 {good} | 只紅在量時間 {slow} | 其他紅 {odd} | 其餘沒結果 {}",
                lost - odd.min(lost)
            );
            for x in all.iter().filter(|x| x.0 != "SURVIVED") {
                t += &format!("\n{} {} {}", x.1, x.0, x.2.join(" "));
            }
            let rc = self.hook("after", &d)?;
            self.receipt(&d, "頁面刀以前先試", &t, stop.as_deref(), rc, t0)?;
            append(&self.p("not-counted.tsv"), &format!("{}\n", tail(&d)))?;
            append(&d.join("closed"), "先試\n")?;
            self.say(&format!("先試的結果:{}", t.lines().next().unwrap_or("")));
            if rc != 0 {
                return Ok(Err(format!("先試:跑後的檢查沒過,看 {}", tail(&d))));
            }
            if let Some(w) = stop {
                return Ok(Err(w));
            }
            if odd > 0 {
                append(
                    &self.p("pages-blocked"),
                    &format!("只改註解的刀也紅了,看 {} 的 receipt.txt\n", tail(&d)),
                )?;
                return Ok(Ok(()));
            }
            if good * 20 >= streams * 20 * 19 {
                // 20 把裡最多容 1 把忙到紅
                append(&self.p("page-streams"), &format!("{streams}\n"))?;
                return Ok(Ok(()));
            }
            if rules::page_wait(now()).is_some() {
                return Ok(Ok(())); // 撞到換日才沒跑完:之後重試
            }
        }
        append(
            &self.p("pages-blocked"),
            "這台一次一批也常常自己紅,頁面刀換一台跑\n",
        )?;
        Ok(Ok(()))
    }

    /// 頁面三批同時以前:同一批單獨跑一次、三批同時跑一次,逐把一樣才放行。
    fn gate(&self, bs: &[String]) -> R<Option<String>> {
        let all = |b: &String| self.order.batches.iter().find(|x| x.0 == *b).cloned();
        let ls: Vec<_> = bs.iter().take(3).filter_map(all).collect();
        let Some(one) = ls.first().cloned() else {
            return Ok(None);
        };
        let (w, a) = self.go(
            &format!("PAGES-solo-{}", one.0),
            std::slice::from_ref(&one),
            true,
            1,
        )?;
        if w.is_some() {
            return Ok(w);
        }
        let (w, b) = self.go(&format!("PAGES-three-{}", one.0), &ls, true, 3)?;
        if w.is_some() {
            return Ok(w);
        }
        let (x, y) = (ledger(&a.join(&one.0))?, ledger(&b.join(&one.0))?);
        if x.len() < one.1.len() || y.len() < one.1.len() {
            return Ok(None); // 碰到不能跑頁面的時段,之後重比
        }
        // 只紅在量時間的本來就不算數,不拿來比
        let slow = |r: &&rules::Row| {
            r.status == "BIT" && r.failed.iter().all(|f| rules::CLOCKY.contains(&f.as_str()))
        };
        let skip: BTreeSet<String> = x
            .iter()
            .chain(&y)
            .filter(slow)
            .map(|r| r.knife.clone())
            .collect();
        let cut = |v: Vec<rules::Row>| -> Vec<rules::Row> {
            v.into_iter().filter(|r| !skip.contains(&r.knife)).collect()
        };
        let (x, y) = (cut(x), cut(y));
        let d = rules::same(&x, &y);
        let t = d.iter().map(|l| format!("{l}\n")).collect::<String>();
        if d.is_empty() {
            append(&self.p("released.tsv"), &format!("{}\n", tail(&b)))?;
            self.say("頁面兩種跑法逐把一樣,三批同時放行");
        } else {
            append(
                &self.p("pages-blocked"),
                "兩種跑法不一樣,看 page-gate.txt\n",
            )?;
            // 三批同時沒放行,那一趟的結果都不算
            let all: String = ls
                .iter()
                .flat_map(|(b, ks)| {
                    ks.iter()
                        .map(move |k| format!("{b}\t{k}\t三批同時沒放行\n"))
                })
                .collect();
            fs::write(b.join("todo-gate.tsv"), all).map_err(|e| e.to_string())?;
            append(&self.p("not-counted.tsv"), &format!("{}\n", tail(&b)))?;
            self.say(&format!(
                "頁面兩種跑法有 {} 把不一樣:頁面先不跑,其他的繼續",
                d.len()
            ));
        }
        // 最後才寫這個檔:寫好了才算比過
        fs::write(
            self.p("page-gate.txt"),
            format!("{} 把,不一樣 {}\n{t}", x.len(), d.len()),
        )
        .map_err(|e| e.to_string())?;
        Ok(None)
    }

    fn all(&self) -> R<i32> {
        let half = self.pick_up()?;
        if let Some(w) = half {
            return self.halt(&w);
        }
        loop {
            if self.p("STOPPED").exists() {
                println!("這台停著:{}", read(&self.p("STOPPED"))?.trim());
                return Ok(3);
            }
            if let Some(w) = self.asked() {
                return self.halt(&w);
            }
            // 要先編譯的那幾把頁面測試也在這裡放行,所以多留 20 分鐘
            let page_ok =
                rules::page_wait(now()).is_none() && rules::page_wait(now() + 1200).is_none();
            if let Some(w) = self.controls(page_ok)? {
                return self.halt(&w);
            }
            let s = State::load(&self.j.out)?;
            let page_ok = page_ok && first(&self.p("controls.tsv"))?.contains("page");
            if let Some(w) = self.f01_done(&s)? {
                return self.halt(&w);
            }
            let blocked = self.p("pages-blocked").exists();
            let n = next(&s, &self.order, self.lane, page_ok, blocked, &|k| {
                self.kind(k)
            });
            let over = |bs: &[String]| {
                bs.iter()
                    .find(|b| s.tries.get(*b).is_some_and(|n| *n >= TRIES))
                    .cloned()
            };
            let why = match n {
                Next::Done => break,
                Next::Wait => {
                    self.say("剩下的是頁面測試,22:20 到 00:10 不跑,等到 00:10");
                    let t = rules::page_wait(now() + 1200).map(|s| s + 1200);
                    self.nap(rules::page_wait(now()).or(t).unwrap_or(60).min(7200) + 2);
                    continue;
                }
                Next::Knives(b, night) => {
                    if let Some(b) = over(std::slice::from_ref(&b)) {
                        return self.halt(&format!("{b} 跑了 {TRIES} 趟還有不算的"));
                    }
                    let l = self.left(&s, &b, Some(night));
                    let (w, _) = self.go(&b, std::slice::from_ref(&l), false, 1)?;
                    w
                }
                Next::Pages(bs) => {
                    let streams = fs::read_to_string(self.p("page-streams")).unwrap_or_default();
                    let streams: usize = streams.trim().parse().unwrap_or(0);
                    if let Some(b) = over(&bs) {
                        return self.halt(&format!("{b} 跑了 {TRIES} 趟還有不算的"));
                    } else if streams == 0 {
                        self.probe()?.err()
                    } else if streams > 1 && !self.p("page-gate.txt").exists() {
                        self.gate(&bs)?
                    } else {
                        // 一次一批時每趟少放幾批,中途斷了丟得少
                        let n = if streams > 1 {
                            PAGE_CHUNK
                        } else {
                            PAGE_CHUNK / 3
                        };
                        let ls: Vec<_> =
                            bs.iter().take(n).map(|b| self.left(&s, b, None)).collect();
                        let k = streams.min(ls.len());
                        self.go(&format!("PAGES-{}", bs[0]), &ls, true, k)?.0
                    }
                }
                Next::Late(ks) => {
                    let pages = self.is_page(&ks[0]);
                    let (n, name) = if self.in_f01(&ks[0]) {
                        (if pages { 8 } else { 400 }, "LATE-F")
                    } else if pages {
                        (8, "LATE-P")
                    } else {
                        (400, "LATE-C")
                    };
                    let ls: Vec<_> = ks
                        .chunks(n)
                        .enumerate()
                        .map(|(i, k)| (format!("{name}-{}", i + 1), k.to_vec()))
                        .collect();
                    if s.tries.get(&ls[0].0).is_some_and(|n| *n >= TRIES) {
                        return self.halt("逾時的單獨補跑好幾趟還有不算的");
                    }
                    self.go(if pages { "LATE-PAGES" } else { "LATE" }, &ls, pages, 1)?
                        .0
                }
            };
            if let Some(w) = why {
                return self.halt(&w);
            }
        }
        let s = State::load(&self.j.out)?;
        let mine: Vec<&String> = s
            .mine(&self.order, self.lane)
            .into_iter()
            .flat_map(|b| &b.1)
            .collect();
        let miss = mine.iter().filter(|k| !s.valid.contains(**k)).count();
        self.say(&format!(
            "這台跑完:{} 把,算數 {},還不能算 {miss}{}",
            mine.len(),
            mine.len() - miss,
            match miss {
                0 => "",
                _ if self.p("pages-blocked").exists() => "(頁面還沒放行;其他的看 parked.tsv)",
                _ => "(看 parked.tsv)",
            }
        ));
        Ok(i32::from(miss > 0))
    }

    fn in_f01(&self, k: &String) -> bool {
        let f = |b: &&(String, Vec<String>)| b.0.starts_with("F-") && b.1.contains(k);
        self.order.batches.iter().any(|b| f(&b))
    }

    /// 給另一席逐把看紅因用的單子。另外兩台要拿這一份的雜湊才開得了。
    fn f01_sheet(&self, b: &str, ks: &[String]) -> R<()> {
        let mut t = String::from("編號\t刀檔\t改的檔\t應該紅的測試\t結果\t紅了哪些\t紅的那一句\n");
        // 每一把用最後一次有記進「算數、要人看」的那一趟;壞掉的帳本不擋
        let not = first(&self.p("not-counted.tsv"))?;
        let void: BTreeSet<Vec<String>> = table(&self.p("voided.tsv"))?.into_iter().collect();
        let mut told: BTreeMap<String, String> = BTreeMap::new();
        for r in table(&self.p("valid.tsv"))?.into_iter().filter(|r| {
            r.len() == 4
                && ks.contains(&r[0])
                && !not.contains(&r[3])
                && !void.contains(&vec![r[0].clone(), r[3].clone()])
        }) {
            told.insert(r[0].clone(), r[3].clone());
        }
        // 要人看的:不管別的地方有沒有咬到,都寫為什麼要人看
        let mut parked: BTreeMap<String, (String, String)> = BTreeMap::new();
        for r in table(&self.p("parked.tsv"))?
            .into_iter()
            .filter(|r| r.len() == 4)
        {
            parked.insert(r[0].clone(), (r[2].clone(), r[3].clone()));
        }
        for k in ks {
            let v = self.plan.get("knives").get(k);
            let f = |n: &str| v.get(n).str().unwrap_or("?").to_owned();
            let (st, why, line) = if let Some((w, p)) = parked.get(k) {
                (w.clone(), format!("要人看,在 {p}"), String::new())
            } else {
                told.get(k)
                    .and_then(|p| {
                        subs(&self.p("passes").join(p))
                            .iter()
                            .flat_map(|s| {
                                let l = ledger(s).unwrap_or_default();
                                l.into_iter().map(move |r| (r, s.clone()))
                            })
                            .find(|(r, _)| r.knife == *k)
                    })
                    .map_or(
                        ("沒有列".to_owned(), String::new(), String::new()),
                        |(r, s)| (r.status.clone(), r.failed.join(" "), red_line(&s, k)),
                    )
            };
            t += &format!(
                "{k}\t{}\t{}\t{}\t{st}\t{why}\t{line}\n",
                f("at"),
                f("file"),
                f("expect_fail"),
            );
        }
        let p = self.p("F-01-逐把看.tsv");
        if p.exists() {
            if read(&p)? == t {
                return Ok(());
            }
            let old = self.p(&format!("F-01-逐把看.舊-{}.tsv", now()));
            fs::rename(&p, old).map_err(|e| e.to_string())?;
            self.say(&format!("{b} 有重跑過,單子換了:看過舊的那張,要重看"));
        }
        fs::write(&p, t).map_err(|e| e.to_string())?;
        self.say(&format!(
            "{b} 的逐把單子好了({} 把),sha256 {}",
            ks.len(),
            sha(&p)?
        ));
        Ok(())
    }
}

/// 底下的夾,照名字排。
pub fn subs(d: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(d)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    v.sort();
    v
}

/// 引擎寫在 `run.out` 的那幾句:`BIT` 那一行底下的 `PANIC`(哪一行)和 `REASON`(那句話),最多三個。
/// 沒有就是空的,不猜。一行一把,不能有 tab。
pub fn red_line(s: &Path, k: &str) -> String {
    let mut fs: Vec<PathBuf> = fs::read_dir(s)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| tail(p).starts_with("run") && tail(p).ends_with(".out"))
        .collect();
    fs.sort();
    let mut said: Vec<String> = Vec::new();
    for f in fs {
        let t = String::from_utf8_lossy(&fs::read(f).unwrap_or_default()).into_owned();
        let mut on = false;
        for l in t.lines() {
            if let Some(r) = l.strip_prefix("BIT ") {
                // 沿用以前結果的那一行沒有句子,不能把真的清掉
                on = r.split_whitespace().next() == Some(k) && !r.contains(" reused=1 ");
                if on {
                    said.clear(); // 後面又跑過的那次才算
                }
            } else if !l.starts_with("  ") {
                on = false;
            } else if on && said.len() < 6 {
                let l = l.trim();
                if let Some(x) = l.strip_prefix("PANIC ").or(l.strip_prefix("REASON ")) {
                    said.push(x.replace('\t', " "));
                }
            }
        }
    }
    // 單子要給別人看:家目錄不留
    let home = std::env::var("HOME").unwrap_or_default();
    let t = said.join(" ; ");
    if home.len() > 1 {
        t.replace(&home, "~")
    } else {
        t
    }
}

/// 一批裡沒咬到、紅在別處的。帳本壞了也要撈得到:一行一行讀,再看引擎印的字。
pub fn not_bitten(s: &Path) -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    let mut add = |k: &str, st: &str| {
        let w = match st {
            "SURVIVED" => "沒咬到",
            "NOT-FALLEN" => "紅在別處",
            _ => return,
        };
        if !out.iter().any(|(x, _)| x == k) {
            out.push((k.to_owned(), w));
        }
    };
    let text =
        |n: &str| String::from_utf8_lossy(&fs::read(s.join(n)).unwrap_or_default()).into_owned();
    for l in text("ledger.jsonl").lines() {
        for r in rules::read_ledger(l).unwrap_or_default() {
            add(&r.knife, &r.status);
        }
    }
    for l in text("run.out").lines() {
        let mut w = l.split_whitespace();
        if let (Some(st), Some(k)) = (w.next(), w.next()) {
            add(k, st);
        }
    }
    out
}

pub fn tail(d: &Path) -> String {
    d.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("?")
        .to_owned()
}

/// 上次留下、還在跑的引擎:指令列裡有這一趟的夾才是自己開的。
#[cfg(unix)]
pub fn kill_left(d: &Path, knife: &Path) {
    let Ok(o) = Command::new("ps")
        .args(["-axww", "-o", "pid=,args="])
        .output()
    else {
        return;
    };
    let want = format!("{}/", d.display());
    // 這支 aib-knife 是自己夾裡的那一份。要從頭比:監看程式自己的指令列裡也有這個路徑
    let knife = format!("{} --repo ", knife.display());
    // 自己跑的刀檔:指令列看不出是哪個夾,開的時候記了編號和指令,兩樣都對才停
    let own = fs::read_to_string(d.join("pid")).unwrap_or_default();
    let own = own.split_once('\t');
    let mut hit = false;
    for l in String::from_utf8_lossy(&o.stdout).lines() {
        let Some((p, a)) = l.trim().split_once(' ') else {
            continue;
        };
        let (p, a) = (p.trim(), a.trim().trim_start_matches("/bin/bash "));
        let ours = a.contains("knife-fleet run") && a.contains(&want)
            || a.starts_with(&knife)
            || own.is_some_and(|(q, c)| q == p && a.ends_with(c));
        if let (true, Ok(p)) = (ours, p.parse::<u32>()) {
            if p != std::process::id() {
                println!("停下上次留下的引擎 {p}");
                crate::kill_tree(p);
                hit = true;
            }
        }
    }
    if hit {
        std::thread::sleep(Duration::from_secs(2)); // 等它真的不見,不然會被當成有人在用
    }
}
#[cfg(not(unix))]
pub fn kill_left(_: &Path, _: &Path) {}

fn at(t: u64) -> String {
    // 台北時間,月日時分秒
    let s = t + 8 * 3600;
    let z = (s / 86400) as i64 + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (
        doy - (153 * mp + 2) / 5 + 1,
        if mp < 10 { mp + 3 } else { mp - 9 },
    );
    let _ = era;
    format!(
        "{m:02}-{d:02} {:02}:{:02}:{:02}",
        s / 3600 % 24,
        s / 60 % 60,
        s % 60
    )
}
fn stamp() -> String {
    at(now())
}

/// Mac 有 shasum,Linux 有 sha256sum,Windows 用 certutil。
pub fn sha(p: &Path) -> R<String> {
    let f = p.as_os_str();
    let tries: [(&str, Vec<&std::ffi::OsStr>); 3] = [
        ("shasum", vec!["-a".as_ref(), "256".as_ref(), f]),
        ("sha256sum", vec![f]),
        ("certutil", vec!["-hashfile".as_ref(), f, "SHA256".as_ref()]),
    ];
    for (c, a) in tries {
        if let Ok(o) = Command::new(c).args(a).output() {
            let t = String::from_utf8_lossy(&o.stdout).into_owned();
            if let Some(h) = t
                .split_whitespace()
                .map(|w| w.trim_start_matches('\\'))
                .find(|w| w.len() == 64 && w.bytes().all(|b| b.is_ascii_hexdigit()))
            {
                return Ok(h.to_owned());
            }
        }
    }
    Err(format!("{}:量不出雜湊", p.display()))
}

/// 每張收據最後的話。
pub fn words(o: &BTreeMap<&str, &str>) -> R<String> {
    let t = o
        .get("--words")
        .map_or(Ok(WORDS.into()), |f| read(Path::new(f)))?;
    if t.contains("還沒有人寫") || t.trim().is_empty() {
        return Err("收據最後的話還沒寫(--words 那個檔):這一輪的例外、公告、擋不到的事".into());
    }
    Ok(t)
}

pub fn go(a: &[String]) -> R<i32> {
    let o = opts(
        a,
        &[
            "--xtask",
            "--knife",
            "--repo",
            "--commit",
            "--host",
            "--lane",
            "--order",
            "--controls",
            "--out",
            "--hook",
            "--f01",
            "--words",
        ],
    )?;
    let need = |k: &str| o.get(k).copied().ok_or(format!("少 {k}"));
    let lane: usize = need("--lane")?.parse().map_err(|_| "--lane 不是數字")?;
    if !(1..=3).contains(&lane) {
        return Err("--lane 只有 1 到 3".into());
    }
    let f01 = o.get("--f01").copied().unwrap_or("").to_owned();
    if lane > 1 && (f01.len() != 64 || !f01.bytes().all(|b| b.is_ascii_hexdigit())) {
        return Err("第 2、3 台要給 --f01:另一席逐把看過的那份 F-01 單子的 sha256".into());
    }
    let commit = need("--commit")?.to_owned();
    if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("--commit 要完整 40 碼".into());
    }
    let out = abs(need("--out")?)?;
    fs::create_dir_all(&out).map_err(|e| format!("{}:{e}", out.display()))?;
    let j = Job {
        xtask: abs(need("--xtask")?)?,
        repo: abs(need("--repo")?)?,
        commit,
        host: need("--host")?.to_owned(),
        out: out.clone(),
        pages: false,
        stop: Some(out.join("stop")),
        quit_at_pause: true,
    };
    // 同一個夾同時只能有一個在跑;程式結束(被砍也算)鎖就放掉
    let lock = fs::File::create(out.join("lock")).map_err(|e| e.to_string())?;
    if lock.try_lock().is_err() {
        return Err("這個夾已經有一個在跑".into());
    }
    // 單子換了就不能接著跑
    let text = read(Path::new(need("--order")?))?;
    let kept = out.join("order.tsv");
    if kept.exists() {
        if read(&kept)? != text {
            return Err("單子和上次的不一樣;提交、引擎、單子換了要用新的夾重來".into());
        }
    } else {
        fs::write(&kept, &text).map_err(|e| e.to_string())?;
    }
    let same = format!(
        "{}\n{}\n{}\n{lane}\n",
        j.commit,
        sha(&j.xtask)?,
        sha(&abs(need("--knife")?)?)?
    );
    let who = out.join("same.txt");
    if who.exists() {
        if read(&who)? != same {
            return Err("提交、引擎或第幾台和上次不一樣,不能接著跑".into());
        }
    } else {
        fs::write(&who, &same).map_err(|e| e.to_string())?;
    }
    fs::write(out.join("f01.txt"), &f01).map_err(|e| e.to_string())?;
    let order = Order::read(&text)?;
    // 刀的內容由引擎在這個提交上排;單子上每一把都要在
    let full = out.join("full");
    if !full.join("plan.json").exists() {
        if full.exists() {
            fs::remove_dir_all(&full).map_err(|e| e.to_string())?;
        }
        plan(&j, "full", None, None)?;
    }
    let v = parse(&read(&full.join("plan.json"))?)?;
    if let Some(k) = order
        .batches
        .iter()
        .flat_map(|b| &b.1)
        .find(|k| v.get("knives").get(k) == &V::Null)
    {
        return Err(format!("單子上的 {k} 在這個提交裡沒有"));
    }
    let g = Go {
        knife: abs(need("--knife")?)?,
        controls: abs(need("--controls")?)?,
        hook: abs(need("--hook")?)?,
        j,
        order,
        lane,
        f01,
        plan: v,
        words: words(&o)?,
    };
    g.say(&format!("第 {lane} 台開始(單子 {} 把)", g.order.count()));
    let r = g.all();
    drop(lock);
    r
}

pub fn status(a: &[String]) -> R<i32> {
    let o = opts(a, &["--lane", "--order", "--out"])?;
    let need = |k: &str| o.get(k).copied().ok_or(format!("少 {k}"));
    let lane: usize = need("--lane")?.parse().map_err(|_| "--lane 不是數字")?;
    let (order, out) = (
        Order::read(&read(Path::new(need("--order")?))?)?,
        PathBuf::from(need("--out")?),
    );
    let s = State::load(&out)?;
    let mine = s.mine(&order, lane);
    let (mut all, mut ok, mut est) = (0, 0, 0.0);
    for (b, ks) in &mine {
        let left = ks.iter().filter(|k| s.open(k)).count();
        all += ks.len();
        ok += ks.iter().filter(|k| s.valid.contains(*k)).count();
        if left > 0 {
            est += secs(b, left);
        }
    }
    // 跑完的趟,真的秒數和估的比,拿來修剩下的
    let (mut real, mut guess) = (0.0, 0.0);
    for r in table(&out.join("tries.tsv"))? {
        let d = out.join("passes").join(&r[1]).join("closed");
        let Some(t) = fs::read_to_string(d)
            .ok()
            .and_then(|t| t.split('\t').next()?.parse::<f64>().ok())
        else {
            continue;
        };
        if page_batch(&r[0]) {
            continue; // 一趟有好幾批,不拿來修
        }
        if let Some((b, k)) = order.batches.iter().find(|b| b.0 == r[0]) {
            real += t;
            guess += secs(b, k.len());
        }
    }
    let f = if guess > 0.0 { real / guess } else { 1.0 };
    let done = mine
        .iter()
        .filter(|b| b.1.iter().all(|k| !s.open(k)))
        .count();
    println!(
        "這台 {all} 把,算數 {ok}({:.0}%);{done} / {} 批沒有剩;等單獨補跑 {};要人看 {};剩約 {:.1} 小時(估)",
        if all > 0 { ok as f64 * 100.0 / all as f64 } else { 0.0 },
        mine.len(),
        s.late.iter().filter(|k| !s.valid.contains(*k) && !s.parked.contains(*k)).count(),
        s.parked.len(),
        est * f / 3600.0
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_red_line_is_the_knifes_own() {
        let d = std::env::temp_dir().join(format!("kw-red-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let t = "BIT k1 secs=1\n  PANIC a.rs:1\n  REASON x\ty\nNOT-RUN k2 reason=baseline(Red)\nBIT k1 secs=0.0 reused=1 state=x\n  | PANIC no\nBIT k11 secs=1\n  PANIC b.rs:2\n";
        std::fs::write(d.join("run.out"), t).unwrap();
        let got = |k: &str| super::red_line(&d, k);
        assert_eq!(got("k1"), "a.rs:1 ; x y");
        assert_eq!(got("k11"), "b.rs:2");
        assert_eq!(got("k2"), "");
        std::fs::remove_dir_all(&d).unwrap();
    }

    use super::*;

    fn order() -> Order {
        Order::read("F-01\ta\nR-01\tb\nH-01\tc\nP-001\tp\nP-002\tq\nG-01\tg\n").unwrap()
    }
    fn set(x: &[&str]) -> BTreeSet<String> {
        x.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn what_comes_next() {
        let o = order();
        let page = |k: &str| (k == "p" || k == "q", k == "p" || k == "q" || k == "n");
        let all = |valid: &[&str], late: &[&str], parked: &[&str]| State {
            valid: set(valid),
            late: set(late),
            parked: set(parked),
            take: set(&["F-01", "R-01", "H-01", "P-001", "P-002", "G-01"]),
            ..State::default()
        };
        let n = |s: &State, ok, bl| next(s, &o, 2, ok, bl, &page);
        assert_eq!(
            n(&all(&[], &[], &[]), true, false),
            Next::Knives("F-01".into(), false)
        );
        let s = all(&["a", "b", "c"], &[], &[]);
        assert_eq!(
            n(&s, true, false),
            Next::Pages(vec!["P-001".into(), "P-002".into()])
        );
        assert_eq!(
            n(&s, false, false),
            Next::Knives("G-01".into(), false),
            "頁面不能跑的時段先跑別的"
        );
        assert_eq!(
            n(&s, true, true),
            Next::Knives("G-01".into(), false),
            "兩種跑法不一樣就不跑頁面"
        );
        let s = all(&["a", "b", "c", "g"], &[], &[]);
        assert_eq!(n(&s, false, false), Next::Wait);
        assert_eq!(n(&s, true, true), Next::Done);
        let s = all(&["a", "b", "g", "q"], &["c", "p"], &[]);
        assert_eq!(n(&s, true, false), Next::Late(vec!["c".into()]));
        let s = all(&["a", "b", "c", "g", "q"], &["c", "p"], &[]);
        assert_eq!(n(&s, true, false), Next::Late(vec!["p".into()]));
        assert_eq!(n(&s, false, false), Next::Wait);
        let s = all(&["a", "b", "c", "g", "q"], &["p"], &["p"]);
        assert_eq!(n(&s, true, false), Next::Done);
    }

    /// F-01 和 G-10 裡有頁面那支測試檔的刀:要分開跑,避開換日;F-01 沒跑完,後面的不先跑。
    #[test]
    fn page_tests_in_a_compile_batch_keep_out_of_the_night() {
        let o = Order::read("F-01\ta\nF-01\tn\nR-01\tb\nG-01\tn2\nG-02\tg\n").unwrap();
        let kind = |k: &str| (false, k.starts_with('n'));
        let n = |valid: &[&str], ok| {
            let s = State {
                valid: set(valid),
                take: set(&["R-01", "G-01", "G-02"]),
                ..State::default()
            };
            next(&s, &o, 1, ok, false, &kind)
        };
        assert_eq!(n(&[], true), Next::Knives("F-01".into(), false));
        assert_eq!(n(&["a"], true), Next::Knives("F-01".into(), true));
        // F-01 逾時的馬上補跑,不排到最後
        let l = |valid: &[&str], late: &[&str], page_ok| {
            let s = State {
                valid: set(valid),
                late: set(late),
                ..State::default()
            };
            next(&s, &o, 1, page_ok, false, &kind)
        };
        assert_eq!(l(&["n"], &["a"], true), Next::Late(vec!["a".into()]));
        assert_eq!(l(&["a"], &["n"], false), Next::Wait);
        assert_eq!(
            l(&["a", "n"], &["a"], true),
            Next::Knives("R-01".into(), false)
        );
        assert_eq!(n(&["a"], false), Next::Wait);
        assert_eq!(n(&["a", "n"], false), Next::Knives("R-01".into(), false));
        assert_eq!(
            n(&["a", "n", "b"], false),
            Next::Knives("G-02".into(), false)
        );
        assert_eq!(n(&["a", "n", "b", "g"], false), Next::Wait);
        assert_eq!(
            n(&["a", "n", "b", "g"], true),
            Next::Knives("G-01".into(), true)
        );
    }

    #[test]
    fn a_twin_never_goes_without_the_first() {
        let v = |x: &[&str]| x.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(whole(&v(&["kb-2", "ka"])), v(&["kb", "kb-2", "ka"]));
        assert_eq!(whole(&v(&["kb-3", "kb"])), v(&["kb", "kb-2", "kb-3"]));
    }

    #[test]
    fn what_counts_is_read_from_whole_rows_only() {
        let d = std::env::temp_dir().join(format!("knife-watch-t-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir(&d).unwrap();
        let w = |n: &str, t: &str| fs::write(d.join(n), t).unwrap();
        for i in 1..7 {
            fs::create_dir_all(d.join(format!("passes/00{i}"))).unwrap();
        }
        w(
            "valid.tsv",
            "a\tF\t\t001\nb\tF\t\t002\nc\tF\t\t003\nd\tF\t\t004\ne\tF\t\t005\nf\tF",
        );
        w("held.tsv", "002\n003\n");
        w("released.tsv", "003\n");
        w("parked.tsv", "d\tF\t沒咬到\t009\n");
        w("voided.tsv", "e\t005\n");
        // b 還扣著,d 有一次沒咬到,e 的基準後來紅了,f 那行只寫了一半
        assert_eq!(valid(&d).unwrap(), set(&["a", "c"]));
        append(&d.join("valid.tsv"), "g\tF\t\t006\n").unwrap();
        assert_eq!(valid(&d).unwrap(), set(&["a", "c", "g"]));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_clock_is_taipei() {
        assert_eq!(at(1_797_959_025), "12-23 01:03:45");
        assert_eq!(at(1_709_136_000), "02-29 00:00:00");
    }
}
