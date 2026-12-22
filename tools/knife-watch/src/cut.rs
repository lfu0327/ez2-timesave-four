//! 單子怎麼來。公開倉只放「第幾批、哪些編號」,刀的內容由引擎在那個提交上排出來。
//!
//!   knife-watch cut --plan 全部的計畫.json --old 舊單子.tsv --other 不走引擎的編號.txt --out 新單子.tsv
//!
//! 換了提交:還在的刀留在原來的批,沒了的拿掉,新的排進 N(要編譯的)和 PN(頁面)。
//! 單子一行一把:批、編號;批的先後就是跑的先後。分給三台是 `lanes` 算的,不用存。
use crate::json::{parse, V};
use crate::rules::{is_page, read_plan, Knife};
use crate::{read, R};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// 一把幾秒(GitHub 上 Linux 的平均),只用來排批和分台。
const PAGE_S: f64 = 5.3;
const KNIFE_S: f64 = 22.9;
/// 每批重新編一次。
const COLD_S: f64 = 600.0;
/// 同一條指令在一批裡最多幾秒,一把當 25 秒:連跑才不會超過 10 分鐘。
const SAME_S: f64 = 480.0;
const NEW_BATCH_S: f64 = 3.0 * 3600.0;
pub const PAGE_BATCH: usize = 50;

fn quote(s: &str) -> String {
    let mut o = String::from("$'");
    for c in s.chars() {
        match c {
            '\\' => o += "\\\\",
            '\'' => o += "\\'",
            '\n' => o += "\\n",
            '\t' => o += "\\t",
            '\r' => o += "\\r",
            c => o.push(c),
        }
    }
    o + "'"
}
fn word(s: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"_:./-".contains(&b);
    if !s.is_empty() && s.bytes().all(plain) {
        s.to_owned()
    } else {
        quote(s)
    }
}

/// 把計畫裡的幾把寫成引擎讀得懂的刀檔。
pub fn render(plan: &V, ids: &[String]) -> R<String> {
    let mut out = String::new();
    // 引擎讀不了單獨一個 } 的字,包成函式
    let mut odd: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in ids {
        let k = plan.get("knives").get(id);
        let f = |n: &str| k.get(n).str().ok_or(format!("{id} 少 {n}"));
        let four = [f("file")?, f("old")?, f("new")?, f("expect_fail")?].map(quote);
        let cmd: Vec<String> = k.get("cmd").strs().iter().map(|w| word(w)).collect();
        if cmd.is_empty() {
            return Err(format!("{id} 沒有指令"));
        }
        let cmd = cmd.join(" ");
        if f("old")? == "}" || f("new")? == "}" {
            odd.entry(cmd).or_default().push(four.join(" "));
        } else {
            let [a, b, c, e] = &four;
            out += &format!("python3 -I scripts/knife.py {a} {b} {c} --expect-fail {e} -- {cmd}\n");
        }
    }
    for (n, (cmd, ks)) in odd.iter().enumerate() {
        out += &format!("kz{n}() {{ python3 -I scripts/knife.py \"$1\" \"$2\" \"$3\" --expect-fail \"$4\" -- {cmd}; }}\n");
        for k in ks {
            out += &format!("kz{n} {k}\n");
        }
    }
    Ok(out)
}

/// 批的先後照檔裡的先後。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Order {
    pub batches: Vec<(String, Vec<String>)>,
}

impl Order {
    pub fn read(text: &str) -> R<Self> {
        let mut o = Order::default();
        let mut seen = BTreeSet::new();
        for (n, l) in text.lines().enumerate() {
            let (b, k) = l
                .split_once('\t')
                .ok_or(format!("單子第 {} 行看不懂", n + 1))?;
            if !seen.insert(k.to_owned()) {
                return Err(format!("單子裡 {k} 有兩次"));
            }
            if o.batches.last().is_none_or(|x| x.0 != b) {
                if o.batches.iter().any(|x| x.0 == b) {
                    return Err(format!("批 {b} 被拆成兩段"));
                }
                o.batches.push((b.into(), Vec::new()));
            }
            if let Some(x) = o.batches.last_mut() {
                x.1.push(k.into());
            }
        }
        if o.batches.is_empty() {
            return Err("單子是空的".into());
        }
        Ok(o)
    }
    pub fn text(&self) -> String {
        self.batches
            .iter()
            .flat_map(|(b, ks)| ks.iter().map(move |k| format!("{b}\t{k}\n")))
            .collect()
    }
    pub fn count(&self) -> usize {
        self.batches.iter().map(|(_, k)| k.len()).sum()
    }
}

pub fn page_batch(b: &str) -> bool {
    b.starts_with('P')
}

/// 一批大約幾秒。頁面三批同時,所以除以 3。
pub fn secs(b: &str, n: usize) -> f64 {
    if page_batch(b) {
        (n as f64 * PAGE_S + 25.0) / 3.0
    } else {
        n as f64 * KNIFE_S + COLD_S
    }
}

/// 分給三台:F-01 只在第一台;頁面全在同一台,才好三批同時;其他誰最早空誰拿。
/// 回:每一台照先後的批名。
pub fn lanes(o: &Order) -> [Vec<String>; 3] {
    let mut out: [Vec<String>; 3] = Default::default();
    let mut busy = [0.0f64; 3];
    let mut page_lane = None;
    for (b, ks) in &o.batches {
        let s = secs(b, ks.len());
        let i = if b.starts_with("F-") {
            0
        } else if page_batch(b) {
            *page_lane.get_or_insert_with(|| if busy[1] < busy[2] { 1 } else { 2 })
        } else {
            (0..3)
                .min_by(|a, b| busy[*a].total_cmp(&busy[*b]))
                .unwrap_or(0)
        };
        if b.starts_with("F-") {
            busy = [s; 3]; // 另外兩台等它看完才開
        } else {
            busy[i] += s;
        }
        out[i].push(b.clone());
    }
    out
}

fn base(id: &str) -> &str {
    id.split('-').next().unwrap_or(id)
}

/// 照舊單子重排。回(新單子, 說明)。
pub fn redo(
    plan: &BTreeMap<String, Knife>,
    files: &BTreeMap<String, String>,
    old: &Order,
    other: &BTreeSet<String>,
) -> R<(Order, String)> {
    let mut left: BTreeSet<&String> = plan.keys().filter(|k| !other.contains(*k)).collect();
    let mut o = Order::default();
    let (mut gone, mut home) = (Vec::new(), BTreeMap::new());
    for (b, ks) in &old.batches {
        let mut keep = Vec::new();
        for k in ks {
            if left.remove(k) {
                home.insert(base(k).to_owned(), b.clone());
                keep.push(k.clone());
            } else {
                gone.push(k.clone());
            }
        }
        if !keep.is_empty() {
            o.batches.push((b.clone(), keep));
        }
    }
    let new: Vec<String> = left.into_iter().cloned().collect();
    // 字一樣的刀叫 kX、kX-2,一定要同一批,不然引擎會改名
    let mut fam: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for k in &new {
        match home.get(base(k)) {
            Some(b) => {
                if let Some((_, ks)) = o.batches.iter_mut().find(|(x, _)| x == b) {
                    ks.push(k.clone());
                }
            }
            None => fam.entry(base(k)).or_default().push(k.clone()),
        }
    }
    let page = |k: &str| {
        let f = files.get(k).map_or("", String::as_str);
        is_page(f, &plan[k].test)
    };
    let (pages, mut rest): (Vec<_>, Vec<_>) = fam.into_values().partition(|v| page(&v[0]));
    let mut fresh: Vec<(String, Vec<String>)> = Vec::new();
    while !rest.is_empty() {
        let (mut take, mut later, mut t) = (Vec::new(), Vec::new(), 0.0);
        let mut same: BTreeMap<&[String], f64> = BTreeMap::new();
        for v in rest {
            let c = same.entry(&plan[&v[0]].cmd).or_default();
            let (s, e) = (v.len() as f64 * KNIFE_S, v.len() as f64 * 25.0);
            if (t > 0.0 && t + s > NEW_BATCH_S) || (*c > 0.0 && *c + e > SAME_S) {
                later.push(v);
            } else {
                *c += e;
                t += s;
                take.extend(v);
            }
        }
        fresh.push((format!("N-{:02}", fresh.len() + 1), take));
        rest = later;
    }
    let mut ps: Vec<(String, Vec<String>)> = Vec::new();
    for v in pages {
        match ps.last_mut() {
            Some((_, k)) if k.len() + v.len() <= PAGE_BATCH => k.extend(v),
            _ => ps.push((format!("PN-{:03}", ps.len() + 1), v)),
        }
    }
    let names: BTreeSet<&String> = old.batches.iter().map(|b| &b.0).collect();
    if let Some((b, _)) = fresh.iter().chain(&ps).find(|(b, _)| names.contains(b)) {
        return Err(format!("舊單子已經有 {b},先把它改名"));
    }
    // 新的刀最可能出事:排在 F、R 後面、其他前面;新的頁面刀排在頁面最前面
    let at = |o: &Order, p: &[char]| {
        o.batches
            .iter()
            .position(|(b, _)| !b.starts_with(p))
            .unwrap_or(o.batches.len())
    };
    let (n_new, n_page) = (
        fresh.iter().map(|b| b.1.len()).sum::<usize>(),
        ps.iter().map(|b| b.1.len()).sum::<usize>(),
    );
    let i = at(&o, &['F', 'R']);
    o.batches.splice(i..i, fresh);
    let i = o
        .batches
        .iter()
        .position(|(b, _)| page_batch(b))
        .unwrap_or(at(&o, &['F', 'R', 'N', 'H']));
    o.batches.splice(i..i, ps);
    let want: BTreeSet<&String> = plan.keys().filter(|k| !other.contains(*k)).collect();
    let have: BTreeSet<&String> = o.batches.iter().flat_map(|b| &b.1).collect();
    if want != have || have.len() != o.count() {
        return Err("重排以後有少或重複".into());
    }
    let f1 = |o: &Order| {
        o.batches
            .iter()
            .filter(|b| b.0.starts_with("F-"))
            .map(|b| b.1.len())
            .sum::<usize>()
    };
    let say = format!(
        "舊 {} 把;還在 {},沒了 {},新的 {}(要編譯 {n_new},頁面 {n_page},其他併進同字的批);新單子 {} 把、{} 批\nF-01:舊 {} 把,現在 {} 把{}\n",
        old.count(),
        old.count() - gone.len(),
        gone.len(),
        new.len(),
        o.count(),
        o.batches.len(),
        f1(old),
        f1(&o),
        if f1(old) == f1(&o) { "" } else { ",少的要人補" },
    );
    Ok((o, say))
}

pub fn files(plan: &V) -> BTreeMap<String, String> {
    let V::Obj(m) = plan.get("knives") else {
        return BTreeMap::new();
    };
    m.iter()
        .filter_map(|(k, v)| Some((k.clone(), v.get("file").str()?.to_owned())))
        .collect()
}

pub fn cut(a: &[String]) -> R<i32> {
    let mut o: BTreeMap<&str, &str> = BTreeMap::new();
    for p in a.chunks(2) {
        match p {
            [k, v] if ["--plan", "--old", "--other", "--out", "--first"].contains(&k.as_str()) => {
                o.insert(k, v);
            }
            _ => return Err("cut 要 --plan --old --other --out".into()),
        }
    }
    let need = |k: &str| o.get(k).map(Path::new).ok_or(format!("少 {k}"));
    let text = read(need("--plan")?)?;
    let old = Order::read(&read(need("--old")?)?)?;
    let other = read(need("--other")?)?
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let plan = read_plan(&text)?;
    let (new, mut say) = redo(&plan, &files(&parse(&text)?), &old, &other)?;
    let new = match o.get("--first") {
        None => new,
        Some(f) => {
            let mut from = put_first(&old, &read(Path::new(f))?)?;
            // 挑到的裡面有新的刀,舊單子沒有,先放進去才不會被當成別批的
            from.batches[0].1.retain(|k| plan.contains_key(k));
            let (n, _) = redo(&plan, &files(&parse(&text)?), &from, &other)?;
            say += &format!(
                "F-01 換成這次改到的 {} 把;原本 F-01 還在的和其他改到的排在 N 批。總數一樣 {} 把\n",
                n.batches[0].1.len(),
                n.count()
            );
            let ids = |o: &Order| -> BTreeSet<String> {
                o.batches.iter().flat_map(|b| b.1.clone()).collect()
            };
            if ids(&n) != ids(&new) || n.count() != new.count() {
                return Err("換 F-01 以後把數不一樣".into());
            }
            n
        }
    };
    let out = need("--out")?;
    if out.exists() {
        return Err(format!("{} 已經有,不蓋", out.display()));
    }
    fs::write(out, new.text()).map_err(|e| format!("{}:{e}", out.display()))?;
    print!("{say}");
    for (i, l) in lanes(&new).iter().enumerate() {
        let n: usize = new
            .batches
            .iter()
            .filter(|b| l.contains(&b.0))
            .map(|b| b.1.len())
            .sum();
        let s: f64 = new
            .batches
            .iter()
            .filter(|b| l.contains(&b.0))
            .map(|b| secs(&b.0, b.1.len()))
            .sum();
        println!(
            "Mac-{}:{} 批 {n} 把,約 {:.1} 小時",
            i + 1,
            l.len(),
            s / 3600.0
        );
    }
    Ok(0)
}

/// 這次改到的行:檔 → 新檔裡的幾段(頭、尾)。讀 `git diff -U0 --no-renames 舊 新`。
fn hunks(diff: &str) -> BTreeMap<String, Vec<(usize, usize)>> {
    let mut out: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    let mut f = String::new();
    for l in diff.lines() {
        if let Some(p) = l.strip_prefix("+++ ") {
            f = p.strip_prefix("b/").unwrap_or("").to_owned();
        } else if let (Some(h), false) = (l.strip_prefix("@@ -"), f.is_empty()) {
            let mut w = h
                .split_whitespace()
                .nth(1)
                .unwrap_or("")
                .trim_start_matches('+')
                .split(',')
                .map(|x| x.parse::<usize>().unwrap_or(1));
            let a = w.next().unwrap_or(1);
            // 只拿掉字的那種寫 0 行:算它前後兩行
            let n = w.next().unwrap_or(1);
            let e = if n == 0 { a + 1 } else { a + n - 1 };
            out.entry(f.clone()).or_default().push((a, e));
        }
    }
    out
}

/// 換提交時 F-01 挑哪幾把:真的改到的先,其次改到的檔;同樣的照類別(登入、送字、沙盒、接力)。
/// 只決定先後:沒挑上的一把都不拿掉。
///
///   knife-watch first --plan 計畫.json --old-order 舊單子.tsv --diff 改動.diff --tree 原始碼夾
///                     --rules 類別.tsv --other 引擎不排.tsv --n 50 --out 先後.tsv
///
/// 寫出:編號、F-01 或「先」、類別、為什麼、檔。「先」的排在 F-01 後面、其他前面。
pub fn first(a: &[String]) -> R<i32> {
    let o = crate::go::opts(
        a,
        &[
            "--plan",
            "--old-order",
            "--diff",
            "--tree",
            "--rules",
            "--other",
            "--n",
            "--out",
        ],
    )?;
    let need = |k: &str| o.get(k).map(Path::new).ok_or(format!("少 {k}"));
    let text = read(need("--plan")?)?;
    let (ks, all) = (read_plan(&text)?, parse(&text)?);
    let was = Order::read(&read(need("--old-order")?)?)?;
    let was: BTreeSet<String> = was.batches.into_iter().flat_map(|b| b.1).collect();
    let diff = String::from_utf8_lossy(&fs::read(need("--diff")?).map_err(|e| e.to_string())?)
        .into_owned();
    let rules = read(need("--rules")?)?;
    let rules: Vec<(&str, &str)> = rules
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .collect();
    let mut kinds: Vec<&str> = Vec::new();
    for (k, _) in &rules {
        if !kinds.contains(k) {
            kinds.push(k);
        }
    }
    let other: BTreeSet<String> = read(need("--other")?)?
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let n: usize = need("--n")?
        .to_str()
        .and_then(|x| x.parse().ok())
        .ok_or("--n 要數字")?;
    let h = hunks(&diff);
    let mut src: BTreeMap<String, String> = BTreeMap::new();
    for f in h.keys() {
        if let Ok(t) = fs::read(need("--tree")?.join(f)) {
            src.insert(f.clone(), String::from_utf8_lossy(&t).into_owned());
        }
    }
    // 字一樣的刀(kX、kX-2)當一組
    let mut fam: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
    for k in ks.keys().filter(|k| !other.contains(*k)) {
        fam.entry(base(k)).or_default().push(k);
    }
    // (改到的程度, 類別的先後, 這個測試已經有幾把, 編號)
    let mut c: Vec<(usize, usize, usize, &str, &str)> = Vec::new();
    let mut pages = 0;
    for (b, v) in &fam {
        let k = all.get("knives").get(v[0]);
        let f = k.get("file").str().unwrap_or("");
        let old = k.get("old").str().unwrap_or("");
        let hit = src.get(f).is_some_and(|t| {
            let near = |(a, e): &(usize, usize), x: usize, y: usize| x <= e + 1 && y + 1 >= *a;
            t.find(old).is_some_and(|i| {
                let x = t[..i].matches('\n').count() + 1;
                let y = x + old.trim_end_matches('\n').matches('\n').count();
                h[f].iter().any(|r| near(r, x, y))
            })
        });
        let (lv, why) = if v.iter().any(|k| !was.contains(*k)) {
            (0, "新的刀")
        } else if hit {
            (0, "刀落在這次改到的行")
        } else if h.contains_key(f) {
            (1, "同一個檔有改")
        } else {
            continue;
        };
        if is_page(f, &ks[v[0]].test) {
            pages += usize::from(lv == 0);
            continue; // 頁面的另外成批,不進 F-01
        }
        let g = rules
            .iter()
            .find(|(_, p)| f.starts_with(p))
            .and_then(|(k, _)| kinds.iter().position(|x| x == k))
            .unwrap_or(kinds.len());
        c.push((lv, g, 0, b, why));
    }
    // 同一類裡輪流拿不同的測試,不讓一支測試佔滿
    c.sort_unstable();
    let mut seen: BTreeMap<(usize, usize, &str), usize> = BTreeMap::new();
    for x in &mut c {
        let t = ks[fam[x.3][0]].test.as_str();
        let s = seen.entry((x.0, x.1, t)).or_default();
        x.2 = *s;
        *s += 1;
    }
    c.sort_unstable();
    let (mut out, mut got, mut same) = (String::new(), 0, BTreeMap::<&[String], f64>::new());
    let mut count: BTreeMap<(bool, usize), usize> = BTreeMap::new();
    for (lv, g, _, b, why) in &c {
        let v = &fam[b];
        let t = same.entry(&ks[v[0]].cmd).or_default();
        let s = v.len() as f64 * 25.0;
        let f1 = got + v.len() <= n && *t + s <= SAME_S;
        if f1 {
            got += v.len();
            *t += s;
        } else if *lv > 0 {
            continue; // 只是同一個檔、沒挑上的:留在原來的批
        }
        *count.entry((f1, *g)).or_default() += v.len();
        let kind = kinds.get(*g).copied().unwrap_or("其他");
        let f = all.get("knives").get(v[0]).get("file").str().unwrap_or("");
        for k in v {
            out += &format!(
                "{k}\t{}\t{kind}\t{why}\t{f}\n",
                if f1 { "F-01" } else { "先" }
            );
        }
    }
    let f = need("--out")?;
    if f.exists() {
        return Err(format!("{} 已經有,不蓋", f.display()));
    }
    if got == 0 {
        return Err("一把都沒挑到:改動檔或類別檔不對".into());
    }
    fs::write(f, out).map_err(|e| format!("{}:{e}", f.display()))?;
    let say = |f1: bool| -> String {
        (0..=kinds.len())
            .filter_map(|g| {
                let c = count.get(&(f1, g))?;
                Some(format!("{} {c}", kinds.get(g).copied().unwrap_or("其他")))
            })
            .collect::<Vec<_>>()
            .join("、")
    };
    println!("F-01 挑了 {got} 把:{}", say(true));
    println!("改到但沒排進 F-01、接著先跑的:{}", say(false));
    println!("改到的頁面刀 {pages} 組,在頁面批裡跑,不進 F-01");
    Ok(0)
}

/// 照 `first` 的先後,把舊單子裡的這些拿出來:F-01 換成挑到的;「先」的和原本 F-01 剩下的當成新的重排。
fn put_first(old: &Order, first: &str) -> R<Order> {
    let mut f1 = Vec::new();
    let mut out: BTreeSet<&str> = BTreeSet::new();
    for l in first.lines() {
        let w: Vec<&str> = l.split('\t').collect();
        match w[..] {
            [k, "F-01", ..] => f1.push(k.to_owned()),
            [_, "先", ..] => {}
            _ => return Err(format!("先後檔看不懂:{l}")),
        }
        out.insert(base(w[0]));
    }
    let mut o = Order {
        batches: vec![("F-01".into(), f1)],
    };
    for (b, ks) in old.batches.iter().filter(|b| !b.0.starts_with("F-")) {
        let ks: Vec<String> = ks
            .iter()
            .filter(|k| !out.contains(base(k)))
            .cloned()
            .collect();
        if !ks.is_empty() {
            o.batches.push((b.clone(), ks));
        }
    }
    Ok(o)
}

/// 換了提交:引擎不排的那份名單。舊名單上還在的照舊分類;新的先猜一個,印出來給人看。
///
///   knife-watch other --plan 計畫.json --spec knife-spec印的.json --old 舊名單.tsv --out 新名單.tsv
pub fn other(a: &[String]) -> R<i32> {
    let o = crate::go::opts(a, &["--plan", "--spec", "--old", "--out"])?;
    let need = |k: &str| o.get(k).map(Path::new).ok_or(format!("少 {k}"));
    let plan = parse(&read(need("--plan")?)?)?;
    let spec = parse(&read(need("--spec")?)?)?;
    let V::Arr(ks) = spec.get("knives") else {
        return Err("knife-spec 印的看不懂".into());
    };
    let old = read(need("--old")?)?;
    let (mut was, mut own) = (BTreeMap::new(), String::new());
    for l in old.lines() {
        match l.split_once('\t').ok_or("舊名單看不懂")? {
            ("-", _) => own += &format!("{l}\n"), // 自己跑的刀檔沒有編號,照抄
            (k, w) => {
                was.insert(k, w);
            }
        }
    }
    let (mut out, mut new, mut left) = (own, Vec::new(), was.clone());
    let mut all = BTreeSet::new();
    for k in ks {
        let id = k.get("name").str().ok_or("knife-spec 有一把少編號")?;
        all.insert(id);
        let glued = k.get("cmd").strs().iter().any(|w| w.contains(' '));
        if plan.get("knives").get(id) != &V::Null && !glued && !was.contains_key(id) {
            continue; // 引擎會跑
        }
        let guess = if glued {
            "aib-knife整份刀檔"
        } else {
            "aib-knife--spec"
        };
        let w = left.remove(id).unwrap_or_else(|| {
            new.push(format!(
                "{id}\t{guess}\t{}",
                k.get("file").str().unwrap_or("?")
            ));
            guess
        });
        out += &format!("{id}\t{w}\n");
    }
    let V::Obj(p) = plan.get("knives") else {
        return Err("計畫看不懂".into());
    };
    if let Some(k) = p.keys().find(|k| !all.contains(k.as_str())) {
        return Err(format!("計畫裡的 {k} 不在 knife-spec 裡"));
    }
    let f = need("--out")?;
    if f.exists() {
        return Err(format!("{} 已經有,不蓋", f.display()));
    }
    fs::write(f, &out).map_err(|e| format!("{}:{e}", f.display()))?;
    println!(
        "全部有編號的 {} 把;引擎不排的 {} 行(舊的沒了 {},新的 {})",
        all.len(),
        out.lines().count(),
        left.len(),
        new.len()
    );
    for l in &new {
        println!("新的,要人看分類對不對\t{l}");
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hunks_are_lines_of_the_new_file() {
        let d = "--- a/x.rs\n+++ b/x.rs\n@@ -3,2 +4,3 @@ fn a()\n+a\n@@ -9 +11,0 @@\n-b\n--- a/y\n+++ /dev/null\n@@ -1 +0,0 @@\n";
        let h = hunks(d);
        assert_eq!(h["x.rs"], [(4, 6), (11, 12)]);
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn a_new_first_batch_moves_knives_and_drops_none() {
        let old = Order::read("F-01\ta\nF-01\tb\nR-01\tc\nG-01\td\nG-01\td-2\nG-02\te\n").unwrap();
        let plan: BTreeMap<String, Knife> = ["a", "b", "c", "d", "d-2", "e", "z"]
            .into_iter()
            .map(|x| (x.to_owned(), k(x)))
            .collect();
        let from = put_first(&old, "d\tF-01\nd-2\tF-01\nz\tF-01\nc\t先\n").unwrap();
        let (o, _) = redo(&plan, &BTreeMap::new(), &from, &BTreeSet::new()).unwrap();
        assert_eq!(
            o.text(),
            "F-01\td\nF-01\td-2\nF-01\tz\nN-01\ta\nN-01\tb\nN-01\tc\nG-02\te\n"
        );
        assert!(put_first(&old, "d\t?\n").is_err());
    }

    fn k(cmd: &str) -> Knife {
        Knife {
            test: "t".into(),
            cmd: vec!["cargo".into(), cmd.into()],
        }
    }

    #[test]
    fn words_are_written_so_that_bash_reads_the_same() {
        assert_eq!(quote("a'b\\c\nd\te"), "$'a\\'b\\\\c\\nd\\te'");
        assert_eq!(word("--test=x"), "$'--test=x'");
        assert_eq!(word("a::b-c/d.rs"), "a::b-c/d.rs");
    }

    #[test]
    fn a_lone_brace_goes_through_a_function() {
        let p = parse(r#"{"knives":{"a":{"file":"f","old":"}","new":"","expect_fail":"t","cmd":["cargo","x y"]}}}"#).unwrap();
        assert_eq!(
            render(&p, &["a".into()]).unwrap(),
            "kz0() { python3 -I scripts/knife.py \"$1\" \"$2\" \"$3\" --expect-fail \"$4\" -- cargo $'x y'; }\nkz0 $'f' $'}' $'' $'t'\n"
        );
    }

    #[test]
    fn a_new_commit_keeps_the_old_places_and_puts_the_new_in_front() {
        let old = Order::read("F-01\ta\nR-01\tb\nH-01\tc\nH-01\tgone\nG-01\td\n").unwrap();
        let plan = ["a", "b", "c", "d", "d-2", "n", "x"]
            .iter()
            .map(|i| ((*i).to_owned(), k("1")))
            .collect();
        let (o, say) = redo(
            &plan,
            &BTreeMap::new(),
            &old,
            &BTreeSet::from(["x".to_owned()]),
        )
        .unwrap();
        assert_eq!(
            o.text(),
            "F-01\ta\nR-01\tb\nN-01\tn\nH-01\tc\nG-01\td\nG-01\td-2\n"
        );
        assert!(say.contains("還在 4,沒了 1,新的 2"), "{say}");
        assert!(Order::read("A\t1\nB\t2\nA\t3\n").is_err());
        assert!(Order::read("A\t1\nB\t1\n").is_err());
    }

    #[test]
    fn one_command_is_never_ten_minutes_in_a_new_batch() {
        let plan: BTreeMap<String, Knife> = (0..60).map(|i| (format!("k{i:02}"), k("1"))).collect();
        let old = Order::read("F-01\tk00\n").unwrap();
        let (o, _) = redo(&plan, &BTreeMap::new(), &old, &BTreeSet::new()).unwrap();
        assert!(o.batches.iter().all(|b| b.1.len() * 25 <= 480), "{o:?}");
        assert_eq!(o.count(), 60);
    }

    #[test]
    fn the_first_mac_alone_has_f_and_pages_stay_on_one_mac() {
        let o = Order::read("F-01\ta\nR-01\tb\nH-01\tc\nH-02\td\nP-001\te\nP-002\tf\nG-01\tg\n")
            .unwrap();
        let l = lanes(&o);
        assert_eq!(l[0][0], "F-01");
        assert_eq!(
            l.iter()
                .filter(|x| x.iter().any(|b| b.starts_with('P')))
                .count(),
            1
        );
        assert_eq!(l.iter().map(Vec::len).sum::<usize>(), 7);
    }
}
