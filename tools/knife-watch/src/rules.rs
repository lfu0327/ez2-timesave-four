//! 判斷規則。只看引擎印的字和帳本,不自己判咬不咬。
use crate::json::{parse, V};
use std::collections::{BTreeMap, BTreeSet};

/// 綠的基準最多管多久。安全席 12-23:同一指令連跑超過 10 分鐘就要再查。
pub const FRESH: f64 = 600.0;
pub const PAGE_TEST: &str = "the_page_is_checked_without_a_browser";

#[derive(Debug, Clone, PartialEq)]
pub struct Knife {
    pub test: String,
    pub cmd: Vec<String>,
}

pub fn is_page(file: &str, test: &str) -> bool {
    file.starts_with("apps/web/") && test == PAGE_TEST
}

pub fn read_plan(text: &str) -> Result<BTreeMap<String, Knife>, String> {
    let v = parse(text)?;
    let V::Obj(m) = v.get("knives") else {
        return Err("計畫裡沒有 knives".into());
    };
    m.iter()
        .map(|(id, k)| {
            let (Some(file), Some(test)) = (k.get("file").str(), k.get("expect_fail").str()) else {
                return Err(format!("{id} 少欄位"));
            };
            // 引擎對頁面刀不用刀檔寫的指令,全部是同一條 node
            let cmd = if is_page(file, test) {
                vec!["page".to_owned()]
            } else {
                k.get("cmd").strs()
            };
            if cmd.is_empty() {
                return Err(format!("{id} 沒有指令"));
            }
            Ok((
                id.clone(),
                Knife {
                    test: test.to_owned(),
                    cmd,
                },
            ))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub knife: String,
    pub status: String,
    pub base: f64,
    pub mutate: f64,
    pub end: f64,
    pub failed: Vec<String>,
}

/// 引擎給「沒有列的刀」補的 NOT-RUN 沒有 finished_at,照樣收。
pub fn read_ledger(text: &str) -> Result<Vec<Row>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| {
            let v = parse(l).map_err(|e| format!("第 {} 行:{e}", n + 1))?;
            let s = |k: &str| {
                v.get(k)
                    .str()
                    .map(str::to_owned)
                    .ok_or(format!("第 {} 行少 {k}", n + 1))
            };
            if v.get("reused") == &V::Bool(true) {
                return Err(format!("第 {} 行是沿用的,這一輪不收", n + 1));
            }
            Ok(Row {
                knife: s("knife")?,
                status: s("status")?,
                base: v.get("baseline_secs").num().unwrap_or(0.0),
                mutate: v.get("mutate_secs").num().unwrap_or(0.0),
                end: v.get("finished_at").num().unwrap_or(0.0),
                failed: v.get("failed").strs(),
            })
        })
        .collect()
}

/// 哪些 BIT 不能算:離上一次綠的基準超過 10 分鐘,或前面根本沒看到基準。
/// `tail_ok`:這一批後面有沒有再查過一次、是綠的。只有頁面批需要(None = 不需要)。
/// `red`:後來基準紅了的指令,上次綠之後的 BIT 全部不算。
pub fn void(
    rows: &[Row],
    plan: &BTreeMap<String, Knife>,
    tail_ok: Option<bool>,
    red: &BTreeSet<Vec<String>>,
) -> Vec<String> {
    let mut out = Vec::new();
    for c in red {
        out.extend(since_green(rows, plan, c));
    }
    let mut green: Option<(&[String], f64)> = None;
    for r in rows {
        let Some(k) = plan.get(&r.knife) else {
            out.push(r.knife.clone());
            continue;
        };
        if r.base > 0.0 {
            green = Some((&k.cmd, r.end - r.mutate));
        }
        let ok = green.is_some_and(|(c, at)| c == k.cmd.as_slice() && r.end - at <= FRESH)
            && tail_ok != Some(false);
        if r.status == "BIT" && !ok && !out.contains(&r.knife) {
            out.push(r.knife.clone());
        }
    }
    out
}

/// 睡著的時候,引擎的碼錶不走、時鐘照走,`void` 會把綠的時間算晚。這裡只看時鐘,再逐把算一次。
/// 一列和前一列差的時間,比它自己記的多出一分鐘以上,綠的時間就從前一列往後算(最早可能是那時候)。
/// `started`:引擎這一批開始的時間;不知道(引擎中途死了),到下一次綠以前都不算。回:不能算的 BIT。
pub fn slept(
    rows: &[Row],
    cmd: &BTreeMap<String, Vec<String>>,
    started: Option<f64>,
) -> BTreeSet<String> {
    let (mut out, mut last) = (BTreeSet::new(), started);
    let mut green: Option<(&Vec<String>, f64)> = None;
    for r in rows.iter().filter(|r| r.end > 0.0) {
        let c = cmd.get(&r.knife);
        if let (true, Some(c)) = (r.base > 0.0, c) {
            let at = match last {
                Some(p) if (r.end - p - r.base - r.mutate).abs() <= 60.0 => r.end - r.mutate,
                Some(p) if p <= r.end => p + r.base,
                _ => 0.0,
            };
            green = Some((c, at));
        }
        let ok = green.is_some_and(|(g, at)| Some(g) == c && (0.0..=FRESH).contains(&(r.end - at)));
        if r.status == "BIT" && !ok {
            out.insert(r.knife.clone());
        }
        last = Some(r.end);
    }
    out
}

/// 這個指令上一次綠的基準之後(綠的那一列自己也算)的 BIT。
pub fn since_green(rows: &[Row], plan: &BTreeMap<String, Knife>, cmd: &[String]) -> Vec<String> {
    let mine = |r: &&Row| plan.get(&r.knife).is_some_and(|k| k.cmd == cmd);
    let from = rows
        .iter()
        .rposition(|r| r.base > 0.0 && mine(&r))
        .unwrap_or(0);
    rows[from..]
        .iter()
        .filter(|r| r.status == "BIT" && mine(r))
        .map(|r| r.knife.clone())
        .collect()
}

/// 頁面測試裡量時間的那幾項(ws-static 量一行畫多久,超過 50 毫秒就紅)。機器忙就會自己紅,
/// 和刀無關,前後各查一次基準都綠也看不出來。只紅這幾項的,不當作咬到。
pub const CLOCKY: [&str; 1] = ["md_no_slow_line"];
pub fn only_clock(r: &Row, k: &Knife) -> bool {
    k.cmd == ["page"]
        && r.status == "BIT"
        && (r.failed.is_empty() || r.failed.iter().all(|f| CLOCKY.contains(&f.as_str())))
}

/// aib-knife 印的結果:(結果, 編號, 紅了哪些)。
pub fn said(t: &str) -> Vec<(String, String, Vec<String>)> {
    t.lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let (st, k) = (w.next()?, w.next()?);
            if !["BIT", "SURVIVED", "NOT-FALLEN", "NOT-RUN"].contains(&st) {
                return None;
            }
            let f = l.split_once("failed=[").map_or("", |x| x.1);
            let f = f.split('"').skip(1).step_by(2).map(str::to_owned);
            Some((st.to_owned(), k.to_owned(), f.collect()))
        })
        .collect()
}

/// 引擎印過「基準紅了」的那幾個指令。
pub fn reds(out: &str, plan: &BTreeMap<String, Knife>) -> BTreeSet<Vec<String>> {
    out.lines()
        .filter(|l| l.starts_with("NOT-RUN ") && l.contains("reason=baseline"))
        .filter_map(|l| {
            plan.get(l.split_whitespace().nth(1)?)
                .map(|k| k.cmd.clone())
        })
        .collect()
}

/// 頁面那支測試檔的,不管引擎怎麼叫它,都不能在換日前後跑。
pub fn at_night(cmd: &[String]) -> bool {
    cmd.iter().any(|w| w == "page" || w == "page_static")
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stop {
    Survived(String),
    ThreeNotRun(Vec<String>),
    BaselineRed(String),
}

/// 一行一行看引擎印的字。
#[derive(Default)]
pub struct Live {
    not_run: Vec<String>,
    row: usize,
}

impl Live {
    pub fn line(&mut self, l: &str, plan: &BTreeMap<String, Knife>) -> Option<Stop> {
        let mut w = l.split_whitespace();
        let word = w.next()?;
        if !matches!(word, "BIT" | "SURVIVED" | "NOT-FALLEN" | "NOT-RUN") {
            return None;
        }
        let name = w.next()?;
        let k = plan.get(name)?;
        match word {
            "SURVIVED" => return Some(Stop::Survived(name.into())),
            // 頁面的基準忙起來會自己紅:整批不算、之後重跑,連著紅才由趟數擋下
            "NOT-RUN" if l.contains("reason=baseline") && k.cmd == ["page"] => return None,
            "NOT-RUN" if l.contains("reason=baseline") => {
                return Some(Stop::BaselineRed(name.into()))
            }
            "NOT-RUN" => {
                if !self.not_run.contains(&k.test) {
                    self.not_run.push(k.test.clone());
                }
                self.row += 1;
                // 頁面刀全是同一支測試,湊不到 3 支不同的,改看連續 10 把
                if self.not_run.len() >= 3 || (k.test == PAGE_TEST && self.row >= 10) {
                    return Some(Stop::ThreeNotRun(self.not_run.clone()));
                }
            }
            _ => {
                self.not_run.clear();
                self.row = 0;
            }
        }
        None
    }
}

/// 22:50 到 00:10(台北)不跑頁面批。一小批最多 10 分鐘,所以 22:40 起就不開新的。
pub fn page_wait(epoch: u64) -> Option<u64> {
    let t = (epoch + 8 * 3600) % 86400;
    let (from, to) = (22 * 3600 + 40 * 60, 10 * 60);
    if t >= from {
        Some(86400 - t + to)
    } else if t < to {
        Some(to - t)
    } else {
        None
    }
}

/// 兩份帳本逐把一樣嗎(結果和紅因)。
pub fn same(a: &[Row], b: &[Row]) -> Vec<String> {
    let m = |r: &[Row]| -> BTreeMap<String, (String, Vec<String>)> {
        r.iter()
            .map(|r| {
                let mut f = r.failed.clone();
                f.sort();
                (r.knife.clone(), (r.status.clone(), f))
            })
            .collect()
    };
    let (a, b) = (m(a), m(b));
    let keys: std::collections::BTreeSet<_> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .map(|k| format!("{k} {:?} | {:?}", a.get(k), b.get(k)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> BTreeMap<String, Knife> {
        read_plan(
            r#"{"knives":{
              "a":{"file":"apps/web/dist/ws.js","expect_fail":"the_page_is_checked_without_a_browser","cmd":["cargo","x"]},
              "b":{"file":"apps/web/dist/ws.js","expect_fail":"the_page_is_checked_without_a_browser","cmd":["cargo","y"]},
              "c":{"file":"crates/x.rs","expect_fail":"t1","cmd":["cargo","1"]},
              "d":{"file":"crates/x.rs","expect_fail":"t2","cmd":["cargo","2"]},
              "e":{"file":"crates/x.rs","expect_fail":"t3","cmd":["cargo","3"]}}}"#,
        )
        .unwrap()
    }
    fn row(k: &str, st: &str, base: f64, end: f64) -> Row {
        Row {
            knife: k.into(),
            status: st.into(),
            base,
            mutate: 5.0,
            end,
            failed: vec!["r".into()],
        }
    }

    fn no() -> BTreeSet<Vec<String>> {
        BTreeSet::new()
    }

    #[test]
    fn a_baseline_that_turns_red_takes_back_what_bit_since_the_last_green() {
        let p = plan();
        let red = reds(
            "BIT a secs=1\nNOT-RUN b reason=baseline(Red) rc=Some(1)\nNOT-RUN c secs=1 timeout\n",
            &p,
        );
        assert_eq!(red, BTreeSet::from([vec!["page".to_owned()]]));
        let r = [
            row("c", "BIT", 3.0, 10.0),
            row("a", "BIT", 4.0, 20.0),
            row("b", "SURVIVED", 0.0, 30.0),
        ];
        assert_eq!(void(&r, &p, None, &red), ["a"]);
        assert_eq!(since_green(&r, &p, &["cargo".into(), "1".into()]), ["c"]);
        assert!(since_green(&r, &p, &["cargo".into(), "2".into()]).is_empty());
    }

    #[test]
    fn a_mac_that_slept_makes_the_green_look_newer_than_it_was() {
        let cmd: BTreeMap<_, _> = [("a", "x"), ("b", "x"), ("c", "x"), ("d", "y")]
            .into_iter()
            .map(|(k, c)| (k.to_owned(), vec![c.to_owned()]))
            .collect();
        let bad = |ends: [f64; 4], from| {
            let base = [90.0, 0.0, 0.0, 80.0];
            let r: Vec<Row> = ["a", "b", "c", "d"]
                .iter()
                .zip(ends.iter().zip(base))
                .map(|(k, (e, b))| row(k, "BIT", b, *e))
                .collect();
            slept(&r, &cmd, from).into_iter().collect::<String>()
        };
        // 一把 5 秒;從 1000 開始
        assert_eq!(bad([1100.0, 1105.0, 1110.0, 1200.0], Some(1000.0)), "");
        assert_eq!(bad([4100.0, 4105.0, 4110.0, 4200.0], Some(1000.0)), "abc");
        assert_eq!(bad([1100.0, 4105.0, 4110.0, 4200.0], Some(1000.0)), "bc");
        assert_eq!(bad([1100.0, 1105.0, 1110.0, 4200.0], Some(1000.0)), "d");
        assert_eq!(bad([1100.0, 1105.0, 1110.0, 1200.0], None), "abc");
        // 只是準備久一點
        assert_eq!(bad([1300.0, 1305.0, 1310.0, 1400.0], Some(1000.0)), "");
        // 時鐘被往回調
        assert_eq!(bad([1100.0, 1105.0, 1110.0, 900.0], Some(1000.0)), "d");
    }

    #[test]
    fn a_page_that_is_only_slow_did_not_bite() {
        let p = plan();
        let f = |k: &str, w: &[&str]| {
            let mut r = row(k, "BIT", 0.0, 1.0);
            r.failed = w.iter().map(|s| (*s).to_owned()).collect();
            only_clock(&r, &p[k])
        };
        assert!(f("a", &["md_no_slow_line"]) && f("a", &[]));
        assert!(!f("a", &["md_no_slow_line", "word_gone"]) && !f("a", &["word_gone"]));
        assert!(!f("c", &["md_no_slow_line"]), "只管頁面刀");
    }

    #[test]
    fn what_the_single_runner_said() {
        let t = "INPUT x\nBIT ka secs=1.0 state=NEW_KNIFE failed=[\"md_no_slow_line\", \"b\"]\nSURVIVED kb secs=2.0 rc=Some(0) failed=[]\n  REASON x\n";
        let g = said(t);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].2, ["md_no_slow_line", "b"]);
        assert_eq!((g[1].0.as_str(), g[1].2.len()), ("SURVIVED", 0));
    }

    #[test]
    fn page_knives_share_one_command() {
        let p = plan();
        assert_eq!(p["a"].cmd, p["b"].cmd);
        assert_ne!(p["c"].cmd, p["d"].cmd);
    }

    #[test]
    fn a_bite_long_after_the_last_green_does_not_count() {
        let p = plan();
        let r = [row("a", "BIT", 4.0, 1000.0), row("b", "BIT", 0.0, 1595.0)];
        assert!(void(&r, &p, Some(true), &no()).is_empty());
        let r = [row("a", "BIT", 4.0, 1000.0), row("b", "BIT", 0.0, 1596.0)];
        assert_eq!(void(&r, &p, Some(true), &no()), ["b"]);
    }

    #[test]
    fn no_green_before_or_a_red_tail_counts_nothing() {
        let p = plan();
        assert_eq!(void(&[row("c", "BIT", 0.0, 10.0)], &p, None, &no()), ["c"]);
        // 別的指令的綠不能拿來用
        assert_eq!(
            void(
                &[row("c", "BIT", 3.0, 10.0), row("d", "BIT", 0.0, 20.0)],
                &p,
                None,
                &no()
            ),
            ["d"]
        );
        let r = [row("a", "BIT", 4.0, 1000.0), row("b", "BIT", 0.0, 1010.0)];
        assert_eq!(void(&r, &p, Some(false), &no()), ["a", "b"]);
    }

    #[test]
    fn stops_on_a_survivor_a_red_baseline_and_three_different_tests() {
        let p = plan();
        let mut l = Live::default();
        assert_eq!(l.line("BIT c secs=1.0 failed=[]", &p), None);
        assert_eq!(
            l.line("SURVIVED d secs=1.0", &p),
            Some(Stop::Survived("d".into()))
        );
        assert_eq!(
            l.line("NOT-RUN c reason=baseline(Red) rc=Some(1)", &p),
            Some(Stop::BaselineRed("c".into()))
        );
        for _ in 0..12 {
            assert_eq!(
                l.line("NOT-RUN a reason=baseline(Red) rc=Some(1)", &p),
                None
            );
        }
        let mut l = Live::default();
        assert_eq!(l.line("NOT-RUN c secs=1 timeout", &p), None);
        assert_eq!(l.line("NOT-RUN c secs=1 timeout", &p), None);
        assert_eq!(l.line("NOT-RUN d secs=1 timeout", &p), None);
        assert_eq!(l.line("BIT a secs=1", &p), None);
        assert_eq!(l.line("NOT-RUN e secs=1 timeout", &p), None);
        assert_eq!(l.line("NOT-RUN d secs=1 timeout", &p), None);
        assert!(matches!(
            l.line("NOT-RUN c secs=1 timeout", &p),
            Some(Stop::ThreeNotRun(_))
        ));
    }

    #[test]
    fn no_page_batch_starts_around_midnight() {
        let at = |h: u64, m: u64| ((h + 24 - 8) % 24) * 3600 + m * 60;
        assert_eq!(page_wait(at(22, 39)), None);
        assert_eq!(page_wait(at(22, 40)), Some(90 * 60));
        assert_eq!(page_wait(at(0, 9)), Some(60));
        assert_eq!(page_wait(at(0, 10)), None);
    }

    #[test]
    fn a_different_reason_is_a_difference() {
        let a = [row("a", "BIT", 4.0, 1.0)];
        let mut b = a.clone();
        assert!(same(&a, &b).is_empty());
        b[0].failed = vec!["other".into()];
        assert_eq!(same(&a, &b).len(), 1);
        assert_eq!(same(&a, &[]).len(), 1);
    }

    #[test]
    fn a_reused_row_or_a_broken_line_is_refused() {
        assert!(read_ledger(r#"{"knife":"a","status":"BIT","reused":true}"#).is_err());
        assert!(read_ledger("{\"knife\":\"a\"").is_err());
        assert_eq!(
            read_ledger(r#"{"knife":"\u4e2d\ud83d\ude00","status":"BIT"}"#).unwrap()[0].knife,
            "中😀"
        );
    }
}
