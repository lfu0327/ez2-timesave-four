//! 大跑跑完以後還要補跑哪些,列成 `rest` 讀得懂的名單。只讀帳,不跑刀。
//!
//!   knife-watch more --order 大跑的單子.tsv --plan 全部的計畫.json --out 補跑.tsv 各台的run夾…
//!
//! 兩種:(1) 還沒有結果的(放開過的批、一直沒跑成的);
//! (2) 已經咬到、但那個指令的基準曾經紅過的,再跑一次:那支測試可能會自己紅。
//! 頁面刀不能用 `rest` 跑,只數出來。沒咬到過的不列:那要人看,不是補跑。
use crate::cut::{page_batch, Order};
use crate::go::{first, subs, valid};
use crate::rules::{self, at_night, read_plan, Knife};
use crate::{read, R};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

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
    let (mut ok, mut parked, mut red) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for d in &dirs {
        if !d.join("same.txt").exists() {
            return Err(format!("{} 不是大跑的 run 夾", d.display()));
        }
        ok.extend(valid(d)?);
        parked.extend(first(&d.join("parked.tsv"))?);
        parked.extend(crate::rest::seen_bad(d).0);
        for p in subs(&d.join("passes")) {
            let mut fs_ = vec![p.join("run.out")];
            fs_.extend(subs(&p).iter().map(|b| b.join("run.out")));
            for f in fs_.iter().filter(|f| f.exists()) {
                let t = fs::read(f).map_err(|e| format!("{}:{e}", f.display()))?;
                red.extend(rules::reds(&String::from_utf8_lossy(&t), &plan));
            }
        }
    }
    let (t, n) = pick(&order, &plan, &ok, &parked, &red)?;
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
    for c in &red {
        println!("基準紅過\t{}", c.join(" "));
    }
    Ok(0)
}

fn pick(
    order: &Order,
    plan: &BTreeMap<String, Knife>,
    ok: &BTreeSet<String>,
    parked: &BTreeSet<String>,
    red: &BTreeSet<Vec<String>>,
) -> R<(String, [usize; 4])> {
    let (mut t, mut n) = (String::new(), [0; 4]);
    for (b, ks) in &order.batches {
        for k in ks.iter().filter(|k| !parked.contains(*k)) {
            let p = plan.get(k).ok_or(format!("計畫裡沒有 {k}"))?;
            let i = match (ok.contains(k), red.contains(&p.cmd)) {
                (false, _) => 0,
                (true, true) => 1,
                (true, false) => continue,
            };
            if page_batch(b) || at_night(&p.cmd) {
                n[i + 2] += 1;
            } else {
                n[i] += 1;
                t += &format!("{k}\taib-knife--spec\n");
            }
        }
    }
    Ok((t, n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_run_again_is_the_unfinished_and_the_bites_of_a_once_red_test() {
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
        ]
        .into_iter()
        .map(|(n, c)| (n.to_owned(), k(c)))
        .collect();
        let set = |s: &str| -> BTreeSet<String> { s.split(' ').map(str::to_owned).collect() };
        let o = Order::read("F-01\ta\nF-01\tb\nG-01\tc\nG-01\td\nG-01\te\nP-001\tp\n").unwrap();
        // a 算數而且那個指令紅過;b 沒咬到過;c 算數沒紅過;d 還沒有;p 頁面還沒有
        let r = pick(
            &o,
            &plan,
            &set("a c e"),
            &set("b"),
            &BTreeSet::from([vec!["x".to_owned()]]),
        )
        .unwrap();
        assert_eq!(
            r.0,
            "a\taib-knife--spec\nd\taib-knife--spec\ne\taib-knife--spec\n"
        );
        assert_eq!(r.1, [1, 2, 1, 0]);
    }
}
