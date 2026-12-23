//! 頁面刀的紅因:引擎對頁面刀只要頁面檢查有任何一條紅就記 BIT(runner.rs 的 decide_node_page),
//! 不看是不是刀檔寫的那一條。這裡把帳本存的那一條(failed 的第一個名字)和刀檔註解寫的名字對一次。
//! 只讀紀錄和原始碼,不跑刀,不改任何人算數不算數。
//!
//!   knife-watch why --plan 計畫.json --tree 那個提交的原始碼 --out 名單.tsv        先做名單(不給夾)
//!   knife-watch why --want 名單.tsv [--out 檔.tsv] 夾…                             再比,不用計畫和原始碼
//!     夾 = 大跑的 run、789 的 run、補跑的 run(裡面要有 same.txt);正在跑的也可以,只看已經寫進帳本的。
//!
//! 結束碼:0 都對上;1 有要看的(對不上、沒寫、沒存到、還沒跑);2 用法或讀檔錯。
use crate::json::parse;
use crate::{go, read, rules, R};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// 刀檔註解寫的名字。pre = 寫成 `r40_*` 的開頭。
#[derive(Debug, Clone, Default, PartialEq)]
struct Want {
    /// 「red on」「紅在」「reason:」後面的
    said: BTreeSet<String>,
    /// 註解裡其他提到、頁面檢查裡真的有的
    near: BTreeSet<String>,
}

fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// 一段字開頭的名字。要有底線才算,免得把一般英文字當名字;`r40_*` 照星號留著。
fn name(t: &str) -> Option<String> {
    let t = t.trim_start_matches([' ', '`', '「', '\'', '"', '(', ':', ':']);
    let mut n: String = t.chars().take_while(|c| name_char(*c)).collect();
    if !n.contains('_') {
        return None;
    }
    if t[n.len()..].starts_with('*') {
        n.push('*');
    }
    Some(n)
}

/// 頁面檢查裡所有 `reason: 名字`。
fn known(tests: &str) -> BTreeSet<String> {
    tests
        .split("reason: ")
        .skip(1)
        // 只收真的名字;`reason: 'page_only'` 是考題自己的假資料
        .filter(|t| t.starts_with(name_char))
        .filter_map(|t| name(t.get(..200.min(t.len())).unwrap_or(t)))
        .collect()
}

/// 註解的一行是不是一把刀的開頭(`# TB5 …`、`# r9-2 …` 不算)。
fn labels(l: &str) -> bool {
    let w = l.trim_start_matches(['#', ' ']);
    let w: String = w
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    let up = w.chars().take_while(char::is_ascii_uppercase).count();
    up >= 1 && w[up..].starts_with(|c: char| c.is_ascii_digit())
}

/// 第 `at` 行(從 1 數)那把刀,上面緊接著的註解和同一行後面的註解。
fn note(sh: &[&str], at: usize) -> (String, String) {
    let end = at.saturating_sub(1).min(sh.len());
    let mut i = end;
    while i > 0 && sh[i - 1].trim_start().starts_with('#') {
        i -= 1;
    }
    let all = &sh[i..end];
    let own = all.iter().rposition(|l| labels(l)).unwrap_or(0);
    let tail = sh
        .get(end)
        .and_then(|l| l.rsplit_once(" # "))
        .map_or("", |x| x.1);
    let one = |v: &[&str]| format!("{} {tail}", v.join(" ")).trim().to_owned();
    (one(&all[own..]), one(all))
}

fn want_in(t: &str, known: &BTreeSet<String>) -> Want {
    let mut w = Want::default();
    let low = t.to_ascii_lowercase();
    for key in ["red on", "紅在", "先撞", "reason:", "reason:"] {
        for (i, _) in low.match_indices(key) {
            // 「red on A / B」「A、B」都算寫了
            let mut rest = &t[i + key.len()..];
            while let Some(n) = name(rest) {
                let at = rest.find(n.trim_end_matches('*')).unwrap_or(0) + n.len();
                w.said.insert(n);
                rest = rest[at..].trim_start_matches(['`', '」', ' ']);
                let next = ["/", "、", "or ", "和"]
                    .iter()
                    .find_map(|s| rest.strip_prefix(s));
                match next {
                    Some(r) => rest = r,
                    None => break,
                }
            }
        }
    }
    let mut rest = t;
    while let Some(i) = rest.find(name_char) {
        rest = &rest[i..];
        let len = rest.find(|c| !name_char(c)).unwrap_or(rest.len());
        if let Some(n) = name(rest) {
            let after = rest[n.trim_end_matches('*').len()..].trim_start();
            let than = t[..t.len() - rest.len()].trim_end().ends_with('比'); // 「比 X 先紅」說的是別條
            if !than && known.contains(&n) && ["先紅", "先咬"].iter().any(|s| after.starts_with(s))
            {
                w.near.remove(&n);
                w.said.insert(n);
            } else if !w.said.contains(&n) && (known.contains(&n) || n.ends_with('*')) {
                w.near.insert(n);
            }
        }
        rest = &rest[len..];
    }
    w
}

/// 自己那一段先看;那一段一個名字都沒有,才看整塊註解。
fn want(sh: &[&str], at: usize, known: &BTreeSet<String>) -> Want {
    let (own, all) = note(sh, at);
    let w = want_in(&own, known);
    if w == Want::default() {
        return want_in(&all, known);
    }
    w
}

fn hit(set: &BTreeSet<String>, red: &str) -> bool {
    set.iter()
        .any(|n| n == red || n.strip_suffix('*').is_some_and(|p| red.starts_with(p)))
}

const OK: &str = "對上";
const NO: &str = "對不上";
const SIDE: &str = "註解提到,但不是明寫的那一條";
const MIXED: &str = "有時對有時不對";
const BLANK: &str = "刀檔沒寫";
const LOST: &str = "紀錄沒有那一條的名字";
const NONE: &str = "還沒有咬到的紀錄";
const ALL: [&str; 8] = [NO, SIDE, MIXED, LOST, ELSE, BLANK, NONE, OK];

/// 安全席 12-23 17:01:刀上寫的和實際紅的完全相同才算對。
/// 寫成 `r40_*` 的、註解提到好幾條而沒說是哪一條的,都不算對,另列給人看。
fn one(w: &Want, red: Option<&str>) -> &'static str {
    let Some(red) = red else { return LOST };
    if w.said.is_empty() && w.near.is_empty() {
        BLANK
    } else if w.said.contains(red) || w.said.is_empty() && w.near.len() == 1 && w.near.contains(red)
    {
        OK
    } else if hit(&w.said, red) || hit(&w.near, red) {
        SIDE
    } else {
        NO
    }
}

/// 底下每一本帳:`ledger.jsonl`,不管在第幾層。
fn ledgers(d: &Path, out: &mut Vec<PathBuf>) {
    let p = d.join("ledger.jsonl");
    if p.is_file() {
        out.push(p);
    }
    for s in go::subs(d) {
        if !s.is_symlink() {
            ledgers(&s, out);
        }
    }
}

/// 帳本裡咬到的頁面刀:編號 → 每一次紅的那一條(沒存到就 None)。正在寫的最後半行跳過,別的行壞了就停。
fn reds(
    text: &str,
    pages: &BTreeSet<&String>,
    out: &mut BTreeMap<String, Vec<Option<String>>>,
) -> Vec<String> {
    let mut bad = Vec::new();
    let ls: Vec<&str> = text.lines().collect();
    for (n, l) in ls.iter().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let v = match parse(l) {
            Ok(v) => v,
            Err(_) if n + 1 == ls.len() && !text.ends_with('\n') => break,
            Err(e) => {
                bad.push(format!("第 {} 行:{e}", n + 1));
                continue;
            }
        };
        let Some(k) = v.get("knife").str() else {
            bad.push(format!("第 {} 行少 knife", n + 1));
            continue;
        };
        // 同一把再跑會加 -2;可是計畫裡也有本來就叫 -2 的,那是另一把
        let k = k.to_owned();
        let k = match k.split_once('-') {
            Some((b, _)) if !pages.contains(&k) => b.to_owned(),
            _ => k,
        };
        if v.get("status").str() != Some("BIT") || !pages.contains(&k) {
            continue;
        }
        // 有名字因為樣子怪被引擎丟掉,留下來的第一個就不一定是真的第一個
        let lost = v.get("failed_dropped").num().unwrap_or(0.0) > 0.0;
        let red = v.get("failed").strs().into_iter().next().filter(|_| !lost);
        out.entry(k)
            .or_default()
            .push(red.map(|r| r.trim_end_matches([':', '.', '-']).to_owned()));
    }
    bad
}

fn head(tree: &Path) -> R<String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(tree)
        .args(["rev-parse", "HEAD"])
        .output()
        .map_err(|e| format!("git:{e}"))?;
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_owned())
}

/// 一把頁面刀:刀檔寫了什麼。
#[derive(Debug, Clone, PartialEq)]
struct Knife {
    at: String,
    want: Want,
    note: String,
    /// 引擎只對 apps/web/ 底下的這樣判;別處的檔用同一支測試,帳本只有測試的名字,看不出來
    page: bool,
}

/// 從計畫和那個提交的原始碼讀。回:提交、每一把、寫的名字在頁面檢查裡找不到的有幾把。
fn from_tree(plan: &Path, tree: &Path) -> R<(String, BTreeMap<String, Knife>, usize)> {
    let v = parse(&read(plan)?)?;
    let commit = v.get("commit").str().unwrap_or("").to_owned();
    if commit.len() != 40 || head(tree)? != commit {
        return Err(format!("原始碼不是計畫的提交 {commit}"));
    }
    let crate::json::V::Obj(ks) = v.get("knives") else {
        return Err("計畫裡沒有 knives".into());
    };
    let known = known(&read(&tree.join("apps/web/test/ws-static.test.cjs"))?);
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let (mut out, mut gone) = (BTreeMap::new(), 0);
    for (id, k) in ks {
        if k.get("expect_fail").str() != Some(rules::PAGE_TEST) {
            continue;
        }
        let at = k
            .get("at")
            .str()
            .ok_or(format!("{id} 沒有寫在哪個刀檔(at)"))?;
        let bad = || format!("{id} 的 at 看不懂:{at}");
        let (sh, n) = at.rsplit_once(':').ok_or_else(bad)?;
        let n: usize = n.parse().map_err(|_| bad())?;
        if !files.contains_key(sh) {
            files.insert(sh.to_owned(), read(&tree.join(sh))?);
        }
        let ls: Vec<&str> = files[sh].lines().collect();
        let want = want(&ls, n, &known);
        // 註解原文不抄:名單會公開,註解裡有人名、機器名。要看就開刀檔那一行
        let mut note = String::new();
        let found = |s: &String| known.iter().any(|k| hit(&BTreeSet::from([s.clone()]), k));
        if !want.said.is_empty() && !want.said.iter().any(found) {
            gone += 1;
            note += "(寫的名字在頁面檢查裡找不到)";
        }
        let page = rules::is_page(k.get("file").str().unwrap_or(""), rules::PAGE_TEST);
        let at = at.to_owned();
        out.insert(
            id.clone(),
            Knife {
                at,
                want,
                note,
                page,
            },
        );
    }
    if out.is_empty() || known.is_empty() {
        return Err("計畫裡沒有頁面刀,或頁面檢查裡讀不到 reason".into());
    }
    Ok((commit, out, gone))
}

const HEAD: &str = "結果\t編號\t刀檔:行\t刀檔寫的\t註解也提到\t紅的那一條\t附註";
/// 別處的檔,帳本只有測試的名字。
const ELSE: &str = "不是頁面的檔";

fn names(s: &BTreeSet<String>) -> String {
    s.iter().cloned().collect::<Vec<_>>().join("、")
}

/// 讀以前 `--out` 寫的表(不用再有計畫和原始碼)。
fn from_table(t: &str) -> R<(String, BTreeMap<String, Knife>)> {
    let mut ls = t.lines();
    let commit = ls.next().and_then(|l| l.strip_prefix("# ")).unwrap_or("");
    if commit.len() != 40 || ls.next() != Some(HEAD) {
        return Err("名單的頭兩行不對".into());
    }
    let mut out = BTreeMap::new();
    for (n, l) in ls.enumerate() {
        let w: Vec<&str> = l.split('\t').collect();
        let [kind, id, at, said, near, _, note] = w[..] else {
            return Err(format!("名單第 {} 行不是七欄", n + 3));
        };
        let set = |t: &str| {
            t.split('、')
                .filter(|x| !x.is_empty())
                .map(str::to_owned)
                .collect()
        };
        let k = Knife {
            at: at.to_owned(),
            want: Want {
                said: set(said),
                near: set(near),
            },
            note: note.to_owned(),
            page: kind != ELSE,
        };
        if out.insert(id.to_owned(), k).is_some() {
            return Err(format!("名單裡 {id} 有兩行"));
        }
    }
    Ok((commit.to_owned(), out))
}

pub fn why(a: &[String]) -> R<i32> {
    let (mut opt, mut i) = (BTreeMap::new(), 0);
    while let [k, v, ..] = &a[i.min(a.len())..] {
        if !["--plan", "--tree", "--want", "--out"].contains(&k.as_str()) {
            break;
        }
        opt.insert(k.as_str(), Path::new(v));
        i += 2;
    }
    let dirs = &a[i.min(a.len())..];
    if let Some(x) = dirs.iter().find(|d| d.starts_with("--")) {
        return Err(format!("看不懂 {x}(選項要放在夾的前面,後面要有字)"));
    }
    let (commit, pages) = match (opt.get("--plan"), opt.get("--tree"), opt.get("--want")) {
        (Some(p), Some(t), None) => {
            let (c, k, gone) = from_tree(p, t)?;
            println!("刀檔寫的名字在頁面檢查裡找不到的 {gone} 把");
            (c, k)
        }
        (None, None, Some(w)) => from_table(&read(w)?)?,
        _ => {
            return Err(
                "why (--plan 計畫.json --tree 原始碼 | --want 名單.tsv) [--out 檔.tsv] [夾…]"
                    .into(),
            )
        }
    };
    let ids: BTreeSet<&String> = pages.keys().collect();
    let (mut seen, mut broken) = (BTreeMap::new(), 0);
    for d in dirs {
        let d = Path::new(d);
        if !read(&d.join("same.txt"))?.starts_with(&commit) {
            return Err(format!(
                "{} 不是這個提交的夾(看裡面的 same.txt)",
                d.display()
            ));
        }
        let mut ls = Vec::new();
        ledgers(d, &mut ls);
        if ls.is_empty() {
            return Err(format!("{} 底下沒有帳本", d.display()));
        }
        for l in ls {
            for e in reds(&read(&l)?, &ids, &mut seen) {
                println!("跳過看不懂的一行:{} {e}", l.display());
                broken += 1;
            }
        }
    }
    let mut rows: Vec<(&str, String)> = Vec::new();
    for (id, k) in &pages {
        let got = seen.get(id).cloned().unwrap_or_default();
        let kinds: BTreeSet<&str> = got.iter().map(|r| one(&k.want, r.as_deref())).collect();
        let kind = match kinds.len() {
            _ if !k.page => ELSE,
            0 if k.want == Want::default() => BLANK,
            0 => NONE,
            1 => kinds.into_iter().next().unwrap_or(NONE),
            _ => MIXED,
        };
        let red: BTreeSet<String> = got
            .iter()
            .map(|r| r.clone().unwrap_or("(沒存到)".into()))
            .collect();
        let (said, near) = (names(&k.want.said), names(&k.want.near));
        rows.push((
            kind,
            format!(
                "{kind}\t{id}\t{}\t{said}\t{near}\t{}\t{}\n",
                k.at,
                names(&red),
                k.note
            ),
        ));
    }
    rows.sort_by_key(|(k, l)| (ALL.iter().position(|a| a == k), l.clone()));
    let n = |ks: &[&str]| rows.iter().filter(|r| ks.contains(&r.0)).count();
    let wrote = pages.values().filter(|k| k.want != Want::default()).count();
    println!(
        "{commit}\n頁面刀 {} 把:刀檔有寫名字 {wrote},沒寫 {}",
        pages.len(),
        pages.len() - wrote
    );
    for k in ALL {
        println!("{k}\t{}", n(&[k]));
    }
    // 沒寫的、沒存到的比不出來,不進分母。「註解提到」多半是註解寫了好幾條,分開數,不推高警戒
    let all = n(&[NO, SIDE, MIXED, OK]);
    let pct = |x: usize| format!("{x} 把({:.1}%)", 100.0 * x as f64 / all.max(1) as f64);
    println!(
        "有咬到紀錄的 {} 把,比得出來的 {all} 把。對不上加有時不對 {},註解提到的另外 {},都要逐把判。安全席 12-23 17:01:比例明顯高於 3/50(6%)就停下來查引擎",
        seen.len(),
        pct(n(&[NO, MIXED])),
        pct(n(&[SIDE]))
    );
    println!(
        "刀檔沒寫的 {} 把比不出來,收據要寫明;「對上」只表示名字相同",
        n(&[BLANK])
    );
    if let Some(p) = opt.get("--out") {
        let t: String = rows.iter().map(|r| r.1.as_str()).collect();
        std::fs::write(p, format!("# {commit}\n{HEAD}\n{t}"))
            .map_err(|e| format!("{}:{e}", p.display()))?;
        println!("逐把寫在 {}", p.display());
    }
    for r in rows
        .iter()
        .filter(|r| [NO, SIDE, MIXED, LOST].contains(&r.0))
    {
        print!("{}", r.1);
    }
    Ok(i32::from(broken > 0 || rows.iter().any(|r| r.0 != OK)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(sh: &str, at: usize) -> Want {
        let k = known(
            "ok(x, 'reason: need_a'); 'reason: need_b ' + z; 'reason: r40_c:' 'reason: plain' {reason: 'page_only'}",
        );
        want(&sh.lines().collect::<Vec<_>>(), at, &k)
    }
    fn set(v: &[&str]) -> BTreeSet<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn names_are_read_from_the_knifes_own_note() {
        assert_eq!(w("# A1 x (red on need_a)\nk 1", 2).said, set(&["need_a"]));
        assert_eq!(
            w("# A1 x(紅在 not_there_x)\nk 1", 2).said,
            set(&["not_there_x"])
        );
        assert_eq!(
            w("# A1 x (reason: need_a —— need_b 後面)\nk 1", 2),
            Want {
                said: set(&["need_a"]),
                near: set(&["need_b"])
            }
        );
        assert_eq!(
            w("# A1 x(need_a;plain;who_knows)\nk 1", 2),
            Want {
                said: set(&[]),
                near: set(&["need_a"])
            }
        );
        assert_eq!(
            w("# A1 red on need_a / need_b\nk 1", 2).said,
            set(&["need_a", "need_b"])
        );
        assert_eq!(
            w("# A1 the reason dropped for its code\nk 1", 2),
            Want::default()
        );
        assert_eq!(w("# A1 (page_only)\nk 1", 2), Want::default());
        assert_eq!(
            w("# A1 (need_b 先紅;need_a)\nk 1", 2),
            Want {
                said: set(&["need_b"]),
                near: set(&["need_a"])
            }
        );
        assert_eq!(
            w("# A1 (reason: need_a —— 比 need_b 先紅)\nk 1", 2),
            Want {
                said: set(&["need_a"]),
                near: set(&["need_b"])
            }
        );
        // 上一把的不算;自己那一段沒寫,才看整塊
        assert_eq!(
            w("# A1 (red on need_a)\nk 1\n# A2 (red on need_b)\nk 2", 4).said,
            set(&["need_b"])
        );
        assert_eq!(
            w("# 這一段 need_a\n# A2 (red on need_b)\nk 2", 3),
            Want {
                said: set(&["need_b"]),
                near: set(&[])
            }
        );
        assert_eq!(
            w("# 這一段都紅在 need_a\n# A2 沒寫\nk 2", 3).said,
            set(&["need_a"])
        );
        assert_eq!(w("# A1 (red on need_a)\nk 1\nk 2", 3), Want::default());
        assert_eq!(w("k 1 # red on need_a", 1).said, set(&["need_a"]));
    }

    #[test]
    fn a_red_is_held_against_what_the_knife_says() {
        let both = Want {
            said: set(&["need_a"]),
            near: set(&["need_b", "r40_*"]),
        };
        assert_eq!(one(&both, Some("need_a")), OK);
        assert_eq!(one(&both, Some("need_b")), SIDE);
        assert_eq!(one(&both, Some("r40_x")), SIDE);
        assert_eq!(one(&both, Some("need_c")), NO);
        assert_eq!(one(&both, None), LOST);
        let near = Want {
            said: set(&[]),
            near: set(&["need_b"]),
        };
        assert_eq!(one(&near, Some("need_b")), OK);
        assert_eq!(one(&near, Some("need_a")), NO);
        let two = Want {
            said: set(&[]),
            near: set(&["need_a", "need_b"]),
        };
        assert_eq!(one(&two, Some("need_b")), SIDE);
        assert_eq!(
            one(
                &Want {
                    said: set(&["r40_*"]),
                    near: set(&[])
                },
                Some("r40_x")
            ),
            SIDE
        );
        assert_eq!(one(&Want::default(), Some("need_a")), BLANK);
    }

    #[test]
    fn a_table_reads_back() {
        let t = format!("# {}\n{HEAD}\n{NONE}\tk1\ta.sh:3\tneed_a、need_b\tr40_*\t\tx\n{ELSE}\tk2\ta.sh:5\t\t\t\t\n", "a".repeat(40));
        let (c, m) = from_table(&t).unwrap();
        assert_eq!((c.len(), m.len()), (40, 2));
        assert_eq!(
            m["k1"].want,
            Want {
                said: set(&["need_a", "need_b"]),
                near: set(&["r40_*"])
            }
        );
        assert!(m["k1"].page && !m["k2"].page && m["k2"].want == Want::default());
        assert!(from_table(&t.replace("a.sh:5\t", "a.sh:5 ")).is_err());
    }

    #[test]
    fn a_ledger_is_read_while_it_is_written() {
        let ids: Vec<String> = ["k1", "k2", "k3"].map(str::to_owned).into();
        let pages: BTreeSet<&String> = ids.iter().collect();
        let row = |k: &str, st: &str, f: &str, d: u32| {
            format!("{{\"knife\":\"{k}\",\"status\":\"{st}\",\"failed\":[{f}],\"failed_dropped\":{d}}}\n")
        };
        let t = row("k1", "BIT", "\"a_b:\",\"c_d\"", 0)
            + &row("k1-2", "BIT", "\"c_d\"", 0)
            + &row("k2", "SURVIVED", "", 0)
            + &row("k3", "BIT", "\"a_b\"", 1)
            + &row("kz", "BIT", "\"a_b\"", 0);
        let mut m = BTreeMap::new();
        assert!(reds(&(t.clone() + "{\"knife\":\"k"), &pages, &mut m).is_empty());
        assert_eq!(m["k1"], [Some("a_b".to_owned()), Some("c_d".to_owned())]);
        assert_eq!(m["k3"], [None]);
        assert_eq!(m.len(), 2);
        // 中間壞一行:說出來,其他的照讀
        let mut m = BTreeMap::new();
        assert_eq!(reds(&("{bad\n".to_owned() + &t), &pages, &mut m).len(), 1);
        assert_eq!(m.len(), 2);
        // 計畫裡本來就叫 k1-2 的是另一把
        let two = "k1-2".to_owned();
        let pages: BTreeSet<&String> = ids.iter().chain([&two]).collect();
        let mut m = BTreeMap::new();
        reds(&t, &pages, &mut m);
        assert_eq!((m["k1"].len(), m["k1-2"].len()), (1, 1));
    }
}
