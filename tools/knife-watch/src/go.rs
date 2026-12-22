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
use crate::{abs, clean_new, clock, engine, ledger, now, pass, plan, read, rules, Job, Res, R};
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
/// 這一輪一定要寫在每張收據上的話。
const WORDS: &str = "維護者這次的例外(Andy 12-23 00:17「可以,換版後再跑」),安全席不同意。\n\
這個提交的 cargo-audit 是紅的:fips204 0.5.0,RUSTSEC-2026-0682(中 6.5)、RUSTSEC-2026-0707(低 3.7),aib-login-ticket 用到;處理方式由負責的人寫。\n\
擋不到:換家目錄擋不到鑰匙圈和 launchctl。\n";

struct Go {
    j: Job,
    knife: PathBuf,
    order: Order,
    lane: usize,
    controls: PathBuf,
    hook: PathBuf,
    f01: String,
    plan: V,
}

fn opts<'a>(a: &'a [String], known: &[&str]) -> R<BTreeMap<&'a str, &'a str>> {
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
fn table(p: &Path) -> R<Vec<Vec<String>>> {
    if !p.exists() {
        return Ok(Vec::new());
    }
    Ok(read(p)?
        .lines()
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect())
}
fn first(p: &Path) -> R<BTreeSet<String>> {
    Ok(table(p)?
        .into_iter()
        .filter_map(|r| r.into_iter().next())
        .collect())
}
fn append(p: &Path, t: &str) -> R<()> {
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
        .map_err(|e| format!("{}:{e}", p.display()))?;
    f.write_all(t.as_bytes())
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
        let not = first(&out.join("not-counted.tsv"))?;
        let mut tries = BTreeMap::new();
        for r in table(&out.join("tries.tsv"))? {
            *tries.entry(r[0].clone()).or_default() += 1;
        }
        Ok(State {
            valid: table(&out.join("valid.tsv"))?
                .into_iter()
                .filter(|r| r.get(3).is_none_or(|p| !not.contains(p)))
                .filter_map(|r| r.into_iter().next())
                .collect(),
            parked: first(&out.join("parked.tsv"))?,
            late: first(&out.join("timeout.tsv"))?,
            tries,
            take: first(&out.join("take"))?,
            give: first(&out.join("give"))?,
        })
    }
    fn open(&self, k: &String) -> bool {
        !self.valid.contains(k) && !self.parked.contains(k) && !self.late.contains(k)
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
    Knives(String),
    Pages(Vec<String>),
    /// 逾時的,一把一把單獨補跑;頁面和要編譯的分開
    Late(Vec<String>),
    /// 只剩頁面,但現在是不能跑頁面的時段
    Wait,
    Done,
}

fn next(
    s: &State,
    o: &Order,
    lane: usize,
    page_ok: bool,
    blocked: bool,
    page: &dyn Fn(&str) -> bool,
) -> Next {
    let mine = s.mine(o, lane);
    let left: Vec<&str> = mine
        .iter()
        .filter(|(_, ks)| ks.iter().any(|k| s.open(k)))
        .map(|(b, _)| b.as_str())
        .collect();
    let knives = left.iter().find(|b| !page_batch(b));
    let pages: Vec<String> = left
        .iter()
        .filter(|b| page_batch(b))
        .take(PAGE_CHUNK)
        .map(|b| (*b).to_owned())
        .collect();
    match left.first() {
        Some(b) if page_batch(b) && page_ok && !blocked => return Next::Pages(pages),
        Some(_) => {
            if let Some(b) = knives {
                return Next::Knives((*b).to_owned());
            }
            if !blocked {
                return Next::Wait;
            }
        }
        None => {}
    }
    let ks: BTreeSet<&String> = mine.iter().flat_map(|b| &b.1).collect();
    let (p, c): (Vec<String>, Vec<String>) = s
        .late
        .iter()
        .filter(|k| ks.contains(k) && !s.valid.contains(*k) && !s.parked.contains(*k))
        .cloned()
        .partition(|k| page(k));
    if !c.is_empty() {
        Next::Late(c)
    } else if p.is_empty() || blocked {
        Next::Done
    } else if page_ok {
        Next::Late(p)
    } else {
        Next::Wait
    }
}

impl Go {
    fn p(&self, n: &str) -> PathBuf {
        self.j.out.join(n)
    }
    fn say(&self, t: &str) {
        println!("{} {t}", clock());
        let _ = append(&self.p("progress.txt"), &format!("{} {t}\n", stamp()));
    }
    fn halt(&self, why: &str) -> R<i32> {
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

    /// 回結束碼;75 = 現在不行,等。
    fn hook(&self, when: &str, dir: &Path) -> R<i32> {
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
    fn ready(&self, dir: &Path) -> R<Option<String>> {
        let mut told = false;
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
    fn asked(&self) -> Option<String> {
        let t = fs::read_to_string(self.j.stop.as_ref()?).ok()?;
        Some(if t.trim().is_empty() {
            "有人要求停".into()
        } else {
            t.trim().into()
        })
    }

    fn dir(&self, name: &str) -> R<PathBuf> {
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
        let l = d.join("lists");
        fs::create_dir(&l).map_err(|e| e.to_string())?;
        let mut fs_ = Vec::new();
        for (n, ks) in lists {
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
        if rc != 0 {
            append(&d.join("closed"), "跑後的檢查沒過,這一趟不收\n")?;
            return Ok(Some(format!(
                "{name}:跑後的檢查沒過,這一趟不收,看 {}",
                tail(d)
            )));
        }
        let (mut v, mut p, mut t) = (String::new(), String::new(), String::new());
        let again = name.starts_with("LATE");
        for r in res {
            let row = format!("{}\t{}\t{}\t{pn}\n", r.knife, r.batch, r.why);
            match r.why {
                "" => v += &row,
                "逾時" if !again => t += &row,
                // 基準紅了、連續沒跑成而停的:查完再跑一次,不算這把的結果
                "沒跑成" if why.is_some() => {}
                "沒咬到" | "紅在別處" | "沒跑成" | "逾時" => p += &row,
                _ => {} // 太久、沒有列:下一趟再跑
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

    fn receipt(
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
        let mut subs: Vec<PathBuf> = fs::read_dir(d)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .collect();
        subs.sort();
        for s in subs.iter().filter(|s| s.join("ledger.jsonl").exists()) {
            t += &format!(
                "帳本 {} sha256 {}\n",
                s.file_name().and_then(|n| n.to_str()).unwrap_or("?"),
                sha(&s.join("ledger.jsonl"))?
            );
        }
        t += WORDS;
        fs::write(d.join("receipt.txt"), t).map_err(|e| e.to_string())
    }

    /// 上次斷電或被砍掉的那一趟:要編譯的,離綠的基準夠近的照收;頁面的沒有批尾,整趟重跑。
    fn pick_up(&self) -> R<()> {
        let base = self.p("passes");
        let Ok(l) = fs::read_dir(&base) else {
            return Ok(());
        };
        let mut ds: Vec<PathBuf> = l.flatten().map(|e| e.path()).collect();
        ds.sort();
        for d in ds.iter().filter(|d| !d.join("closed").exists()) {
            kill_left(d);
            clean_new(&d.join("roots-before.txt"));
            let n = d.file_name().and_then(|n| n.to_str()).unwrap_or("?");
            if n.contains("PAGES") || n.contains("control") || self.hook("after", d)? != 0 {
                append(&d.join("closed"), "上次斷了,不收\n")?;
                self.say(&format!("上次斷在 {n},那一趟不收,會重跑"));
                continue;
            }
            let mut v = String::new();
            for s in fs::read_dir(d)
                .map_err(|e| e.to_string())?
                .flatten()
                .map(|e| e.path())
            {
                if !s.join("ledger.jsonl").exists() {
                    continue;
                }
                let b = s
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("?")
                    .to_owned();
                let pl = rules::read_plan(&read(&s.join("plan.json"))?)?;
                let rows = ledger(&s)?;
                let bad: BTreeSet<String> = rules::void(&rows, &pl, None).into_iter().collect();
                for r in rows
                    .iter()
                    .filter(|r| r.status == "BIT" && !bad.contains(&r.knife))
                {
                    v += &format!("{}\t{b}\t\t{n}\n", r.knife);
                }
            }
            append(&self.p("valid.tsv"), &v)?;
            append(&d.join("closed"), "上次斷了,照收算數的\n")?;
            self.say(&format!(
                "上次斷在 {n},收下 {} 把,其他重跑",
                v.lines().count()
            ));
        }
        Ok(())
    }

    /// 三把對照。回 Some = 停的原因。頁面那把只在能跑頁面的時段跑。
    fn controls(&self, page_ok: bool) -> R<Option<String>> {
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
            let t0 = now();
            self.say(&format!("對照 {n}:應該是 {want}"));
            let o = engine(&self.j, &self.knife)
                .arg("--repo")
                .arg(&self.j.repo)
                .args(["--from-commit", &self.j.commit])
                .arg(self.controls.join(format!("{n}.sh")))
                .output()
                .map_err(|e| format!("aib-knife 開不了:{e}"))?;
            let t = String::from_utf8_lossy(&o.stdout).into_owned()
                + &String::from_utf8_lossy(&o.stderr);
            fs::write(d.join("run.out"), &t).map_err(|e| e.to_string())?;
            let got: Vec<&str> = t
                .lines()
                .filter_map(|l| l.split_whitespace().next())
                .filter(|w| ["BIT", "SURVIVED", "NOT-FALLEN", "NOT-RUN"].contains(w))
                .collect();
            let good = got == [want] && o.status.success() == (want == "BIT");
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
            if rc != 0 {
                return Ok(Some(format!("對照 {n}:跑後的檢查沒過,看 {}", tail(&d))));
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

    fn left(&self, s: &State, b: &str) -> (String, Vec<String>) {
        let ks = self.order.batches.iter().find(|x| x.0 == b).map(|x| &x.1);
        (
            b.to_owned(),
            ks.into_iter()
                .flatten()
                .filter(|k| s.open(k))
                .cloned()
                .collect(),
        )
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
        let d = rules::same(&x, &y);
        let t = d.iter().map(|l| format!("{l}\n")).collect::<String>();
        fs::write(
            self.p("page-gate.txt"),
            format!("{} 把,不一樣 {}\n{t}", x.len(), d.len()),
        )
        .map_err(|e| e.to_string())?;
        if d.is_empty() {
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
        Ok(None)
    }

    fn all(&self) -> R<i32> {
        self.pick_up()?;
        loop {
            if self.p("STOPPED").exists() {
                println!("這台停著:{}", read(&self.p("STOPPED"))?.trim());
                return Ok(3);
            }
            if let Some(w) = self.asked() {
                return self.halt(&w);
            }
            let page_ok = rules::page_wait(now()).is_none();
            if let Some(w) = self.controls(page_ok)? {
                return self.halt(&w);
            }
            let s = State::load(&self.j.out)?;
            let page_ok = page_ok && first(&self.p("controls.tsv"))?.contains("page");
            let blocked = self.p("pages-blocked").exists();
            let n = next(&s, &self.order, self.lane, page_ok, blocked, &|k| {
                self.is_page(k)
            });
            let over = |bs: &[String]| {
                bs.iter()
                    .find(|b| s.tries.get(*b).is_some_and(|n| *n >= TRIES))
                    .cloned()
            };
            let why = match n {
                Next::Done => break,
                Next::Wait => {
                    self.say("只剩頁面批,22:40 到 00:10 不跑,等到 00:10");
                    self.nap(rules::page_wait(now()).unwrap_or(60).min(6000) + 2);
                    continue;
                }
                Next::Knives(b) => {
                    if let Some(b) = over(std::slice::from_ref(&b)) {
                        return self.halt(&format!("{b} 跑了 {TRIES} 趟還有不算的"));
                    }
                    let l = self.left(&s, &b);
                    let (w, _) = self.go(&b, std::slice::from_ref(&l), false, 1)?;
                    if b.starts_with("F-") && w.is_none() {
                        let s = State::load(&self.j.out)?;
                        let bad =
                            l.1.iter()
                                .any(|k| s.parked.contains(k) || s.late.contains(k));
                        if bad || self.left(&s, &b).1.is_empty() {
                            self.f01_sheet(&b)?;
                        }
                        if bad {
                            return self.halt(&format!("{b} 不是全部咬到,後面都不跑"));
                        }
                    }
                    w
                }
                Next::Pages(bs) => {
                    if !self.p("page-gate.txt").exists() {
                        self.gate(&bs)?
                    } else if let Some(b) = over(&bs) {
                        return self.halt(&format!("{b} 跑了 {TRIES} 趟還有不算的"));
                    } else {
                        let ls: Vec<_> = bs.iter().map(|b| self.left(&s, b)).collect();
                        self.go(&format!("PAGES-{}", bs[0]), &ls, true, 3.min(ls.len()))?
                            .0
                    }
                }
                Next::Late(ks) => {
                    let pages = self.is_page(&ks[0]);
                    let (n, name) = if pages {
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

    /// 給另一席逐把看紅因用的單子。另外兩台要拿這一份的雜湊才開得了。
    fn f01_sheet(&self, b: &str) -> R<()> {
        let mut t = String::from("編號\t刀檔\t改的檔\t應該紅的測試\t結果\t紅了哪些\n");
        let mut rows: BTreeMap<String, rules::Row> = BTreeMap::new();
        let ds = fs::read_dir(self.p("passes")).map_err(|e| e.to_string())?;
        let mut ds: Vec<PathBuf> = ds.flatten().map(|e| e.path().join(b)).collect();
        ds.sort();
        for d in ds.iter().filter(|d| d.is_dir()) {
            rows.extend(ledger(d)?.into_iter().map(|r| (r.knife.clone(), r)));
        }
        for r in rows.values() {
            let k = self.plan.get("knives").get(&r.knife);
            let f = |n: &str| k.get(n).str().unwrap_or("?").to_owned();
            t += &format!(
                "{}\t{}\t{}\t{}\t{}\t{}\n",
                r.knife,
                f("at"),
                f("file"),
                f("expect_fail"),
                r.status,
                r.failed.join(" ")
            );
        }
        let p = self.p("F-01-逐把看.tsv");
        fs::write(&p, t).map_err(|e| e.to_string())?;
        self.say(&format!(
            "F-01 的逐把單子好了({} 把),sha256 {}",
            rows.len(),
            sha(&p)?
        ));
        Ok(())
    }
}

fn tail(d: &Path) -> String {
    d.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("?")
        .to_owned()
}

/// 上次留下、還在跑的引擎:指令列裡有這一趟的夾才是自己開的。
#[cfg(unix)]
fn kill_left(d: &Path) {
    let Ok(o) = Command::new("ps")
        .args(["-axww", "-o", "pid=,args="])
        .output()
    else {
        return;
    };
    let want = format!("{}/", d.display());
    for l in String::from_utf8_lossy(&o.stdout).lines() {
        let Some((p, a)) = l.trim().split_once(' ') else {
            continue;
        };
        if let (true, true, Ok(p)) = (a.contains("knife-fleet run"), a.contains(&want), p.parse()) {
            println!("停下上次留下的引擎 {p}");
            crate::kill_tree(p);
        }
    }
}
#[cfg(not(unix))]
fn kill_left(_: &Path) {}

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
        let page = |k: &str| k == "p" || k == "q";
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
            Next::Knives("F-01".into())
        );
        let s = all(&["a", "b", "c"], &[], &[]);
        assert_eq!(
            n(&s, true, false),
            Next::Pages(vec!["P-001".into(), "P-002".into()])
        );
        assert_eq!(
            n(&s, false, false),
            Next::Knives("G-01".into()),
            "頁面不能跑的時段先跑別的"
        );
        assert_eq!(
            n(&s, true, true),
            Next::Knives("G-01".into()),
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

    #[test]
    fn the_clock_is_taipei() {
        assert_eq!(at(1_797_959_025), "12-23 01:03:45");
        assert_eq!(at(1_709_136_000), "02-29 00:00:00");
    }
}
