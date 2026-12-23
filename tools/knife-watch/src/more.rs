//! 大跑跑完以後還要補跑哪些,列成 `rest` 讀得懂的名單。只讀帳,不跑刀。
//!
//!   knife-watch more --order 大跑的單子.tsv --plan 全部的計畫.json --out 補跑.tsv 各台的run夾… 789把的run夾
//!
//! 兩種:(1) 還沒有結果的(放開過的批、停在半路的);
//! (2) 只咬到一次、而那個指令的基準曾經紅過的,再跑一次:那支測試可能會自己紅。
//! 頁面刀不能用 `rest` 跑,只數出來。要人看的(沒咬到、紅在別處、跑完一趟還是沒跑成)不列:那不是補跑。
use crate::cut::{page_batch, Order};
use crate::go::{first, subs, table, tail, valid};
use crate::json::{parse, V};
use crate::rules::{at_night, read_plan, said, Knife};
use crate::{read, R};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// 每把刀的指令,和基準曾經紅過的指令。
#[derive(Default)]
pub struct Reds {
    pub cmd: BTreeMap<String, Vec<String>>,
    /// 每把刀要紅的那支測試
    test: BTreeMap<String, String>,
    /// 咬到那次引擎印的測試全名(刀檔常只寫短名)
    full: BTreeMap<String, BTreeSet<String>>,
    pub red: BTreeSet<Vec<String>>,
    /// 在頁面批裡算數的
    pub paged: BTreeSet<String>,
    /// 旁邊沒有先試那 20 把的夾
    pub no_try: Vec<String>,
    /// 給了哪幾台的大跑
    pub lanes: BTreeSet<String>,
    /// 先試的時候沒咬到、紅在別處的
    pub parked: BTreeSet<String>,
    /// 對照刀印的和該有的不一樣的那幾趟
    pub odd: Vec<String>,
    /// 給了的 rest 夾各跑哪張名單
    lists: BTreeSet<String>,
    /// 提交前 8 碼
    commit: String,
    /// 印過基準紅、卻不知道是哪個指令的
    pub lost: BTreeSet<String>,
}
impl Reds {
    pub fn new(plan: Option<&BTreeMap<String, Knife>>) -> Self {
        let mut s = Reds::default();
        for (k, v) in plan.into_iter().flatten() {
            s.cmd.insert(k.clone(), v.cmd.clone());
            s.test.insert(k.clone(), v.test.clone());
        }
        s
    }
    /// 讀一個 run 夾。大跑先試的 20 把在旁邊的 try 夾(重試過的叫 try.日期),紅過也算;找不到就記下來。
    pub fn read(&mut self, d: &Path) -> R<()> {
        let page = |b: &str| page_batch(b) || b.starts_with("LATE-P");
        self.paged.extend(
            table(&d.join("valid.tsv"))?
                .into_iter()
                .filter(|r| r.get(1).is_some_and(|b| page(b)))
                .filter_map(|r| r.into_iter().next()),
        );
        self.passes(d)?;
        let same = read(&d.join("same.txt"))?;
        self.commit = same.chars().take(8).collect();
        if is_rest(d)? {
            self.lists.insert(read(&d.join("order.tsv"))?);
        } else {
            if is_try(d)? && d.join("../run/same.txt").exists() {
                return Err(format!("{} 旁邊有 run:要給 run,不是 try", d.display()));
            }
            self.lanes.insert(lane(d)?);
            let near = std::path::absolute(d).map_err(|e| e.to_string())?;
            let tries: Vec<_> = near
                .parent()
                .map(subs)
                .unwrap_or_default()
                .into_iter()
                .filter(|t| tail(t).starts_with("try") && !subs(&t.join("passes")).is_empty())
                .collect();
            if tries.is_empty() {
                self.no_try.push(d.display().to_string());
            }
            for t in tries {
                self.passes(&t)?;
                self.parked.extend(first(&t.join("parked.tsv"))?);
            }
        }
        Ok(())
    }
    fn passes(&mut self, d: &Path) -> R<()> {
        for p in subs(&d.join("passes")) {
            // 對照和先試的,編號不在計畫裡,照趟名認指令
            let name = tail(&p);
            let own: Vec<Vec<String>> = if name.contains("control-bites") {
                vec![after(BITES)]
            } else if name.contains("control-compile") {
                vec![after(COMPILE)]
            } else if name.contains("control") || name.contains("probe") {
                vec![vec!["page".to_owned()], after(PAGE)]
            } else {
                Vec::new()
            };
            // rest 的趟自己帶著刀的內容
            if let Ok(t) = read(&p.join("spec.json")) {
                if let V::Arr(ks) = parse(&t)?.get("knives") {
                    for k in ks {
                        if let Some(n) = k.get("name").str() {
                            self.cmd
                                .insert(n.to_owned(), crate::rest::plain(k.get("cmd").strs()));
                            let t = k.get("expect_fail").str().unwrap_or("");
                            self.test.insert(n.to_owned(), t.to_owned());
                        }
                    }
                }
            }
            // 先試的一趟會同時跑幾個檔(run.out、run-2.out…):印的字全部都看
            let mut out = Vec::new();
            for d in std::iter::once(p.clone()).chain(subs(&p)) {
                for e in fs::read_dir(&d).map_err(|e| format!("{}:{e}", d.display()))? {
                    let f = e.map_err(|e| e.to_string())?.path();
                    if f.is_file() && f.extension().is_some_and(|x| x == "out") {
                        out.push(f);
                    }
                }
            }
            for f in &out {
                let t = fs::read(f).map_err(|e| format!("{}:{e}", f.display()))?;
                let t = String::from_utf8_lossy(&t);
                for (st, k, names) in said(&t) {
                    let last = |x: &str| x.rsplit("::").next().unwrap_or("").to_owned();
                    let want = self.test.get(&k).map(|t| last(t));
                    let mine = names.into_iter().filter(|n| Some(last(n)) == want);
                    if st == "BIT" {
                        self.full.entry(k).or_default().extend(mine);
                    }
                }
                for l in t.lines() {
                    // 對照印的不對,要人看;頁面的該沒事卻紅了,就是那支測試自己會紅
                    let st = l.split_whitespace().next().unwrap_or("");
                    if name.contains("control-bites") && ["SURVIVED", "NOT-FALLEN"].contains(&st)
                        || name.contains("control-compile") && ["BIT", "NOT-FALLEN"].contains(&st)
                    {
                        self.odd.push(format!("{} {l}", p.display()));
                    } else if !own.is_empty()
                        && !name.contains("control-bites")
                        && !name.contains("control-compile")
                        && ["BIT", "NOT-FALLEN"].contains(&st)
                    {
                        self.red.extend(own.iter().cloned());
                    }
                    let mut w = l.split_whitespace();
                    if let (Some("NOT-RUN"), Some(k), true) =
                        (w.next(), w.next(), l.contains("reason=baseline"))
                    {
                        if !own.is_empty() {
                            self.red.extend(own.iter().cloned());
                        } else if let Some(c) = self.cmd.get(k) {
                            self.red.insert(c.clone());
                        } else {
                            self.lost.insert(k.to_owned());
                        }
                    }
                }
            }
        }
        Ok(())
    }
    /// 這個夾算數的。先試的夾只看壞消息;大跑的再用時鐘算一次離綠的基準多久。
    pub fn counted(&self, d: &Path) -> R<BTreeSet<String>> {
        if is_try(d)? {
            return Ok(BTreeSet::new());
        }
        let mut ok = valid(d)?;
        if is_rest(d)? {
            return Ok(ok); // rest 跑的時候自己就看了
        }
        let mut by: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        for r in table(&d.join("valid.tsv"))? {
            if let [k, b, _, p] = &r[..] {
                if ok.contains(k) {
                    by.entry((p.clone(), b.clone()))
                        .or_default()
                        .push(k.clone());
                }
            }
        }
        let mut n = 0;
        for ((p, b), ks) in by {
            let s = d.join("passes").join(p).join(b);
            let began = read(&s.join("ledger.jsonl.meta.json"))
                .ok()
                .and_then(|t| parse(&t).ok()?.get("started").num());
            let old = crate::rules::slept(&crate::ledger(&s)?, &self.cmd, began);
            for k in ks.iter().filter(|k| old.contains(*k)) {
                n += usize::from(ok.remove(k));
            }
        }
        if n > 0 {
            println!(
                "{} 有 {n} 把不算、要補跑:中途睡著過,或引擎停在半路,看不出離綠的基準多久",
                d.display()
            );
        }
        Ok(ok)
    }
    /// 列過的補跑名單(第一行是自己的名字,所以兩張不會一樣),每一張都要有跑它的那個夾:那裡面可能有沒咬到的。
    pub fn forgot(&self, lists: &Path) -> R<Vec<String>> {
        let mut out = Vec::new();
        for e in fs::read_dir(lists).map_err(|e| format!("{}:{e}", lists.display()))? {
            let f = e.map_err(|e| e.to_string())?.path();
            let n = tail(&f);
            if n.starts_with(&format!("more-{}-", self.commit))
                && n.ends_with(".tsv")
                && !self.lists.contains(&read(&f)?)
            {
                out.push(format!("沒有給跑補跑名單 {n} 的夾"));
            }
        }
        out.sort();
        Ok(out)
    }
    /// 三台大跑都要給;真的從頭沒用過的那台要明講。
    pub fn away(&self, unused: &str) -> Vec<String> {
        if self.lanes.is_empty() {
            return Vec::new(); // 只對 789 把
        }
        ["1", "2", "3"]
            .iter()
            .filter(|n| !self.lanes.contains(**n) && !unused.split(',').any(|u| u == **n))
            .map(|n| {
                format!("沒有給第 {n} 台的夾。試過就不用的也要給(給它的 try);從頭沒開過的寫 --unused {n}")
            })
            .collect()
    }
    /// 這把的指令紅過、又不是在頁面批裡算數的:要在另一個夾再咬到一次。
    /// 頁面批前後各有一次基準,忙時也會自己紅,那種不另外補。
    pub fn once_red(&self, k: &str) -> bool {
        self.was_red(k) && !self.paged.contains(k)
    }
    pub fn page_red(&self, k: &str) -> bool {
        self.was_red(k) && self.paged.contains(k)
    }
    /// 頁面批的 node 和 cargo 的 page_static 是同一支測試:一個紅過,兩個都算。
    fn was_red(&self, k: &str) -> bool {
        let page = [vec!["page".to_owned()], after(PAGE)];
        let test = self.test.get(k).map_or("", String::as_str);
        let full = self.full.get(k);
        self.cmd.get(k).is_some_and(|c| {
            self.red.iter().any(|r| ran(r, c, test, full))
                || page.contains(c) && page.iter().any(|p| self.red.contains(p))
        })
    }
}

/// `cargo test` 的指令:套件、哪個執行檔(沒寫就是全部)、測試名要含什麼字(沒寫就是全部)。
fn target(c: &[String]) -> Option<(&str, Option<String>, &str)> {
    let mut w = c.iter().map(String::as_str);
    if (w.next()?, w.next()?) != ("cargo", "test") {
        return None;
    }
    let (mut p, mut exe, mut name) = ("", None, "");
    while let Some(x) = w.next() {
        match x {
            "-p" => p = w.next()?,
            "--lib" => exe = Some("lib".to_owned()),
            "--test" | "--bin" => exe = Some(format!("{x}={}", w.next()?)),
            _ if x.starts_with("--test=") || x.starts_with("--bin=") => exe = Some(x.to_owned()),
            _ if x.starts_with('-') => {}
            _ => name = x,
        }
    }
    Some((p, exe, name))
}
/// 紅過的指令 `red` 有沒有跑到這把刀的測試。同一支測試有短名、全名、整個模組幾種寫法。
/// 引擎印過全名(咬到的都有)就照 cargo 的規矩對:名字裡有那幾個字。沒印過的,當作有。
fn ran(red: &[String], cmd: &[String], test: &str, full: Option<&BTreeSet<String>>) -> bool {
    if red == cmd {
        return true;
    }
    let (Some((p, e, n)), Some((q, f, _))) = (target(red), target(cmd)) else {
        return false;
    };
    // 同一套件的兩個 --bin 會編進同一個檔(例 aib-cloud-host 的 gate.rs):照名字對
    let bin = |x: &Option<String>| x.as_ref().is_some_and(|x| x.starts_with("--bin"));
    if p != q || !(e.is_none() || f.is_none() || e == f || bin(&e) && bin(&f)) {
        return false;
    }
    if let Some(x) = full.filter(|x| !x.is_empty()) {
        return x.iter().any(|x| x.contains(n));
    }
    // 只有兩個都寫全名、名字又不同,才確定不是
    let last = n.rsplit("::").next().unwrap_or("");
    !n.contains("::") || test.is_empty() || test.contains(last)
}

fn is_rest(d: &Path) -> R<bool> {
    Ok(read(&d.join("same.txt"))?.lines().nth(3) == Some("rest"))
}
/// 第幾台。看收據的代號 Mac-N:先試的時候 same.txt 一律寫 1。
fn lane(d: &Path) -> R<String> {
    subs(&d.join("passes"))
        .iter()
        .filter_map(|p| read(&p.join("receipt.txt")).ok())
        .find_map(|t| {
            let n = t.split_once("代號 Mac-")?.1.split_whitespace().next()?;
            Some(n.to_owned())
        })
        .ok_or(format!("{} 的收據看不出是第幾台", d.display()))
}
/// 先試 20 把的夾(try、try.日期)。
pub fn is_try(d: &Path) -> R<bool> {
    let d = std::path::absolute(d).map_err(|e| e.to_string())?;
    Ok(tail(&d).starts_with("try"))
}

const BITES: &str = include_str!("../../../lists/after-swap/controls/bites.sh");
const COMPILE: &str = include_str!("../../../lists/after-swap/controls/compile.sh");
const PAGE: &str = include_str!("../../../lists/after-swap/controls/page.sh");
/// 刀檔裡 ` -- ` 後面的指令。
fn after(sh: &str) -> Vec<String> {
    sh.lines()
        .find_map(|l| l.split_once(" -- "))
        .map(|x| x.1.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// 同一次跑給兩次(同一個夾,或同一台打包兩次),會被當成兩個夾各咬到一次:認出來就不收。
#[derive(Default)]
pub struct Runs(BTreeSet<String>);
impl Runs {
    pub fn add(&mut self, d: &Path) -> R<()> {
        let head = read(&d.join("progress.txt"))?;
        let head = head.lines().next().unwrap_or("");
        let one = subs(&d.join("passes"));
        let one = one.first().map_or(String::new(), |p| {
            read(&p.join("receipt.txt")).unwrap_or_default()
        });
        if !self.0.insert(format!("{head}\n{one}")) {
            return Err(format!("{} 和前面給過的是同一次跑", d.display()));
        }
        Ok(())
    }
}

pub fn more(a: &[String]) -> R<i32> {
    let mut o: BTreeMap<&str, &str> = BTreeMap::new();
    let (mut dirs, mut i) = (Vec::new(), 0);
    while i < a.len() {
        if ["--order", "--plan", "--out", "--unused"].contains(&a[i].as_str()) {
            o.insert(&a[i], a.get(i + 1).ok_or(format!("{} 後面少東西", a[i]))?);
            i += 1;
        } else {
            dirs.push(Path::new(&a[i]));
        }
        i += 1;
    }
    let need = |k: &str| o.get(k).map(Path::new).ok_or(format!("少 {k}"));
    if dirs.is_empty() {
        return Err("少各台的 run 夾".into());
    }
    let order = Order::read(&read(need("--order")?)?)?;
    let plan = read_plan(&read(need("--plan")?)?)?;
    let mut ok: BTreeMap<String, usize> = BTreeMap::new();
    let (mut parked, mut also) = (BTreeSet::new(), BTreeMap::new());
    if let Some(k) = order
        .batches
        .iter()
        .flat_map(|b| &b.1)
        .find(|k| !plan.contains_key(*k))
    {
        return Err(format!("計畫裡沒有 {k}:計畫和單子不是同一個提交的"));
    }
    let (mut red, mut runs) = (Reds::new(Some(&plan)), Runs::default());
    for d in &dirs {
        if !d.join("same.txt").exists() {
            return Err(format!("{} 不是大跑的 run 夾", d.display()));
        }
        runs.add(d)?;
        for k in red.counted(d)? {
            *ok.entry(k).or_default() += 1;
        }
        parked.extend(first(&d.join("parked.tsv"))?);
        parked.extend(crate::rest::seen_bad(d).0);
        if read(&d.join("same.txt"))?.lines().nth(3) == Some("rest") {
            keep_kinds(&mut also, crate::rest::kinds(&read(&d.join("order.tsv"))?))?;
        }
        red.read(d)?;
    }
    if !red.lost.is_empty() {
        return Err(format!(
            "這幾把印過基準紅,計畫裡卻沒有:{}",
            red.lost.into_iter().collect::<Vec<_>>().join(" ")
        ));
    }
    if let Some(d) = red.no_try.first() {
        return Err(format!(
            "{d} 旁邊沒有先試 20 把的 try 夾:那時的基準紅過看不到。pack 的檔要整包解開,給裡面的 run"
        ));
    }
    if let Some(w) = red.away(o.get("--unused").unwrap_or(&"")).first() {
        return Err(w.clone());
    }
    let out = need("--out")?;
    let at = std::path::absolute(out).map_err(|e| e.to_string())?;
    if let Some(w) = red.forgot(at.parent().unwrap_or(Path::new(".")))?.first() {
        return Err(format!("{w};沒有要跑的名單先移走"));
    }
    parked.extend(std::mem::take(&mut red.parked));
    for w in &red.odd {
        println!("要人看,對照刀印的不對過:{w}");
    }
    if also.is_empty() {
        println!("注意:沒有給 789 把那支的夾,它那邊的基準紅過沒有看");
    }
    let (t, n, left) = pick(&order, &also, &ok, &parked, &red);
    if out.exists() {
        return Err(format!("{} 已經有,不蓋", out.display()));
    }
    // 兩次列出一樣的刀也要是兩張不同的名單,少給一個夾才看得出來
    let t = if t.is_empty() {
        t
    } else {
        format!("# {}\n{t}", tail(out))
    };
    fs::write(out, &t).map_err(|e| format!("{}:{e}", out.display()))?;
    println!(
        "要補跑 {} 把:還沒有結果 {},基準紅過要再跑一次 {}\n頁面刀不在裡面:還沒有結果 {},基準紅過 {}\n要人看、不在裡面的 {}",
        n[0] + n[1],
        n[0],
        n[1],
        n[2],
        n[3],
        parked.len()
    );
    for k in &left {
        println!("rest 跑不了、要人排的\t{k}");
    }
    for c in &red.red {
        println!("基準紅過\t{}", c.join(" "));
    }
    Ok(0)
}

/// 同一把在兩個夾都有,不管夾的順序:要改環境的那兩類最先,再來是別的有括號的,最後才是平常的。
/// 兩個都要改環境又不一樣,不能猜。
fn keep_kinds(also: &mut BTreeMap<String, String>, new: BTreeMap<String, String>) -> R<()> {
    let rank = |w: &str| match crate::rest::how(w) {
        Some(h) if crate::rest::ENV.contains(&h) => 2,
        Some(_) => 1,
        None => 0,
    };
    for (k, w) in new {
        match also.get(&k) {
            Some(old) if rank(old) == 2 && rank(&w) == 2 && *old != w => {
                return Err(format!("{k} 在兩個夾的跑法不一樣:{old}、{w}"));
            }
            Some(old) if rank(old) > rank(&w) => {}
            _ => {
                also.insert(k, w);
            }
        }
    }
    Ok(())
}

/// `also`:引擎不排的那支(和之前的補跑)名單上的,和它的類別;類別照抄,要特別跑的補跑時才會照樣特別跑。
fn pick(
    order: &Order,
    also: &BTreeMap<String, String>,
    ok: &BTreeMap<String, usize>,
    parked: &BTreeSet<String>,
    red: &Reds,
) -> (String, [usize; 4], Vec<String>) {
    let (mut t, mut n, mut left) = (String::new(), [0; 4], Vec::new());
    let mut seen = BTreeSet::new();
    let big = order
        .batches
        .iter()
        .flat_map(|(b, ks)| ks.iter().map(move |k| (page_batch(b), k)));
    for (page, k) in big.chain(also.keys().map(|k| (false, k))) {
        if parked.contains(k) || !seen.insert(k) {
            continue;
        }
        let night = red.cmd.get(k).is_some_and(|c| at_night(c));
        let i = match ok.get(k) {
            None => 0,
            Some(1) if red.once_red(k) || red.page_red(k) => 1,
            Some(_) => continue,
        };
        if page || night {
            n[i + 2] += 1;
            if !page {
                left.push(k.clone()); // 頁面那支測試檔的,卻不在頁面批:少數幾把,逐把說
            }
        } else {
            n[i] += 1;
            let how = also.get(k).map_or("aib-knife--spec", String::as_str);
            t += &format!("{k}\t{how}\n");
        }
    }
    (t, n, left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_controls_commands_are_read_from_their_own_files() {
        for t in [BITES, COMPILE, PAGE] {
            let c = after(t);
            assert!(c.len() > 5 && c[..2] == ["cargo", "test"], "{c:?}");
            assert!(c.iter().all(|w| !w.contains(['\'', '"', '$'])), "{c:?}");
        }
    }

    #[test]
    fn a_knife_that_runs_in_a_special_way_keeps_it_whatever_the_folder_order() {
        let one = |w: &str| BTreeMap::from([("k".to_owned(), w.to_owned())]);
        let (plain, special) = ("aib-knife--spec", "aib-knife--spec(短暫存夾)");
        let glue = "aib-knife--spec(先拆黏字)";
        for (a, b, want) in [
            (plain, special, special),
            (special, plain, special),
            (glue, special, special),
            (special, glue, special),
            (plain, glue, glue),
            (glue, plain, glue),
            (special, special, special),
            (plain, plain, plain),
        ] {
            let mut also = one(a);
            keep_kinds(&mut also, one(b)).unwrap();
            assert_eq!(also, one(want), "{a} then {b}");
        }
        let other = one("aib-knife--spec(不共用編譯夾)");
        assert!(keep_kinds(&mut one(special), other).is_err());
    }

    #[test]
    fn a_red_baseline_is_known_with_and_without_the_special_environment() {
        let c = |s: &str| {
            let w = s.split(' ').map(str::to_owned).collect();
            crate::rest::plain(w)
        };
        let t = "cargo test -p aibd --lib foo";
        let all = [
            t.to_owned(),
            format!("env TMPDIR=/tmp/aib-aaaaaaaa {t}"),
            format!("env TMPDIR=/tmp/aib-bbbbbbbb {t}"),
            format!("env -u CARGO_TARGET_DIR {t}"),
        ];
        for a in &all {
            for b in &all {
                let mut red = Reds {
                    red: BTreeSet::from([c(a)]),
                    ..Reds::default()
                };
                red.cmd.insert("k".into(), c(b));
                assert!(red.once_red("k"), "{a} | {b}");
            }
        }
    }

    #[test]
    fn the_page_test_is_one_test_under_two_names() {
        let mut red = Reds::default();
        red.cmd.insert("k1".into(), vec!["page".into()]);
        red.cmd.insert("k2".into(), after(PAGE));
        red.cmd.insert("k3".into(), after(BITES));
        for c in [vec!["page".to_owned()], after(PAGE)] {
            red.red = BTreeSet::from([c]);
            assert!(red.once_red("k1") && red.once_red("k2") && !red.once_red("k3"));
        }
    }

    #[test]
    fn one_test_has_a_short_name_a_full_name_and_a_module() {
        let c = |s: &str| -> Vec<String> { s.split(' ').map(str::to_owned).collect() };
        let lib = |s: &str| c(&format!("cargo test -p a --locked --lib {s}"));
        let full = BTreeSet::from(["m::tests::sub::x".to_owned()]);
        let all = [
            "m::tests::sub::x",
            "x",
            "m::",
            "m::tests::",
            "m::tests::sub::",
            "sub",
            "tests",
        ];
        for red in all {
            for cmd in all {
                // 印過全名的,和還沒印過的
                assert!(ran(&lib(red), &lib(cmd), "x", Some(&full)), "{red} {cmd}");
                assert!(ran(&lib(red), &lib(cmd), "x", None), "{red} {cmd}");
            }
        }
        for red in ["cargo test -p a --locked", "cargo test --locked -p a m::"] {
            assert!(ran(&c(red), &lib("x"), "x", Some(&full)), "{red}");
        }
        let full = |red: &[String]| ran(red, &lib("x"), "x", Some(&full));
        for red in ["y", "m::tests::y", "n::", "m::tests::sub::xy"] {
            assert!(!full(&lib(red)), "{red}");
        }
        for red in ["-p b --locked --lib x", "-p a --locked --test t x"] {
            assert!(!full(&c(&format!("cargo test {red}"))), "{red}");
        }
        assert!(!full(&c("page")));
        let two = |b: &str| c(&format!("cargo test -p a --locked --bin {b} g::x"));
        assert!(ran(&two("a"), &two("b"), "x", None));
        // 沒印過全名:不確定就當作有
        let none = |red: &str| ran(&lib(red), &lib("x"), "x", None);
        assert!(none("n::") && none("y") && !none("m::tests::y"));
    }

    #[test]
    fn what_is_run_again_is_the_unfinished_and_the_single_bites_of_a_once_red_test() {
        let k = |c: &str| Knife {
            test: "t".into(),
            cmd: vec![c.into()],
        };
        let plan = [
            ("a", "x"),
            ("b", "x"),
            ("c", "y"),
            ("d", "z"),
            ("e", "x"),
            ("p", "page"),
            ("r", "x"),
            ("s", "page"),
        ]
        .into_iter()
        .map(|(n, c)| (n.to_owned(), k(c)))
        .collect();
        let set = |s: &str| -> BTreeSet<String> { s.split(' ').map(str::to_owned).collect() };
        let o = Order::read("F-01\ta\nF-01\tb\nG-01\tc\nG-01\td\nG-01\te\nP-001\tp\nG-02\ts\n")
            .unwrap();
        let mut red = Reds::new(Some(&plan));
        red.red.insert(vec!["x".into()]);
        red.red.insert(vec!["page".into()]);
        let ok = [("a", 1), ("c", 1), ("e", 2), ("r", 1), ("s", 1)]
            .into_iter()
            .map(|(k, n)| (k.to_owned(), n))
            .collect();
        // a、r 只咬到一次而且紅過;b 要人看;c 沒紅過;d 還沒有;e 已經咬到兩次;p 頁面還沒有;s 不在頁面批卻是頁面測試,紅過
        let short = "aib-knife--spec(短暫存夾)";
        let also = BTreeMap::from([("r".to_owned(), short.to_owned())]);
        let r = pick(&o, &also, &ok, &set("b"), &red);
        let l = |k: &str| format!("{k}\taib-knife--spec\n");
        assert_eq!(r.0, l("a") + &l("d") + &format!("r\t{short}\n"));
        assert_eq!((r.1, r.2), ([1, 2, 1, 1], vec!["s".to_owned()]));
    }
}
