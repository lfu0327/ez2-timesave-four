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

/// 一趟幾把。每趟都從頭編一次,太少浪費;太多,中途停了丟得多。
const CHUNK: usize = 40;
/// 一把沒結果幾次就留給人看。
const TRIES: usize = 2;
/// 自己跑的刀檔:(檔, 幾把, 每把咬到會印的字, 全對時最後會印的字)
const SCRIPTS: [(&str, usize, &str, &str); 2] = [
    (
        "scripts/release/mainline-green-knives.sh",
        25,
        ": BITES (",
        "mainline-green knives: all bit",
    ),
    (
        "scripts/knives-errorcode.sh",
        4,
        "BITES",
        "knives-errorcode: 4/4 bite, E0 negative arm misses",
    ),
];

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
fn pick(all: &V, ids: &BTreeSet<String>) -> R<Vec<(String, V, Knife)>> {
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

fn spec(ks: &[&(String, V, Knife)]) -> String {
    let one = |(id, v, k): &(String, V, Knife)| {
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
        // 沒寫秒數就當作太久,不算
        let s = l
            .split_once(" secs=")
            .and_then(|x| x.1.split_whitespace().next()?.parse::<f64>().ok());
        secs += s.unwrap_or(rules::FRESH + 1.0);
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

impl Go {
    /// 一趟:跑、收尾、記帳。回 Some = 停的原因。
    fn one_rest(&self, ks: &[&(String, V, Knife)]) -> R<Option<String>> {
        let d = self.dir("rest")?;
        if let Some(w) = self.ready(&d)? {
            append(&d.join("closed"), "沒開跑\n")?;
            return Ok(Some(w));
        }
        let t0 = now();
        let f = d.join("spec.json");
        fs::write(&f, spec(ks)).map_err(|e| e.to_string())?;
        let plan: BTreeMap<String, Knife> = ks.iter().map(|k| (k.0.clone(), k.2.clone())).collect();
        self.say(&format!("開始 {}:{} 把", tail(&d), ks.len()));
        let mut live = Live::default();
        let mut look = |l: &str| match live.line(l, &plan) {
            Some(Stop::Survived(k)) => Some(format!("{k} 沒咬到")),
            Some(Stop::ThreeNotRun(t)) => Some(format!("連續太多把沒跑成:{}", t.join("、"))),
            Some(Stop::BaselineRed(_)) | None => None,
        };
        let (mut why, out) = self.knives(&d, &[f], true, &mut look)?;
        let ok = counted(&out[0].0, &plan);
        let bad = not_bitten(&d);
        let pn = tail(&d);
        let rc = self.hook("after", &d)?;
        let line = format!(
            "咬到而且算數 {} | 沒咬到或紅在別處 {} | 其餘(基準紅、沒跑成、離基準太久、沒有列){}",
            ok.len(),
            bad.len(),
            ks.len() - ok.len() - bad.len().min(ks.len() - ok.len())
        );
        self.receipt(&d, "引擎不排的刀", &line, why.as_deref(), rc, t0)?;
        let p: String = bad
            .iter()
            .map(|(k, w)| format!("{k}\trest\t{w}\t{pn}\n"))
            .collect();
        append(&self.p("parked.tsv"), &p)?;
        if rc == 0 {
            let v: String = ok.iter().map(|k| format!("{k}\trest\t\t{pn}\n")).collect();
            append(&self.p("valid.tsv"), &v)?;
            if why.is_none() {
                let t: String = ks
                    .iter()
                    .filter(|k| !ok.contains(&k.0))
                    .map(|k| format!("{}\t{pn}\n", k.0))
                    .collect();
                append(&self.p("tries.tsv"), &t)?;
            }
        } else {
            append(&self.p("not-counted.tsv"), &format!("{pn}\n"))?;
            why = Some(format!("{pn}:跑後的檢查沒過,這一趟不收"));
        }
        append(&d.join("closed"), &format!("{}\t引擎不排的\n", now() - t0))?;
        self.say(&format!("結束 {pn}:{line};{} 分", (now() - t0) / 60));
        if why.is_none() && !bad.is_empty() {
            why = Some(format!("{pn} 有沒咬到或紅在別處的,看 parked.tsv"));
        }
        Ok(why)
    }

    /// 自己跑的刀檔:在另外抓的一份乾淨原始碼裡跑,跑完把那份刪掉。
    fn one_script(&self, (path, n, bit, last): (&str, usize, &str, &str)) -> R<Option<String>> {
        let d = self.dir("script")?;
        if let Some(w) = self.ready(&d)? {
            append(&d.join("closed"), "沒開跑\n")?;
            return Ok(Some(w));
        }
        let t0 = now();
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
        let log = fs::File::create(d.join("run.out")).map_err(|e| e.to_string())?;
        let mut kid = crate::engine(&self.j, Path::new("bash"))
            .arg(path)
            .current_dir(&tree)
            .stdin(Stdio::null())
            .stdout(log.try_clone().map_err(|e| e.to_string())?)
            .stderr(log)
            .spawn()
            .map_err(|e| format!("bash 開不了:{e}"))?;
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
        let out = fs::read(d.join("run.out")).map_err(|e| e.to_string())?;
        let out = String::from_utf8_lossy(&out).into_owned();
        let bits = out.lines().filter(|l| l.contains(bit)).count();
        let good = st.success() && bits == n && out.lines().any(|l| l.trim() == last);
        crate::writable(&tree);
        fs::remove_dir_all(&tree).map_err(|e| format!("{}:{e}", tree.display()))?;
        let rc = self.hook("after", &d)?;
        let line = format!("{path}:要 {n} 把,咬到 {bits},結束碼 {:?}", st.code());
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
        if stop.is_none() && !good {
            return Ok(Some(format!("{path} 不是全部咬到,看 {}", tail(&d))));
        }
        Ok(stop)
    }

    fn all_rest(&self, ks: &[(String, V, Knife)]) -> R<i32> {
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
            bad |= !p.is_empty();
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
            return self.halt("上次斷掉的那一趟有沒咬到或紅在別處的,看 parked.tsv");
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
            let (ok, parked) = (valid(&self.j.out)?, first(&self.p("parked.tsv"))?);
            let mut tries: BTreeMap<String, usize> = BTreeMap::new();
            for r in table(&self.p("tries.tsv"))? {
                *tries.entry(r[0].clone()).or_default() += 1;
            }
            let left: Vec<_> = ks
                .iter()
                .filter(|k| !ok.contains(&k.0) && !parked.contains(&k.0))
                .collect();
            let n = |k: &&&(String, V, Knife)| tries.get(&k.0).copied().unwrap_or(0);
            // 兩次都沒結果的,留給人看,不一直重跑
            let give_up: Vec<_> = left.iter().filter(|k| n(k) >= TRIES).collect();
            if !give_up.is_empty() {
                let t: String = give_up
                    .iter()
                    .map(|k| format!("{}\trest\t{TRIES} 次都沒結果\t-\n", k.0))
                    .collect();
                append(&self.p("parked.tsv"), &t)?;
                continue;
            }
            // 沒試過的先跑
            let least = left.iter().map(|k| n(&k)).min();
            let next: Vec<_> = left
                .iter()
                .filter(|k| Some(n(k)) == least)
                .take(CHUNK)
                .copied()
                .collect();
            let why = if !next.is_empty() {
                self.one_rest(&next)?
            } else if let Some(s) = SCRIPTS
                .iter()
                .find(|s| !first(&self.p("scripts.tsv")).is_ok_and(|d| d.contains(s.0)))
            {
                self.one_script(*s)?
            } else {
                break;
            };
            if let Some(w) = why {
                return self.halt(&w);
            }
        }
        let miss = ks.len() - valid(&self.j.out)?.len();
        let bad = table(&self.p("scripts.tsv"))?
            .iter()
            .filter(|r| r.get(1).is_none_or(|x| x != "過"))
            .count();
        self.say(&format!(
            "引擎不排的跑完:{} 把,還不能算 {miss};自己跑的刀檔 {} 支,沒過 {bad}",
            ks.len(),
            SCRIPTS.len()
        ));
        Ok(i32::from(miss > 0 || bad > 0))
    }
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
    let ids: BTreeSet<String> = text
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, w)| w.starts_with("aib-knife"))
        .map(|(k, _)| k.to_owned())
        .collect();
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
    let ks = pick(&all, &ids)?;
    let g = Go {
        knife,
        controls: abs(need("--controls")?)?,
        hook: abs(need("--hook")?)?,
        j,
        order: Order::default(),
        lane: 1,
        f01: "這一輪不看這個".into(),
        plan: V::Null,
    };
    g.say(&format!("引擎不排的刀開始:{} 把", ks.len()));
    let r = g.all_rest(&ks);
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
        // 那個指令的基準紅過,全部不算
        let red = "NOT-RUN d reason=baseline(Red) rc=Some(1)\n";
        assert_eq!(c(&(b("a", "1.0") + &b("c", "1.0") + red)), "a");
        assert_eq!(
            c("SURVIVED a secs=1.0 failed=[]\nNOT-FALLEN b secs=1.0\n"),
            ""
        );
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
