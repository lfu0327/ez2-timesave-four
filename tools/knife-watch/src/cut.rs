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
            [k, v] if ["--plan", "--old", "--other", "--out"].contains(&k.as_str()) => {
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
    let (new, say) = redo(&read_plan(&text)?, &files(&parse(&text)?), &old, &other)?;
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
