//! 引擎不排的刀(寫在工作流程裡的、指令兩個字黏在一起的、自己跑的刀檔),在一台 Mac 上一次跑完。
//!
//!   knife-watch rest --xtask X --knife Y --repo R --commit C --host H --ids 名單.tsv
//!                    --controls 夾 --out 夾 --hook 指令檔
//!
//! 刀的內容由 `aib-xtask knife-spec` 在這個提交上列;每趟 40 把交給 `aib-knife --spec`。
//! 算數、要人看、停、接著跑的規矩和 `go` 一樣;`total` 也收這個夾。
use crate::cut::Order;
use crate::go::{append, first, not_bitten, opts, sha, subs, table, tail, valid, Go};
use crate::json::{parse, quote, V};
use crate::rules::{self, Knife, Live, Stop};
use crate::{abs, now, read, Job, R};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

/// (編號, knife-spec 的那一筆, 測試和指令)
type One = (String, V, Knife);

/// 一趟幾把。每趟都從頭編一次,太少浪費;太多,中途停了丟得多。
const CHUNK: usize = 40;
/// 一把沒結果幾次就先擱著。不算沒咬到:原因修好,`tries.tsv` 移開就重數。
const TRIES: usize = 2;
/// 連續幾個不同指令的基準紅,就當作是這台的環境壞了,停。
const REDS: usize = 3;
/// 自己跑的刀檔。它自己不查「沒改的時候是不是綠的」,所以先跑 `pre`,綠了才准跑。
struct Own {
    path: &'static str,
    /// 跑起來印幾把咬到
    n: usize,
    /// 名單上幾行(errorcode 另外 2 把有編號,在大跑裡)
    rows: usize,
    /// 每把咬到會印的字
    bit: &'static str,
    /// 全對時最後會印的那一行
    last: &'static str,
    /// 先跑的測試,和它綠的時候會印的字
    pre: &'static [&'static str],
    green: &'static str,
}
const SCRIPTS: [Own; 2] = [
    Own {
        path: "scripts/release/mainline-green-knives.sh",
        n: 25,
        rows: 25,
        bit: ": BITES (",
        last: "mainline-green knives: all bit",
        pre: &["bash", "scripts/release/mainline-green-test.sh"],
        green: "mainline-green tests: all held",
    },
    Own {
        path: "scripts/knives-errorcode.sh",
        n: 4,
        rows: 2,
        bit: "BITES",
        last: "knives-errorcode: 4/4 bite, E0 negative arm misses",
        pre: &[
            "cargo",
            "test",
            "-p",
            "aib-core",
            "--locked",
            "--lib",
            "all_lists_every_code_once_in_contract_order",
        ],
        green: "test result: ok. 1 passed; 0 failed;",
    },
];

/// 自己跑的刀檔印的字裡,有沒有一把沒咬到。停在半路、斷電的也看。
/// 引擎把「編不過」當紅在別處,要人看,這裡也一樣。只有兩種不算:被訊號砍掉的(`rc=-`),
/// 和 errorcode 的 E0,它本來就要那樣(前面剛好兩把 KNIFE-BUILD 咬到的那一行)。
/// 我們自己停的不會印出假的:`kill_tree` 先凍住整串才砍。
fn script_missed(path: &str, text: &str) -> bool {
    let e = path.ends_with("knives-errorcode.sh");
    let mut built = 0;
    text.lines().any(|l| {
        let build = l.starts_with("KNIFE-BUILD ");
        built += usize::from(build && l.contains(": BITES"));
        let ran = l.contains(" rc=0 ") || !l.trim_end().ends_with("=[]");
        let none = l.contains(" rc=-") || build && built == 2 && l.contains(" rc=101 ");
        l.contains(": MISSES") && (!e || ran || !none)
            // 改壞的字連對的情形都弄壞;該放過的卻沒放過:都不是咬到,要人看
            || !e && l.contains(": INVALID")
            || l.contains("E0 negative arm wanted")
    })
}

/// 每一趟印的字再掃一次:沒咬到、紅在別處的,不管帳有沒有記到,都算要人看。
/// 監看程式被砍、引擎又多活了一下印出來的,只有這裡看得到。回(刀, 自己跑的刀檔)。
pub fn seen_bad(out: &Path) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut k, mut s) = (BTreeSet::new(), BTreeSet::new());
    for d in subs(&out.join("passes")) {
        if tail(&d).ends_with("-rest") {
            k.extend(not_bitten(&d).into_iter().map(|x| x.0));
        } else if let Ok(p) = read(&d.join("path")) {
            let p = p.trim().to_owned();
            let t = fs::read(d.join("run.out")).unwrap_or_default();
            if script_missed(&p, &String::from_utf8_lossy(&t)) {
                s.insert(p);
            }
        }
    }
    (k, s)
}

/// 一個夾現在的帳。
struct Tally {
    all: usize,
    ok: usize,
    parked: usize,
    /// 不算數、也沒有「沒咬到」的
    none: Vec<String>,
}
fn tally(out: &Path, ids: &BTreeSet<String>) -> R<Tally> {
    let (ok, mut parked) = (valid(out)?, first(&out.join("parked.tsv"))?);
    parked.extend(seen_bad(out).0);
    let of = |k: &&String| (ok.contains(*k), parked.contains(*k));
    Ok(Tally {
        all: ids.len(),
        ok: ids.iter().filter(|k| of(k) == (true, false)).count(),
        parked: ids.iter().filter(|k| of(k).1).count(),
        none: ids
            .iter()
            .filter(|k| of(k) == (false, false))
            .cloned()
            .collect(),
    })
}

/// 名單上沒編號、自己跑的那幾行。沒有 = 這次不跑刀檔;有就要剛好是 SCRIPTS 那幾支,多一支少一支都不行。
pub const OWN: &str = "刀檔自己跑";
pub fn rows() -> usize {
    SCRIPTS.iter().map(|s| s.rows).sum()
}
pub fn own_rows(text: &str) -> R<bool> {
    let n = text
        .lines()
        .filter(|l| l.strip_prefix("-\t") == Some(OWN))
        .count();
    if n != 0 && n != rows() {
        return Err(format!(
            "名單上自己跑的刀檔有 {n} 把,這支只會跑 {} 把:有新增或拿掉的,先改 SCRIPTS",
            rows()
        ));
    }
    Ok(n > 0)
}

/// 名單上這支要跑的。
pub fn mine(text: &str) -> BTreeSet<String> {
    kinds(text).into_keys().collect()
}
/// 同上,連類別。
pub fn kinds(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, w)| w.starts_with("aib-knife"))
        .map(|(k, w)| (k.to_owned(), w.to_owned()))
        .collect()
}

/// 只看,不動:`knife-watch rest-look 夾`
pub fn look(out: &Path) -> R<i32> {
    let t = tally(out, &mine(&read(&out.join("order.tsv"))?))?;
    println!(
        "引擎不排的 {} 把:算數 {},要人看 {},還沒有結果 {}",
        t.all,
        t.ok,
        t.parked,
        t.none.len()
    );
    for (n, st) in scripts(out)? {
        println!("自己跑的刀檔 {n}:{}", st.word());
    }
    Ok(0)
}

/// 刀檔裡沒加引號的變數,跑的時候 shell 會照空白拆開;列刀的程式沒有拆,這裡補上。
fn split_words(cmd: &[String]) -> Vec<String> {
    cmd.iter()
        .flat_map(|w| {
            if w.starts_with("--") {
                w.split(' ').map(str::to_owned).collect()
            } else {
                vec![w.clone()]
            }
        })
        .collect()
}

/// 名單上的刀,指令相同的排在一起。
fn pick(all: &V, ids: &BTreeSet<String>) -> R<Vec<One>> {
    if ids.is_empty() {
        return Err("名單上沒有這支要跑的刀".into());
    }
    let V::Arr(ks) = all.get("knives") else {
        return Err("knife-spec 印的看不懂".into());
    };
    let mut out = Vec::new();
    for k in ks {
        let f = |n: &str| k.get(n).str().map(str::to_owned);
        let (Some(id), Some(test)) = (f("name"), f("expect_fail")) else {
            return Err("knife-spec 有一把少欄位".into());
        };
        if !ids.contains(&id) {
            continue;
        }
        let cmd = split_words(&k.get("cmd").strs());
        if cmd.iter().any(|w| w.contains(' ')) || rules::at_night(&cmd) {
            return Err(format!("{id} 的指令不能這樣跑:{}", cmd.join(" ")));
        }
        out.push((id, k.clone(), Knife { test, cmd }));
    }
    let got: BTreeSet<&String> = out.iter().map(|x| &x.0).collect();
    if let Some(k) = ids.iter().find(|k| !got.contains(k)) {
        return Err(format!("名單上的 {k} 在這個提交裡沒有"));
    }
    if got.len() != out.len() {
        return Err("knife-spec 有同樣的編號".into());
    }
    out.sort_by(|a, b| (&a.2.cmd, &a.0).cmp(&(&b.2.cmd, &b.0)));
    Ok(out)
}

/// 會改環境的兩類,看 [`wrap`]。
pub const ENV: [&str; 2] = ["短暫存夾", "不共用編譯夾"];
/// 類別後面括號裡的字。
pub fn how(w: &str) -> Option<&str> {
    Some(w.strip_suffix(')')?.split_once('(')?.1)
}
/// 拿掉 [`wrap`] 加在前面的 `env`:認是不是同一支測試時,只看它自己的指令。
pub fn plain(mut cmd: Vec<String>) -> Vec<String> {
    if cmd.first().is_some_and(|w| w == "env") {
        if let Some(i) = cmd.iter().position(|w| w == "cargo") {
            cmd.drain(..i);
        }
    }
    cmd
}

/// 要特別跑的兩類,指令前面加 `env`;測試和刀本身不變。引擎自己會設這兩個變數,所以只能從指令改:
/// `(短暫存夾)`:考題把暫存夾的路徑當長度考,引擎多包一層就超過(macOS)。改用很短的一個。
/// `(不共用編譯夾)`:考題自己開 cargo 編小專案,跟引擎共用編譯夾就會找錯地方。
fn wrap(ks: &mut [One], text: &str, short: &str) -> R<()> {
    for l in text.lines() {
        let Some((id, w)) = l.split_once('\t') else {
            continue;
        };
        // 名單裡的別種(自己跑的刀檔、只在 Windows…)不歸這裡
        if !w.starts_with("aib-knife--spec") || w == "aib-knife--spec" {
            continue;
        }
        let env = match how(w).unwrap_or(w) {
            "短暫存夾" => vec![format!("TMPDIR={short}")],
            "不共用編譯夾" => vec!["-u".into(), "CARGO_TARGET_DIR".into()],
            "先拆黏字" => continue,
            _ => return Err(format!("{id} 的跑法看不懂:{w}")),
        };
        let k = ks
            .iter_mut()
            .find(|k| k.0 == id)
            .ok_or(format!("名單上的 {id} 沒挑到"))?;
        let old = std::mem::take(&mut k.2.cmd);
        k.2.cmd = std::iter::once("env".to_owned())
            .chain(env)
            .chain(old)
            .collect();
    }
    ks.sort_by(|a, b| (&a.2.cmd, &a.0).cmp(&(&b.2.cmd, &b.0)));
    Ok(())
}

/// 每個跑的夾用自己的一個,同一個夾停了再接還是同一個。
fn short_name(out: &Path) -> String {
    let h = out
        .to_string_lossy()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        });
    format!("/tmp/aib-{:08x}", h >> 32)
}

/// 短的那個暫存夾:只有自己能進。已經有、又不是自己的夾(或是連結),就停。
#[cfg(unix)]
fn short_dir(short: &str) -> R<()> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    let p = Path::new(short);
    if fs::DirBuilder::new().mode(0o700).create(p).is_ok() {
        return Ok(());
    }
    let mine = fs::metadata(std::env::var_os("HOME").unwrap_or_default()).map(|m| m.uid());
    match (fs::symlink_metadata(p), mine) {
        (Ok(m), Ok(u)) if m.is_dir() && m.uid() == u && m.mode() & 0o077 == 0 => Ok(()),
        _ => Err(format!("{short} 建不起來,或不是自己的夾")),
    }
}
#[cfg(not(unix))]
fn short_dir(_: &str) -> R<()> {
    Err("短暫存夾只在 macOS 和 Linux 用".into())
}

fn spec(ks: &[&One]) -> String {
    let one = |(id, v, k): &One| {
        let f = |n: &str| quote(v.get(n).str().unwrap_or(""));
        let cmd: Vec<String> = k.cmd.iter().map(|w| quote(w)).collect();
        format!(
            "{{\"name\":{},\"file\":{},\"old\":{},\"new\":{},\"expect_fail\":{},\"cmd\":[{}]}}",
            quote(id),
            f("file"),
            f("old"),
            f("new"),
            f("expect_fail"),
            cmd.join(",")
        )
    };
    let t: Vec<String> = ks.iter().map(|k| one(k)).collect();
    format!("{{\"noop\":true,\"knives\":[\n{}\n]}}\n", t.join(",\n"))
}

/// 這一趟哪幾把咬到而且算數:要在同一指令綠的基準之後 10 分鐘內;那個指令的基準後來沒有紅過。
/// aib-knife 換指令才查基準,所以從每個指令的第一把開始加秒數。
fn counted(text: &str, plan: &BTreeMap<String, Knife>) -> BTreeSet<String> {
    let red = rules::reds(text, plan);
    let (mut last, mut secs) = (None, 0.0);
    let mut seen = BTreeSet::new();
    let mut out = BTreeSet::new();
    for l in text.lines() {
        let mut w = l.split_whitespace();
        let (Some(st), Some(id)) = (w.next(), w.next()) else {
            continue;
        };
        if !["BIT", "SURVIVED", "NOT-FALLEN", "NOT-RUN"].contains(&st) {
            continue;
        }
        let Some(k) = plan.get(id) else { continue };
        if last != Some(&k.cmd) {
            (last, secs) = (Some(&k.cmd), 0.0);
        }
        let s = l
            .split_once(" secs=")
            .and_then(|x| x.1.split_whitespace().next()?.parse::<f64>().ok());
        if st == "NOT-RUN" && l.contains("UNDECIDED (Timeout)") {
            secs = 0.0; // 逾時以後引擎換新的夾,而且重查一次基準
            continue;
        }
        // 沒跑就沒有秒數,不花時間;有結果卻沒寫秒數的,當作太久,不算
        secs += s.unwrap_or(if st == "NOT-RUN" {
            0.0
        } else {
            rules::FRESH + 1.0
        });
        let twice = !seen.insert(id.to_owned());
        if twice || l.contains("reused=1") {
            out.remove(id);
        } else if st == "BIT"
            && l.contains(" failed=[")
            && secs <= rules::FRESH
            && !red.contains(&k.cmd)
        {
            out.insert(id.to_owned());
        }
    }
    out
}

/// 這一趟裡基準紅、而且紅以前自己沒有綠過的指令。
fn red_first(text: &str, plan: &BTreeMap<String, Knife>) -> BTreeSet<Vec<String>> {
    let (mut seen, mut out) = (BTreeSet::new(), BTreeSet::new());
    for l in text.lines() {
        let mut w = l.split_whitespace();
        let (Some(st), Some(k)) = (w.next(), w.next().and_then(|id| plan.get(id))) else {
            continue;
        };
        if st == "NOT-RUN" && l.contains("reason=baseline") {
            if !seen.contains(&k.cmd) {
                out.insert(k.cmd.clone());
            }
        } else if ["BIT", "SURVIVED", "NOT-FALLEN"].contains(&st) {
            seen.insert(k.cmd.clone());
        }
    }
    out
}

/// 下一趟跑哪幾把:試最少次的先;同一個指令的不拆到兩趟。
fn chunk<'a>(left: &[&'a One], n: &dyn Fn(&str) -> usize) -> Vec<&'a One> {
    let mut by: BTreeMap<(usize, &Vec<String>), Vec<&'a One>> = BTreeMap::new();
    let most = |c: &Vec<String>| {
        left.iter()
            .filter(|k| k.2.cmd == *c)
            .map(|k| n(&k.0))
            .max()
            .unwrap_or(0)
    };
    for k in left {
        by.entry((most(&k.2.cmd), &k.2.cmd)).or_default().push(k);
    }
    let mut out: Vec<&'a One> = Vec::new();
    for (_, mut ks) in by {
        if !out.is_empty() && out.len() + ks.len() > CHUNK {
            break;
        }
        ks.sort_by_key(|k| n(&k.0)); // 上次沒跑成的排在同指令的最後,才不會拖到別把
        out.extend(ks);
    }
    out
}

impl Go {
    /// 基準紅了:前面那些趟裡同一個指令咬到的也不算,會重跑。
    fn void_before(&self, text: &str, plan: &BTreeMap<String, Knife>, all: &[One]) -> R<()> {
        let red = red_first(text, plan);
        let ids: BTreeSet<&String> = all
            .iter()
            .filter(|k| red.contains(&k.2.cmd))
            .map(|k| &k.0)
            .collect();
        let t: String = table(&self.p("valid.tsv"))?
            .iter()
            .filter(|r| r.len() == 4 && ids.contains(&r[0]))
            .map(|r| format!("{}\t{}\n", r[0], r[3]))
            .collect();
        append(&self.p("voided.tsv"), &t)
    }

    /// 一趟:跑、收尾、記帳。回 Some = 停的原因。
    fn one_rest(&self, ks: &[&One], all: &[One]) -> R<Option<String>> {
        let d = self.dir("rest")?;
        if let Some(w) = self.ready(&d)? {
            append(&d.join("closed"), "沒開跑\n")?;
            return Ok(Some(w));
        }
        // 每趟開始前都看一次:別人清過 /tmp 的話要先建回來,不然考題會紅在環境
        if let Some(p) = ks
            .iter()
            .find_map(|k| k.2.cmd.get(1)?.strip_prefix("TMPDIR="))
        {
            short_dir(p)?;
        }
        let t0 = now();
        let f = d.join("spec.json");
        fs::write(&f, spec(ks)).map_err(|e| e.to_string())?;
        let plan: BTreeMap<String, Knife> = ks.iter().map(|k| (k.0.clone(), k.2.clone())).collect();
        self.say(&format!("開始 {}:{} 把", tail(&d), ks.len()));
        let (mut live, mut reds) = (Live::default(), BTreeSet::new());
        let mut broken = false; // 是這台的環境,不是刀
        let mut look = |l: &str| {
            let k = l.split_whitespace().nth(1).and_then(|id| plan.get(id));
            if let (true, Some(k)) = (
                l.starts_with("NOT-RUN ") && l.contains("reason=baseline"),
                k,
            ) {
                reds.insert(k.cmd.clone());
                if reds.len() >= REDS {
                    broken = true;
                    return Some(format!("連續 {REDS} 個指令的基準都紅,先看這台的環境"));
                }
            } else if k.is_some()
                && ["BIT ", "SURVIVED ", "NOT-FALLEN "]
                    .iter()
                    .any(|w| l.starts_with(w))
            {
                reds.clear();
            }
            match live.line(l, &plan)? {
                Stop::Survived(k) => Some(format!("{k} 沒咬到")),
                Stop::ThreeNotRun(t) => {
                    broken = true;
                    Some(format!("連續太多把沒跑成:{}", t.join("、")))
                }
                Stop::BaselineRed(_) => None,
            }
        };
        let awake = std::time::Instant::now();
        let (mut why, out) = self.knives(&d, &[f], true, &mut look)?;
        // 睡著時程式的計時不走:睡過就看不出離綠的基準多久,這一趟咬到的都不算
        let slept = (now() - t0).saturating_sub(awake.elapsed().as_secs()) > 30;
        let text = &out[0].0;
        let _ = fs::File::open(d.join("run.out")).and_then(|f| f.sync_all());
        let mut ok = counted(text, &plan);
        if slept {
            ok.clear();
            self.say("這台中途睡著過,這一趟咬到的不算,會重跑");
        }
        let bad = not_bitten(&d);
        let pn = tail(&d);
        // 要人看的先記,再做跑後的檢查:中間斷電才不會不見
        let p: String = bad
            .iter()
            .map(|(k, w)| format!("{k}\trest\t{w}\t{pn}\n"))
            .collect();
        append(&self.p("parked.tsv"), &p)?;
        let rc = self.hook("after", &d)?;
        let line = format!(
            "咬到而且算數 {} | 沒咬到或紅在別處 {} | 其餘(基準紅、沒跑成、離基準太久、沒有列){}",
            ok.len(),
            bad.len(),
            ks.len() - ok.len() - bad.len().min(ks.len() - ok.len())
        );
        self.receipt(&d, "引擎不排的刀", &line, why.as_deref(), rc, t0)?;
        self.void_before(text, &plan, all)?;
        if rc == 0 {
            let v: String = ok.iter().map(|k| format!("{k}\trest\t\t{pn}\n")).collect();
            append(&self.p("valid.tsv"), &v)?;
            // 跑完的:沒結果的都記一次。因為環境停的:只記印過沒跑成的,下次排到後面,不會卡在同一處
            let said: BTreeSet<&str> = text
                .lines()
                .filter(|l| l.starts_with("NOT-RUN "))
                .filter_map(|l| l.split_whitespace().nth(1))
                .collect();
            // 咬到、只是離基準太久的:同一個指令這趟有新算數的,就是有在前進,不記次數
            let bit: BTreeSet<&str> = text
                .lines()
                .filter(|l| l.starts_with("BIT "))
                .filter_map(|l| l.split_whitespace().nth(1))
                .collect();
            let moved: BTreeSet<&Vec<String>> = ks
                .iter()
                .filter(|k| ok.contains(&k.0))
                .map(|k| &k.2.cmd)
                .collect();
            let t: String = ks
                .iter()
                .filter(|k| !ok.contains(&k.0) && !slept)
                .filter(|k| !(bit.contains(k.0.as_str()) && moved.contains(&k.2.cmd)))
                .filter(|k| why.is_none() || broken && said.contains(k.0.as_str()))
                .map(|k| format!("{}\t{pn}\n", k.0))
                .collect();
            append(&self.p("tries.tsv"), &t)?;
        } else {
            append(&self.p("not-counted.tsv"), &format!("{pn}\n"))?;
            why = Some(format!("{pn}:跑後的檢查沒過,這一趟不收"));
        }
        append(&d.join("closed"), &format!("{}\t引擎不排的\n", now() - t0))?;
        self.say(&format!("結束 {pn}:{line};{} 分", (now() - t0) / 60));
        if why.is_none() && slept {
            why = Some("這台中途睡著過:把會睡的原因關掉(螢幕蓋著、排程睡眠),再 go-on".into());
        }
        if why.is_none() && !bad.is_empty() {
            why = Some(format!("{pn} 有沒咬到或紅在別處的,看 parked.tsv"));
        }
        Ok(why)
    }

    /// 自己跑的刀檔:在另外抓的一份乾淨原始碼裡跑,跑完把那份刪掉。
    fn one_script(&self, own: &Own) -> R<Option<String>> {
        let (path, n) = (own.path, own.n);
        let d = self.dir("script")?;
        if let Some(w) = self.ready(&d)? {
            append(&d.join("closed"), "沒開跑\n")?;
            return Ok(Some(w));
        }
        let t0 = now();
        append(&d.join("path"), path)?; // 斷電後要知道是哪一支,所以落到磁碟才往下
        self.say(&format!("開始自己跑的刀檔 {path}:{n} 把"));
        let tree = d.join("tree");
        let git = |a: &[&str]| -> R<()> {
            let s = Command::new("git")
                .args(a)
                .status()
                .map_err(|e| format!("git 開不了:{e}"))?;
            s.success()
                .then_some(())
                .ok_or(format!("git {} 沒成", a.join(" ")))
        };
        let (t, r) = (
            tree.display().to_string(),
            self.j.repo.display().to_string(),
        );
        git(&["clone", "-q", "--shared", "--no-checkout", &r, &t])?;
        git(&["-C", &t, "checkout", "-q", "--detach", &self.j.commit])?;
        let tmp = tree.join("tmp-knives"); // 停的時候刀檔來不及清,跟著整個夾刪
        fs::create_dir(&tmp).map_err(|e| e.to_string())?;
        let (st, mut stop, pre) = self.in_tree(&d, own.pre, "pre.out")?;
        let green = st.success() && pre.lines().any(|l| l.contains(own.green));
        // 刀檔自己不重查綠的基準:整支要在綠了之後 10 分鐘內跑完;睡過就看不出多久
        let (t1, awake) = (now(), std::time::Instant::now());
        let (mut out, mut code, mut ran) = (String::new(), None, false);
        // 停在半路也一樣:印了字、沒有綠的那句,就當紅過(寧可多跑一次)
        if !green && (stop.is_none() || !pre.trim().is_empty()) {
            append(&self.p(RED), &format!("{path}\t{}\n", tail(&d)))?;
        }
        if green && stop.is_none() {
            let (st, s, o) = self.in_tree(&d, &["bash", path], "run.out")?;
            (code, ran, stop, out) = (st.code(), st.success(), s, o);
        }
        let took = (now() - t1).max(awake.elapsed().as_secs());
        let slept = (now() - t1).saturating_sub(awake.elapsed().as_secs()) > 30;
        let stale = slept || took as f64 > rules::FRESH;
        let bits = out.lines().filter(|l| l.contains(own.bit)).count();
        let miss = script_missed(path, &out);
        if miss {
            append(&self.p(MISSED), &format!("{path}\t{}\n", tail(&d)))?;
        }
        let good = green
            && ran
            && !miss
            && !stale
            && bits == n
            && out.lines().any(|l| l.trim() == own.last);
        crate::writable(&tree);
        fs::remove_dir_all(&tree).map_err(|e| format!("{}:{e}", tree.display()))?;
        let rc = self.hook("after", &d)?;
        let line = if green {
            format!("{path}:要 {n} 把,咬到 {bits},結束碼 {code:?}")
        } else {
            format!("{path}:沒改的時候就不是綠的(pre.out),刀沒跑")
        };
        self.receipt(&d, "自己跑的刀檔", &line, stop.as_deref(), rc, t0)?;
        if stop.is_none() && rc == 0 {
            append(
                &self.p("scripts.tsv"),
                &format!(
                    "{path}\t{}\t{}\n",
                    if good { "過" } else { "沒過" },
                    tail(&d)
                ),
            )?;
        }
        append(&d.join("closed"), "自己跑的刀檔\n")?;
        self.say(&format!("結束 {line}"));
        if rc != 0 {
            return Ok(Some(format!("{}:跑後的檢查沒過", tail(&d))));
        }
        if miss {
            return Ok(Some(format!(
                "{path} 有一把沒咬到,要人看 {};之後不會自己重跑",
                tail(&d)
            )));
        }
        if stop.is_none() && !green {
            return Ok(Some(format!(
                "{path} 沒改的時候就不是綠的,先看這台的環境 {}",
                tail(&d)
            )));
        }
        if stop.is_none() && stale {
            return Ok(Some(format!(
                "{path} 離綠的基準 {took} 秒,太久或中途睡著過,不算 {};看過原因再 again、go-on",
                tail(&d)
            )));
        }
        if stop.is_none() && !good {
            return Ok(Some(format!("{path} 不是全部咬到,看 {}", tail(&d))));
        }
        Ok(stop)
    }

    /// 在那份原始碼裡跑一個指令,印的字存檔。回(結束的樣子, 有人要求停, 印的字)。
    fn in_tree(
        &self,
        d: &Path,
        cmd: &[&str],
        log: &str,
    ) -> R<(std::process::ExitStatus, Option<String>, String)> {
        let (tree, f) = (d.join("tree"), d.join(log));
        let to = fs::File::create(&f).map_err(|e| e.to_string())?;
        let mut kid = crate::engine(&self.j, Path::new(cmd[0]))
            .args(&cmd[1..])
            .env("TMPDIR", tree.join("tmp-knives"))
            .current_dir(&tree)
            .stdin(Stdio::null())
            .stdout(to.try_clone().map_err(|e| e.to_string())?)
            .stderr(to)
            .spawn()
            .map_err(|e| format!("{} 開不了:{e}", cmd[0]))?;
        fs::write(d.join("pid"), format!("{}\t{}", kid.id(), cmd.join(" ")))
            .map_err(|e| e.to_string())?;
        let mut stop = None;
        let st = loop {
            if let Some(s) = kid.try_wait().map_err(|e| e.to_string())? {
                break s;
            }
            if stop.is_none() {
                stop = self.asked();
                if stop.is_some() {
                    crate::kill_tree(kid.id());
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        };
        let t = fs::read(&f).map_err(|e| e.to_string())?;
        let _ = fs::File::open(&f).and_then(|f| f.sync_all());
        Ok((st, stop, String::from_utf8_lossy(&t).into_owned()))
    }

    fn all_rest(&self, ks: &[One]) -> R<i32> {
        let _ = fs::remove_file(self.p("no-result.tsv")); // 上一輪的,跑完會重寫
        let own = own_rows(&read(&self.p("order.tsv"))?)?;
        // 監看程式被砍時,引擎或刀檔可能還活著、還在印:先停掉,印的字才不會再變
        for d in subs(&self.p("passes"))
            .iter()
            .filter(|d| !d.join("closed").exists())
        {
            crate::go::kill_left(d, &self.knife);
        }
        // 上次斷掉的:沒咬到的先記下來、停下來給人看,其他重跑
        let mut bad = false;
        for d in subs(&self.p("passes"))
            .iter()
            .filter(|d| tail(d).ends_with("-rest") && !d.join("closed").exists())
        {
            let p: String = not_bitten(d)
                .iter()
                .map(|(k, w)| format!("{k}\trest\t{w}\t{}\n", tail(d)))
                .collect();
            append(&self.p("parked.tsv"), &p)?;
            let plan = ks.iter().map(|k| (k.0.clone(), k.2.clone())).collect();
            let text = fs::read(d.join("run.out")).unwrap_or_default();
            self.void_before(&String::from_utf8_lossy(&text), &plan, ks)?;
            bad |= !p.is_empty();
        }
        for d in subs(&self.p("passes"))
            .iter()
            .filter(|d| d.join("path").exists() && !d.join("closed").exists())
        {
            let path = read(&d.join("path"))?;
            // 沒改的時候那一次,印了字卻沒有綠的那句:當作紅過(寧可多跑一次)
            let pre = fs::read(d.join("pre.out")).unwrap_or_default();
            let pre = String::from_utf8_lossy(&pre);
            let own = SCRIPTS.iter().find(|s| s.path == path.trim());
            if !pre.is_empty() && own.is_some_and(|s| !pre.lines().any(|l| l.contains(s.green))) {
                append(&self.p(RED), &format!("{}\t{}\n", path.trim(), tail(d)))?;
            }
            let text = fs::read(d.join("run.out")).unwrap_or_default();
            if script_missed(&path, &String::from_utf8_lossy(&text)) {
                append(&self.p(MISSED), &format!("{path}\t{}\n", tail(d)))?;
                bad = true;
            }
        }
        for d in subs(&self.p("passes")) {
            let t = d.join("tree");
            if t.is_dir() {
                crate::writable(&t);
                fs::remove_dir_all(&t).map_err(|e| format!("{}:{e}", t.display()))?;
            }
        }
        if let Some(w) = self.pick_up()? {
            return self.halt(&w);
        }
        if bad {
            return self
                .halt("上次斷掉的那一趟有沒咬到或紅在別處的,看 parked.tsv、scripts-miss.tsv");
        }
        if self.p("STOPPED").exists() {
            println!("這台停著:{}", read(&self.p("STOPPED"))?.trim());
            return Ok(3);
        }
        if let Some(w) = self.controls(false)? {
            return self.halt(&w);
        }
        loop {
            if let Some(w) = self.asked() {
                return self.halt(&w);
            }
            let (ok, mut parked) = (valid(&self.j.out)?, first(&self.p("parked.tsv"))?);
            parked.extend(seen_bad(&self.j.out).0);
            let mut tries: BTreeMap<String, usize> = BTreeMap::new();
            for r in table(&self.p("tries.tsv"))? {
                *tries.entry(r[0].clone()).or_default() += 1;
            }
            let left: Vec<_> = ks
                .iter()
                .filter(|k| !ok.contains(&k.0) && !parked.contains(&k.0))
                .collect();
            let n = |k: &str| tries.get(k).copied().unwrap_or(0);
            // 兩次都沒結果的先擱著,不一直重跑
            let left: Vec<_> = left.into_iter().filter(|k| n(&k.0) < TRIES).collect();
            let next = chunk(&left, &n);
            let why = if !next.is_empty() {
                self.one_rest(&next, ks)?
            } else if let Some(s) = scripts(&self.j.out)?
                .iter()
                .zip(&SCRIPTS)
                .find(|(x, _)| matches!(x.1, Script::NotYet | Script::Once))
            {
                self.one_script(s.1)?
            } else {
                break;
            };
            if let Some(w) = why {
                return self.halt(&w);
            }
        }
        let t = tally(&self.j.out, &ks.iter().map(|k| k.0.clone()).collect())?;
        let (miss, none) = (t.all - t.ok, t.none);
        fs::write(self.p("no-result.tsv"), none.join("\n") + "\n").map_err(|e| e.to_string())?;
        let bad = scripts(&self.j.out)?
            .iter()
            .filter(|x| x.1 != Script::Ok)
            .count();
        self.say(&format!(
            "引擎不排的跑完:{} 把,還不能算 {miss}(其中 {TRIES} 次都沒結果的 {},看 no-result.tsv);自己跑的刀檔 {} 支,沒過 {bad}",
            ks.len(),
            none.len(),
            if own { SCRIPTS.len() } else { 0 }
        ));
        Ok(i32::from(miss > 0 || bad > 0))
    }
}

/// 自己跑的刀檔,沒改的時候紅過的記在這裡:那以後要另外過兩次才算。`again` 不動它。
const RED: &str = "scripts-red.tsv";
/// 自己跑的刀檔,有一把沒咬到過的記在這裡。`again` 不動它。
const MISSED: &str = "scripts-miss.tsv";

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Script {
    Ok,
    Missed,
    Bad,
    /// 沒改的時候紅過,之後只過了一次
    Once,
    NotYet,
}
impl Script {
    pub fn word(self) -> &'static str {
        match self {
            Script::Ok => "過",
            Script::Missed => "有一把沒咬到過,要人看(後來重跑過了也不算)",
            Script::Bad => "沒過",
            Script::Once => "沒改的時候紅過,之後只過了一次,還要再過一次",
            Script::NotYet => "還沒跑完",
        }
    }
}

/// 每支自己跑的刀檔過了沒。
pub fn scripts(out: &Path) -> R<Vec<(&'static str, Script)>> {
    if !own_rows(&read(&out.join("order.tsv"))?)? {
        return Ok(Vec::new());
    }
    let t = table(&out.join("scripts.tsv"))?;
    let mut miss = first(&out.join(MISSED))?;
    miss.extend(seen_bad(out).1);
    let red = table(&out.join(RED))?;
    let of = |n: &str| {
        // 趟名前面是號碼,照先後
        let last = red
            .iter()
            .filter(|r| r[0] == n)
            .filter_map(|r| r.get(1))
            .max();
        let r: Vec<_> = t.iter().filter(|r| r[0] == n).collect();
        let good = |r: &&&Vec<String>| r.get(1).is_some_and(|x| x == "過");
        let since = r
            .iter()
            .filter(good)
            .filter(|r| last.is_none_or(|l| r.get(2).is_some_and(|p| p > l)))
            .count();
        if miss.contains(n) {
            Script::Missed
        } else if r.is_empty() {
            Script::NotYet
        } else if r.iter().filter(good).count() < r.len() {
            Script::Bad
        } else if since < 1 + usize::from(last.is_some()) {
            Script::Once
        } else {
            Script::Ok
        }
    };
    Ok(SCRIPTS.iter().map(|s| (s.path, of(s.path))).collect())
}

pub fn rest(a: &[String]) -> R<i32> {
    let o = opts(
        a,
        &[
            "--xtask",
            "--knife",
            "--repo",
            "--commit",
            "--host",
            "--ids",
            "--controls",
            "--out",
            "--hook",
            "--words",
        ],
    )?;
    let need = |k: &str| o.get(k).copied().ok_or(format!("少 {k}"));
    let out = abs(need("--out")?)?;
    fs::create_dir_all(&out).map_err(|e| format!("{}:{e}", out.display()))?;
    let j = Job {
        xtask: abs(need("--xtask")?)?,
        repo: abs(need("--repo")?)?,
        commit: need("--commit")?.to_owned(),
        host: need("--host")?.to_owned(),
        out: out.clone(),
        pages: false,
        stop: Some(out.join("stop")),
        quit_at_pause: true,
    };
    if j.commit.len() != 40 || !j.commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("--commit 要完整 40 碼".into());
    }
    let lock = fs::File::create(out.join("lock")).map_err(|e| e.to_string())?;
    if lock.try_lock().is_err() {
        return Err("這個夾已經有一個在跑".into());
    }
    let text = read(Path::new(need("--ids")?))?;
    let ids = mine(&text);
    own_rows(&text)?;
    let knife = abs(need("--knife")?)?;
    for (n, t) in [
        ("order.tsv", text),
        (
            "same.txt",
            format!("{}\n{}\n{}\nrest\n", j.commit, sha(&j.xtask)?, sha(&knife)?),
        ),
    ] {
        let p = out.join(n);
        if p.exists() {
            if read(&p)? != t {
                return Err(format!(
                    "{n} 和上次不一樣:提交、引擎、名單換了要用新的夾重來"
                ));
            }
        } else {
            fs::write(&p, t).map_err(|e| e.to_string())?;
        }
    }
    let got = crate::engine(&j, &j.xtask)
        .arg("knife-spec")
        .output()
        .map_err(|e| format!("引擎開不了:{e}"))?;
    if !got.status.success() {
        return Err(format!(
            "knife-spec 沒過:{}",
            String::from_utf8_lossy(&got.stderr)
        ));
    }
    let all = parse(&String::from_utf8(got.stdout).map_err(|_| "knife-spec 不是 UTF-8")?)?;
    let mut ks = pick(&all, &ids)?;
    let text = read(&out.join("order.tsv"))?;
    let short = short_name(&out);
    wrap(&mut ks, &text, &short)?;
    let _ = append(&out.join("scripts.tsv"), "");
    let g = Go {
        knife,
        controls: abs(need("--controls")?)?,
        hook: abs(need("--hook")?)?,
        j,
        order: Order::default(),
        lane: 1,
        f01: "這一輪不看這個".into(),
        plan: V::Null,
        words: crate::go::words(&o)?,
    };
    g.say(&format!("引擎不排的刀開始:{} 把", ks.len()));
    let r = g.all_rest(&ks);
    if text.contains("(短暫存夾)") && short_dir(&short).is_ok() {
        let _ = fs::remove_dir_all(&short); // 是自己的才刪;刪不掉就留著,下次開始會再用
    }
    drop(lock);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> BTreeMap<String, Knife> {
        let k = |c: &str| Knife {
            test: "t".into(),
            cmd: vec![c.into()],
        };
        [("a", k("x")), ("b", k("x")), ("c", k("y")), ("d", k("y"))]
            .into_iter()
            .map(|(n, k)| (n.to_owned(), k))
            .collect()
    }

    #[test]
    fn only_a_bite_near_its_own_green_baseline_counts() {
        let c = |t: &str| {
            counted(t, &plan())
                .into_iter()
                .collect::<Vec<_>>()
                .join(" ")
        };
        let b = |k: &str, s: &str| format!("BIT {k} secs={s} state=NEW failed=[\"t\"]\n");
        assert_eq!(c(&(b("a", "9.0") + &b("b", "9.0"))), "a b");
        // 同一指令加起來超過 10 分鐘的不算;換指令從頭加
        assert_eq!(
            c(&(b("a", "599.0") + &b("b", "9.0") + &b("c", "9.0"))),
            "a c"
        );
        // 不是 cargo 的測試不會列紅了哪些,照算;沿用的、印兩次的、沒有秒數的都不算
        assert_eq!(c("BIT a secs=1.0 state=NEW failed=[]\n"), "a");
        assert_eq!(c("BIT a secs=0.0 reused=1 failed=[\"t\"]\n"), "");
        assert_eq!(c(&(b("a", "1.0") + &b("a", "1.0"))), "");
        assert_eq!(c("BIT a state=NEW failed=[\"t\"]\n"), "");
        // 逾時以後引擎重查基準:重新算;沒跑成又沒寫秒數的不佔時間
        let late = "NOT-RUN a secs=900.0 UNDECIDED (Timeout)\n";
        assert_eq!(c(&(late.to_owned() + &b("b", "9.0"))), "b");
        let gone = "NOT-RUN a ANCHOR-MISSING (old occurs 0 times, must be 1)\n";
        assert_eq!(c(&(gone.to_owned() + &b("b", "9.0"))), "b");
        // 那個指令的基準紅過,全部不算
        let red = "NOT-RUN d reason=baseline(Red) rc=Some(1)\n";
        assert_eq!(c(&(b("a", "1.0") + &b("c", "1.0") + red)), "a");
        assert_eq!(
            c("SURVIVED a secs=1.0 failed=[]\nNOT-FALLEN b secs=1.0\n"),
            ""
        );
    }

    #[test]
    fn the_two_special_kinds_only_get_an_env_in_front() {
        let k = |id: &str| {
            let cmd = ["cargo", "test", id].map(str::to_owned).to_vec();
            (
                id.to_owned(),
                V::Null,
                Knife {
                    test: "t".into(),
                    cmd,
                },
            )
        };
        let mut ks = ["a", "b", "c", "d"].map(k).to_vec();
        let text = "a\taib-knife--spec(短暫存夾)\nb\taib-knife--spec\nc\taib-knife--spec(不共用編譯夾)\nd\taib-knife--spec(先拆黏字)\n";
        wrap(&mut ks, text, "/tmp/aib-x").unwrap();
        let mut got: Vec<_> = ks.iter().map(|k| k.2.cmd.join(" ")).collect();
        got.sort();
        assert_eq!(
            got,
            [
                "cargo test b",
                "cargo test d",
                "env -u CARGO_TARGET_DIR cargo test c",
                "env TMPDIR=/tmp/aib-x cargo test a",
            ]
        );
        assert!(
            ks.windows(2).all(|w| w[0].2.cmd <= w[1].2.cmd),
            "同指令要排在一起"
        );
        assert!(mine(text).len() == 4, "四類都算這支要跑的");
        assert!(wrap(&mut ks, "z\taib-knife--spec(短暫存夾)\n", "/tmp/aib-x").is_err());
        for w in ["(短暫存夾 )", "(先拆黏字)(短暫存夾)", "（短暫存夾）"] {
            let l = format!("a\taib-knife--spec{w}\n");
            assert!(wrap(&mut ks, &l, "/tmp/aib-x").is_err(), "{w}");
        }
        assert!(wrap(&mut ks, "z\taib-knife整份刀檔\nz\t人在場\n", "/tmp/aib-x").is_ok());
        let n = |p: &str| short_name(Path::new(p));
        assert!(
            n("/a/run").len() == 17 && n("/a/run") == n("/a/run") && n("/a/run") != n("/b/run")
        );
    }

    #[test]
    fn a_command_is_never_cut_in_two_and_the_least_tried_go_first() {
        let ks: Vec<(String, V, Knife)> = (0..90)
            .map(|i| {
                let k = Knife {
                    test: "t".into(),
                    cmd: vec![format!("c{:02}", i / 15)],
                };
                (format!("k{i:02}"), V::Null, k)
            })
            .collect();
        let left: Vec<_> = ks.iter().collect();
        let ids = |v: Vec<&(String, V, Knife)>| v.iter().map(|k| k.0.clone()).collect::<Vec<_>>();
        let a = ids(chunk(&left, &|_| 0));
        assert_eq!((a.len(), a[29].as_str()), (30, "k29"));
        // 有一把試過的,整個指令往後排,那一把排在同指令最後
        let b = ids(chunk(&left[..30], &|k| usize::from(k == "k03")));
        assert_eq!((b[0].as_str(), b[29].as_str()), ("k15", "k03"));
        // 一個指令比一趟還多,也要整個放進去
        let one: Vec<(String, V, Knife)> = ks
            .iter()
            .map(|k| (k.0.clone(), V::Null, ks[0].2.clone()))
            .collect();
        assert_eq!(chunk(&one.iter().collect::<Vec<_>>(), &|_| 0).len(), 90);
    }

    #[test]
    fn a_red_baseline_with_no_green_before_it_reaches_back() {
        let red = "NOT-RUN a reason=baseline(Red) rc=Some(1)\n";
        let r = |t: &str| red_first(t, &plan()).len();
        assert_eq!(r(red), 1);
        assert_eq!(r(&("BIT b secs=1.0 failed=[]\n".to_owned() + red)), 0);
        assert_eq!(r("NOT-RUN a secs=1.0 UNDECIDED (Timeout)\n"), 0);
    }

    #[test]
    fn a_self_run_script_that_missed_once_is_seen_even_half_way() {
        let e = "scripts/knives-errorcode.sh";
        let y = |t: &str| script_missed(e, t);
        assert!(y("KNIFE-BUILD 'o': MISSES rc=0 const_panics=[]\n"));
        assert!(y("KNIFE-BUILD 'o': MISSES rc=101 const_panics=['x']\n"));
        assert!(y("KNIFE t: MISSES rc=0 failed=[]\n"));
        assert!(y("KNIFE t: MISSES rc=101 failed=['other']\n"));
        assert!(!y("KNIFE t: MISSES rc=-9 failed=[]\n"));
        // 編不過:和引擎一樣要人看;E0 只有一行可以這樣
        assert!(y("KNIFE t: MISSES rc=101 failed=[]\n"));
        assert!(y("KNIFE-BUILD 'o': MISSES rc=101 const_panics=[]\n"));
        let two = "KNIFE-BUILD 'o': BITES rc=101 const_panics=['o']\n".repeat(2);
        let e0 = "KNIFE-BUILD 'o': MISSES rc=101 const_panics=[]\n";
        assert!(!y(&(two.clone() + e0)));
        assert!(y(&(two + e0 + "KNIFE t: MISSES rc=101 failed=[]\n")));
        assert!(y(
            "knives-errorcode: E0 negative arm wanted knife-build rc 1 (MISSES), got rc 0\n"
        ));
        let g = "scripts/release/mainline-green-knives.sh";
        assert!(!script_missed(
            g,
            "KNIFE a: BITES (c)\nKNIFE b: ANCHOR-MISSING\n"
        ));
        assert!(script_missed(
            g,
            "KNIFE a: BITES (c)\nKNIFE b: MISSES (c still holds)\n"
        ));
        assert!(script_missed(
            g,
            "KNIFE b: INVALID (the mutant breaks the green case)\n"
        ));
    }

    #[test]
    fn a_self_run_script_nobody_knows_is_an_error() {
        let l = |n: usize| "-\t刀檔自己跑\n".repeat(n) + "k1\taib-knife--spec\n";
        assert_eq!(own_rows(&l(27)), Ok(true));
        assert_eq!(own_rows(&l(0)), Ok(false));
        assert!(own_rows(&l(31)).is_err() && own_rows(&l(25)).is_err());
    }

    #[test]
    fn glued_words_are_split_and_a_spec_reads_back() {
        let w = |s: &str| s.split('|').map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(
            split_words(&w("cargo|--test a b|x")),
            w("cargo|--test|a|b|x")
        );
        let v = parse("{\"knives\":[{\"name\":\"k1\",\"file\":\"f\",\"old\":\"a\\n\\\"\\\\\",\"new\":\"b\",\"expect_fail\":\"t\",\"cmd\":[\"cargo\",\"--lib t\"]}]}").unwrap();
        let ks = pick(&v, &BTreeSet::from(["k1".to_owned()])).unwrap();
        let back = parse(&spec(&[&ks[0]])).unwrap();
        let V::Arr(a) = back.get("knives") else {
            panic!()
        };
        assert_eq!(a[0].get("old").str(), Some("a\n\"\\"));
        assert_eq!(a[0].get("cmd").strs(), w("cargo|--lib|t"));
        assert!(pick(&v, &BTreeSet::from(["k2".to_owned()])).is_err());
    }
}
