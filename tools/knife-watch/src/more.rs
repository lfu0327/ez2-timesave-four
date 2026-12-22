//! 大跑跑完以後還要補跑哪些,列成 `rest` 讀得懂的名單。只讀帳,不跑刀。
//!
//!   knife-watch more --order 大跑的單子.tsv --plan 全部的計畫.json --out 補跑.tsv 各台的run夾… 789把的run夾
//!
//! 兩種:(1) 還沒有結果的(放開過的批、停在半路的);
//! (2) 只咬到一次、而那個指令的基準曾經紅過的,再跑一次:那支測試可能會自己紅。
//! 頁面刀不能用 `rest` 跑,只數出來。要人看的(沒咬到、紅在別處、跑完一趟還是沒跑成)不列:那不是補跑。
use crate::cut::{page_batch, Order};
use crate::go::{first, subs, tail, valid};
use crate::json::{parse, V};
use crate::rules::{at_night, read_plan, Knife};
use crate::{read, R};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// 每把刀的指令,和基準曾經紅過的指令。
#[derive(Default)]
pub struct Reds {
    pub cmd: BTreeMap<String, Vec<String>>,
    pub red: BTreeSet<Vec<String>>,
    /// 印過基準紅、卻不知道是哪個指令的
    pub lost: BTreeSet<String>,
}
impl Reds {
    pub fn new(plan: Option<&BTreeMap<String, Knife>>) -> Self {
        let cmd = plan
            .into_iter()
            .flatten()
            .map(|(k, v)| (k.clone(), v.cmd.clone()))
            .collect();
        Reds {
            cmd,
            ..Reds::default()
        }
    }
    /// 讀一個 run 夾裡每一趟印的字。對照刀和先試的不算。
    pub fn read(&mut self, d: &Path) -> R<()> {
        for p in subs(&d.join("passes")) {
            if tail(&p).contains("control") || tail(&p).contains("probe") {
                continue;
            }
            // rest 的趟自己帶著刀的內容
            if let Ok(t) = read(&p.join("spec.json")) {
                if let V::Arr(ks) = parse(&t)?.get("knives") {
                    for k in ks {
                        if let Some(n) = k.get("name").str() {
                            self.cmd.insert(n.to_owned(), k.get("cmd").strs());
                        }
                    }
                }
            }
            let mut out = vec![p.join("run.out")];
            out.extend(subs(&p).iter().map(|b| b.join("run.out")));
            for f in out.iter().filter(|f| f.exists()) {
                let t = fs::read(f).map_err(|e| format!("{}:{e}", f.display()))?;
                for l in String::from_utf8_lossy(&t).lines() {
                    let mut w = l.split_whitespace();
                    if let (Some("NOT-RUN"), Some(k), true) =
                        (w.next(), w.next(), l.contains("reason=baseline"))
                    {
                        match self.cmd.get(k) {
                            Some(c) => _ = self.red.insert(c.clone()),
                            None => _ = self.lost.insert(k.to_owned()),
                        }
                    }
                }
            }
        }
        Ok(())
    }
    /// 這把的指令紅過嗎。頁面的分開:它有批尾那次基準,忙時也會自己紅,不用 `rest` 補。
    pub fn once_red(&self, k: &str) -> bool {
        self.cmd
            .get(k)
            .is_some_and(|c| self.red.contains(c) && !at_night(c))
    }
    pub fn page_red(&self, k: &str) -> bool {
        self.cmd
            .get(k)
            .is_some_and(|c| self.red.contains(c) && at_night(c))
    }
}

pub fn more(a: &[String]) -> R<i32> {
    let mut o: BTreeMap<&str, &str> = BTreeMap::new();
    let (mut dirs, mut i) = (Vec::new(), 0);
    while i < a.len() {
        if ["--order", "--plan", "--out"].contains(&a[i].as_str()) {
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
    let (mut parked, mut also) = (BTreeSet::new(), BTreeSet::new());
    let mut red = Reds::new(Some(&plan));
    for d in &dirs {
        if !d.join("same.txt").exists() {
            return Err(format!("{} 不是大跑的 run 夾", d.display()));
        }
        for k in valid(d)? {
            *ok.entry(k).or_default() += 1;
        }
        parked.extend(first(&d.join("parked.tsv"))?);
        parked.extend(crate::rest::seen_bad(d).0);
        if read(&d.join("same.txt"))?.lines().nth(3) == Some("rest") {
            also.extend(crate::rest::mine(&read(&d.join("order.tsv"))?));
        }
        red.read(d)?;
    }
    if !red.lost.is_empty() {
        return Err(format!(
            "這幾把印過基準紅,計畫裡卻沒有:{}",
            red.lost.into_iter().collect::<Vec<_>>().join(" ")
        ));
    }
    if also.is_empty() {
        println!("注意:沒有給 789 把那支的夾,它那邊的基準紅過沒有看");
    }
    let (t, n) = pick(&order, &also, &ok, &parked, &red);
    let out = need("--out")?;
    if out.exists() {
        return Err(format!("{} 已經有,不蓋", out.display()));
    }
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
    for c in &red.red {
        println!("基準紅過\t{}", c.join(" "));
    }
    Ok(0)
}

/// `also`:789 把那支(和之前的補跑)名單上的。
fn pick(
    order: &Order,
    also: &BTreeSet<String>,
    ok: &BTreeMap<String, usize>,
    parked: &BTreeSet<String>,
    red: &Reds,
) -> (String, [usize; 4]) {
    let (mut t, mut n) = (String::new(), [0; 4]);
    let mut seen = BTreeSet::new();
    let big = order
        .batches
        .iter()
        .flat_map(|(b, ks)| ks.iter().map(move |k| (page_batch(b), k)));
    for (page, k) in big.chain(also.iter().map(|k| (false, k))) {
        if parked.contains(k) || !seen.insert(k) {
            continue;
        }
        let page = page || red.cmd.get(k).is_some_and(|c| at_night(c));
        let i = match ok.get(k) {
            None => 0,
            Some(1) if red.once_red(k) || red.page_red(k) => 1,
            Some(_) => continue,
        };
        if page {
            n[i + 2] += 1;
        } else {
            n[i] += 1;
            t += &format!("{k}\taib-knife--spec\n");
        }
    }
    (t, n)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        ]
        .into_iter()
        .map(|(n, c)| (n.to_owned(), k(c)))
        .collect();
        let set = |s: &str| -> BTreeSet<String> { s.split(' ').map(str::to_owned).collect() };
        let o = Order::read("F-01\ta\nF-01\tb\nG-01\tc\nG-01\td\nG-01\te\nP-001\tp\n").unwrap();
        let mut red = Reds::new(Some(&plan));
        red.red.insert(vec!["x".into()]);
        let ok = [("a", 1), ("c", 1), ("e", 2), ("r", 1)]
            .into_iter()
            .map(|(k, n)| (k.to_owned(), n))
            .collect();
        // a、r 只咬到一次而且紅過;b 要人看;c 沒紅過;d 還沒有;e 已經咬到兩次;p 頁面還沒有
        let r = pick(&o, &set("r"), &ok, &set("b"), &red);
        let l = |k: &str| format!("{k}\taib-knife--spec\n");
        assert_eq!(r.0, l("a") + &l("d") + &l("r"));
        assert_eq!(r.1, [1, 2, 1, 0]);
    }
}
