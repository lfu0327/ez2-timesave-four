//! The one JSON the results page is drawn from (step 6 of the order; the form is
//! `timesave-page.schema.json`, the places on the page are P01–P156).
//!
//! It only reads. How a round ended, whether it held still and how often a guess was right are what
//! [`crate::ledger::history`] says, the same as `show`: **nothing of it is worked out a second time
//! here**. Beside that this reads the few rows `history` passes over: what the plugins were heard to
//! say, what they would save, and when an item began.
//!
//! What is not known is `null`, never 0. **Nothing is left out before step 5, so nothing here says
//! "saved"**: no day has a number, and what would be saved stands in words beside the plugin.
//! Times are milliseconds; the page writes them in the clock of whoever looks.

use crate::ask::{GRADE, HOSTS, PLUGINS, PRECHECK, SHADOW};
use crate::item::State;
use crate::ledger::{history, History, Past, Round};
use crate::trust::Shown;
use crate::words::{say, say_with, Lang, LANGS};
use aib_ledger::envelope::parse_rfc3339_ms;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// `(word, [English, 繁體中文, 日本語, 한국어])`, as in [`crate::words`]. They belong there; they
/// stand here so that this file can be added without a change in another one.
const LINES: &[(&str, [&str; 4])] = &[
    ("here", ["this computer", "這台", "この機械", "이 컴퓨터"]),
    (
        "checks",
        ["Everyday checks", "平常檢查", "普段のチェック", "평소 검사"],
    ),
    ("knives", ["Knives", "刀", "ナイフ", "나이프"]),
    (
        "at-work",
        [
            "running: {} of {} done",
            "正在跑，做完 {} 項，共 {} 項",
            "実行中：{} 件完了、全 {} 件",
            "실행 중: {}개 완료, 전체 {}개",
        ],
    ),
    (
        "at-work-knife",
        [
            "running: {} of {} done",
            "正在跑，做完 {} 把，共 {} 把",
            "実行中：{} 件完了、全 {} 件",
            "실행 중: {}개 완료, 전체 {}개",
        ],
    ),
    (
        "held",
        [
            "stopped after {}, {} did not run",
            "停在第 {} 項，還有 {} 項沒跑",
            "{} 件目で停止、残り {} 件は未実行",
            "{}번째에서 멈춤, {}개는 실행 안 됨",
        ],
    ),
    (
        "held-knife",
        [
            "stopped after {}, {} did not run",
            "停在第 {} 把，還有 {} 把沒跑",
            "{} 件目で停止、残り {} 件は未実行",
            "{}번째에서 멈춤, {}개는 실행 안 됨",
        ],
    ),
    ("done", ["finished", "跑完", "終了", "끝남"]),
    (
        "lost",
        [
            "finished, but how {} of them ended cannot be read",
            "跑完，但有 {} 項的結果讀不出來",
            "終了。ただし {} 件の結果を読めない",
            "끝남. 다만 {}개의 결과를 읽을 수 없음",
        ],
    ),
    (
        "not-begun",
        ["not begun", "還沒開始", "未開始", "시작 안 함"],
    ),
    (
        "broke-off",
        [
            "it did not get to its end",
            "沒有跑到最後",
            "最後まで進まなかった",
            "끝까지 가지 못함",
        ],
    ),
    (
        "no-proof",
        [
            "all passed; no proof for going live",
            "這次都過了，但不能當作上線前的證明",
            "すべて合格。ただし公開してよい証明にはならない",
            "모두 통과. 배포해도 된다는 증명은 아님",
        ],
    ),
    (
        "newest-unread",
        [
            "the record of the newest round cannot be read",
            "最新一輪的紀錄讀不出來",
            "最新の回の記録を読めない",
            "최신 회차 기록을 읽을 수 없음",
        ],
    ),
    (
        "it-moved",
        [
            "files changed while it ran: it does not count",
            "跑的時候檔案變了，不算數",
            "実行中にファイルが変わったため無効",
            "실행 중 파일이 바뀌어 무효",
        ],
    ),
    (
        "move-unknown",
        [
            "whether files changed while it ran is not known: it does not count",
            "看不出跑的時候檔案有沒有變，不算數",
            "実行中にファイルが変わったか不明のため無効",
            "실행 중 파일이 바뀌었는지 알 수 없어 무효",
        ],
    ),
    (
        "since-unknown",
        [
            "whether files changed since is not known",
            "看不出後來檔案有沒有改",
            "その後ファイルが変わったか不明",
            "그 뒤 파일이 바뀌었는지 알 수 없음",
        ],
    ),
    (
        "between",
        [
            "a round is about to begin or to end",
            "有一輪正要開始或收尾",
            "回の開始前か終了処理中",
            "회차가 시작되거나 끝나는 중",
        ],
    ),
    (
        "since",
        [
            "files changed since",
            "跑完後檔案又改了",
            "その後ファイルが変わった",
            "그 뒤 파일이 바뀜",
        ],
    ),
    (
        "rows-bad",
        [
            "{} lines of the record cannot be read",
            "紀錄有 {} 行讀不出來",
            "記録の {} 行を読めない",
            "기록 {}줄을 읽을 수 없음",
        ],
    ),
    (
        "would-secs",
        [
            "would save {} s",
            "照做會省 {} 秒",
            "そのとおりにすれば {} 秒の節約",
            "그대로 하면 {}초 절약",
        ],
    ),
    (
        "would-mins",
        [
            "would save {} min",
            "照做會省 {} 分",
            "そのとおりにすれば {} 分の節約",
            "그대로 하면 {}분 절약",
        ],
    ),
    ("secs", ["{} s", "{} 秒", "{} 秒", "{}초"]),
    ("mins", ["{} min", "{} 分", "{} 分", "{}분"]),
    (
        "spot",
        [
            "{}: {} line {}",
            "{}：{} 第 {} 行",
            "{}：{} {} 行目",
            "{}: {} {}번째 줄",
        ],
    ),
    ("spot-file", ["{}: {}", "{}：{}", "{}：{}", "{}: {}"]),
    (
        "told",
        [
            "Said first: {}",
            "提醒：{}",
            "事前に指摘：{}",
            "미리 알림: {}",
        ],
    ),
    (
        "not-told",
        [
            "Did not run: {}",
            "沒跑成：{}",
            "実行できず：{}",
            "실행 못 함: {}",
        ],
    ),
    (
        "told-right",
        [
            "it did not run",
            "真的沒跑成",
            "実際に実行できなかった",
            "실제로 실행 못 함",
        ],
    ),
    (
        "told-wrong",
        [
            "it passed: this was said wrongly",
            "它過了，這次說錯",
            "合格した：指摘は誤り",
            "통과함: 잘못 알림",
        ],
    ),
    (
        "only-told",
        [
            "this version only says so; it ran all the same",
            "這一版只提醒，照樣跑",
            "この版は知らせるだけで、実行はした",
            "이 버전은 알리기만 하고 그대로 실행함",
        ],
    ),
    (
        "said-nothing",
        [
            "nothing was said before it began",
            "開跑前沒有先說",
            "開始前に指摘はなかった",
            "시작 전에 알리지 않음",
        ],
    ),
];

fn text(lang: Lang, word: &str, with: &[&str]) -> String {
    let n = LANGS.iter().position(|l| *l == lang).unwrap_or(0);
    let line = LINES.iter().find(|(w, _)| *w == word);
    // each piece at its own place: a name of the project's may have "{}" in it
    let mut parts = line.map_or(word, |(_, t)| t[n]).split("{}");
    let mut out = parts.next().unwrap_or("").to_owned();
    let mut with = with.iter();
    for p in parts {
        out.push_str(with.next().unwrap_or(&""));
        out.push_str(p);
    }
    out
}

/// A row may be this far ahead of the clock, as in the ledger.
const AHEAD_MS: i64 = 5 * 60 * 1000;
/// So many items are sent for the list of what each took, the newest rounds first.
const ITEMS: usize = 5000;
/// Below this it would be shown as 0.
const LEAST: f64 = 0.05;
/// What ② looks at: a program, a path, a text that is to be there once. Any other reason for which
/// something did not run (it hung, it was stopped, it found no test) is none that it passed over.
const COULD_TELL: [&str; 4] = ["tool-not-installed", "not-started", "anchor", "not-here"];

/// What [`history`] does not keep of an item.
#[derive(Debug, Clone, Default)]
struct More {
    label: String,
    began: i64,
    at: i64,
    secs: Option<f64>,
    ended: bool,
    /// ③ said that it need not run.
    same: bool,
    /// ② said what it lacks: `program x`, `path x`, `text-once x`.
    lacks: Option<String>,
    /// ② and ③ were heard when this row was written: a round may be gone on with after one of them
    /// came or went.
    heard: [bool; 2],
}

/// What [`history`] does not keep of a round.
#[derive(Debug, Clone, Default)]
struct Extra {
    at: i64,
    last: i64,
    /// Since when it was last at work: it may have been gone on with days later.
    from: i64,
    heard: BTreeMap<String, String>,
    /// None: this row was never written.
    saved: Option<Saved>,
    /// What ③ would have saved: held against the project's own commands, and against all files run.
    instead: Option<f64>,
    items: BTreeMap<String, More>,
}

#[derive(Debug, Clone, Default)]
struct Saved {
    not_counted: bool,
    /// What it would save, and what it cost to ask it.
    saves: BTreeMap<String, (f64, f64)>,
}

impl Extra {
    fn taken(&self, plugin: &str) -> bool {
        self.heard.get(plugin).is_some_and(|w| w == "taken")
    }

    fn row(&mut self, o: &Map<String, Value>, at: i64) {
        let word = |k: &str| o.get(k).and_then(Value::as_str).map(str::to_owned);
        let ev = o.get("ev").and_then(Value::as_str).unwrap_or_default();
        self.last = self.last.max(at);
        match ev {
            "open" => (self.at, self.from) = (at, at),
            "go-on" => {
                self.from = at;
                // what it was at when it broke off begins anew
                for i in self.items.values_mut().filter(|i| !i.ended) {
                    i.began = 0;
                }
            }
            "asked" => {
                for p in o
                    .get("plugins")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    let s = |n: usize| p.get(n).and_then(Value::as_str).map(str::to_owned);
                    self.heard.extend(s(0).zip(s(1)));
                }
            }
            "saved" => {
                let all = o.get("plugins").and_then(Value::as_array);
                let one = |p: &Value| {
                    let name = p.get("name")?.as_str()?.to_owned();
                    let cost = p.get("cost")?.as_f64()?;
                    Some((name, (p.get("saves")?.as_f64()?, cost)))
                };
                self.saved = Some(Saved {
                    not_counted: o.get("not_counted").is_some_and(|w| !w.is_null()),
                    saves: all.into_iter().flatten().filter_map(one).collect(),
                });
            }
            "instead" => {
                let n = |k: &str| o.get(k).and_then(Value::as_f64);
                // that the files stand in the place of the command is no merit of ③
                let of = |rest: f64| Some((n("own")? - rest).min(n("files")? - rest));
                self.instead = n("rest").and_then(of);
            }
            "state" => {
                let Some((id, state)) = word("id").zip(word("state").and_then(|w| State::of(&w)))
                else {
                    return;
                };
                let heard = [PRECHECK, SHADOW].map(|p| self.taken(p));
                let i = self.items.entry(id).or_default();
                i.heard = heard;
                let secs = real(o.get("seconds").and_then(Value::as_f64));
                if matches!(state, State::Base | State::Run) {
                    if i.ended || i.began == 0 {
                        i.began = at;
                    }
                } else if state.ended() && (i.began == 0 || i.ended) {
                    i.began = at - secs.map_or(0, ms);
                }
                i.ended = state.ended();
                i.label = word("label").unwrap_or_default();
                (i.at, i.secs) = (at, secs);
                i.began = i.began.min(at);
                i.same = o.get("would_same").and_then(Value::as_bool) == Some(true);
                i.lacks = word("would_not_run");
            }
            _ => {}
        }
    }
}

/// A time that can have been: not below 0, and not more than thirty years.
fn real(secs: Option<f64>) -> Option<f64> {
    secs.filter(|s| (0.0..1e9).contains(s))
}

fn ms(secs: f64) -> i64 {
    // it was checked to be small and not below 0
    #[allow(clippy::cast_possible_truncation)]
    let ms = (secs * 1000.0).round() as i64;
    ms
}

/// The rows of every kept round, the oldest first, by the name of the round. A row that does not
/// read is passed over here: `history` counts it.
fn extras(dir: &Path, now: i64) -> BTreeMap<String, Extra> {
    let files = std::fs::read_dir(dir.join("rounds"));
    let mut all = BTreeMap::new();
    for p in files.into_iter().flatten().flatten().map(|f| f.path()) {
        let name = p.file_name().and_then(|n| n.to_str());
        let Some(name) = name.and_then(|n| n.strip_suffix(".jsonl")) else {
            continue;
        };
        let ours = |(ms, pid): (&str, &str)| {
            let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
            ms.len() == 15 && digits(ms) && digits(pid)
        };
        if !name.split_once('-').is_some_and(ours) {
            continue;
        }
        let mut x = Extra::default();
        for line in std::fs::read(&p).unwrap_or_default().split(|b| *b == b'\n') {
            let row = std::str::from_utf8(line).ok();
            let row = row.and_then(|l| aib_plugin::strict_json(l).ok());
            let Some(o) = row.as_ref().and_then(Value::as_object) else {
                continue;
            };
            let at = o
                .get("at")
                .and_then(Value::as_str)
                .and_then(parse_rfc3339_ms);
            if let Some(at) = at.filter(|t| *t <= now + AHEAD_MS) {
                x.row(o, at);
            }
        }
        all.insert(name.to_owned(), x);
    }
    all
}

/// Does a round run? As `ledger::running`, but without its wait: that one leaves a thread behind
/// until the round ends, and a page may ask again and again.
fn at_work(dir: &Path) -> bool {
    let Ok(f) = std::fs::File::open(dir.join("round.lock")) else {
        return false;
    };
    // shared: two that ask at once are not to take each other for a round
    match f.try_lock_shared() {
        Err(std::fs::TryLockError::WouldBlock) => true,
        Ok(()) => {
            // on Windows a file that is only closed may keep it a moment longer
            let _ = f.unlock();
            false
        }
        Err(std::fs::TryLockError::Error(_)) => false,
    }
}

/// The record of the checks, or of the knives.
struct Side {
    knives: bool,
    kept: History,
    more: BTreeMap<String, Extra>,
    running: bool,
    /// The project is not as it was when the newest round was last at work. None: not known.
    changed: Option<bool>,
}

/// The newest round of a side, with both of what is known of it.
struct Newest<'a> {
    knives: bool,
    round: &'a Round,
    more: &'a Extra,
    /// Those that ended, in the order in which they did.
    ended: Vec<(&'a Past, More)>,
}

impl Side {
    /// It ended in this round. `history` takes what a round was at for broken off, also while the
    /// round still runs.
    fn over(&self, p: &Past) -> bool {
        let at_it = p.state == State::NoRun && p.why.as_deref() == Some("interrupted");
        // and of a round that was closed: the row of its end does not read
        let shut = self.kept.newest.as_ref().is_some_and(|r| r.closed);
        !((self.running || shut) && at_it)
    }

    fn read(dir: &Path, knives: bool, now: i64, same: &dyn Fn(&Round) -> Option<bool>) -> Side {
        // looked at before and after: it may end or begin while its rows are read
        let was = at_work(dir);
        let kept = history(dir, now);
        let running = at_work(dir) || was;
        let changed = |r: &Round| {
            if r.head.of_commit || running {
                Some(false)
            } else {
                same(r).map(|s| !s)
            }
        };
        Side {
            knives,
            changed: kept.newest.as_ref().map_or(Some(false), changed),
            more: extras(dir, now),
            kept,
            running,
        }
    }

    /// When its newest round was last at work, whether or not that can be read.
    fn last(&self, now: i64) -> Option<i64> {
        let (name, x) = self.more.last_key_value()?;
        let of_name = || name.split_once('-')?.0.parse().ok();
        let last = (x.last > 0).then_some(x.last).or_else(of_name);
        // a clock that was wrong once is not to hide what came after
        last.filter(|t| *t <= now + AHEAD_MS)
    }

    fn newest(&self) -> Option<Newest<'_>> {
        let round = self.kept.newest.as_ref()?;
        let more = self.more.get(&round.name)?;
        let with = |(id, p): (&String, _)| (p, more.items.get(id).cloned().unwrap_or_default());
        let mut ended: Vec<(&Past, More)> = round.items.iter().map(with).collect();
        ended.retain(|(p, _)| self.over(p));
        ended.sort_by_key(|(p, m)| (p.at_ms, m.began));
        Some(Newest {
            knives: self.knives,
            round,
            more,
            ended,
        })
    }

    /// The card "this round now", one line for each side.
    fn now(&self, l: Lang) -> Option<Value> {
        let name = text(l, if self.knives { "knives" } else { "checks" }, &[]);
        let here = text(l, "here", &[]);
        let bad = self.kept.bad_rows;
        let rows_bad = (bad > 0).then(|| text(l, "rows-bad", &[&bad.to_string()]));
        // it holds the lock, and the newest round is over or its file still empty: the one before is
        // not the one that runs
        if self.running && self.kept.newest.as_ref().is_none_or(|r| r.closed) {
            return Some(
                json!({"name": name, "host": here, "state": text(l, "between", &[]),
                "running": true, "done": null, "total": null, "ok": null, "look": null}),
            );
        }
        let Some(r) = &self.kept.newest else {
            // there is a record and it says nothing: an older round is not put in its place
            return rows_bad.map(|bad| {
                let state = [text(l, "newest-unread", &[]), bad].join(comma(l));
                json!({"name": name, "host": here, "state": state, "running": self.running,
                    "done": null, "total": null, "ok": null, "look": null})
            });
        };
        let over = || r.items.values().filter(|p| self.over(p));
        let count = |is: &dyn Fn(State) -> bool| over().filter(|p| is(p.state)).count();
        let (done, total) = (over().count(), r.head.count);
        let left = total.saturating_sub(done);
        let ok = count(&|s| matches!(s, State::Bit | State::Reused));
        let look = count(&|s| s.red() || s == State::Unsure);
        let unit = |w: &str| {
            if self.knives {
                format!("{w}-knife")
            } else {
                w.to_owned()
            }
        };
        let of = |a: usize, b: usize| [a.to_string(), b.to_string()];
        let filled = |w: &str, n: [String; 2]| text(l, &unit(w), &[&n[0], &n[1]]);
        let mut state = vec![if self.running {
            filled("at-work", of(done, total))
        } else if r.closed && left > 0 {
            // it did get there: their rows do not read
            text(l, "lost", &[&left.to_string()])
        } else if done == 0 {
            text(l, "not-begun", &[])
        } else if left > 0 {
            filled("held", of(done, left))
        } else if !r.closed {
            text(l, "broke-off", &[])
        } else {
            text(l, "done", &[])
        }];
        let moved = !r.head.of_commit && r.moved();
        if moved {
            // between two looks one of which could not be taken, nobody saw a change
            let seen = |m: &[Option<_>]| matches!(m, [Some(a), Some(b)] if source(a) != source(b));
            let seen = r.marks.windows(2).any(seen);
            state.push(text(l, if seen { "it-moved" } else { "move-unknown" }, &[]));
        }
        match self.changed {
            Some(false) => {}
            Some(true) => state.push(text(l, "since", &[])),
            None => state.push(text(l, "since-unknown", &[])),
        }
        // a row that does not read may have been a red one
        let look = (r.holes == 0).then_some(look);
        let all = r.closed && !self.running && total > 0 && ok == total;
        if all && !moved {
            state.push(text(l, "no-proof", &[]));
        }
        state.extend(rows_bad);
        Some(
            json!({"name": name, "host": here, "state": state.join(comma(l)),
            "running": self.running, "done": done, "total": total, "ok": ok, "look": look}),
        )
    }
}

fn source(m: &crate::tree::Mark) -> &str {
    &m.source
}

/// What stands between two sentences on one line.
fn comma(l: Lang) -> &'static str {
    match l {
        Lang::ZhTw => "；",
        Lang::Ja => "、",
        Lang::En | Lang::Ko => "; ",
    }
}

/// `0.3 s`, `1.5 min`, `12 min`; never more than it was.
fn span(l: Lang, secs: f64, words: [&str; 2]) -> String {
    let short = |n: f64| {
        let n = format!("{:.1}", (n * 10.0 + 1e-6).floor() / 10.0);
        n.strip_suffix(".0").map(str::to_owned).unwrap_or(n)
    };
    match secs {
        s if s < 60.0 => text(l, words[0], &[&short(s)]),
        s if s < 600.0 => text(l, words[1], &[&short(s / 60.0)]),
        s => text(l, words[1], &[&format!("{:.0}", (s / 60.0).floor())]),
    }
}

fn took(l: Lang, secs: f64) -> String {
    span(l, secs, ["secs", "mins"])
}

/// How long at least one of them was at it: two at a time are not twice as long.
fn covered(mut spans: Vec<(i64, i64)>) -> i64 {
    spans.sort_unstable();
    let (mut sum, mut until) = (0, i64::MIN);
    for (from, to) in spans {
        sum += (to - from.max(until)).max(0);
        until = until.max(to);
    }
    sum
}

/// What was wrong with it, and where; None = nothing.
fn result(l: Lang, p: &Past, knives: bool) -> Option<String> {
    let word = match p.state {
        State::Bit | State::Reused => return None,
        State::Miss if knives => say(l, "knife-miss"),
        State::NoRun => p.why.as_deref().map_or(say(l, "norun"), |w| say(l, w)),
        s => say(l, s.word()),
    };
    Some(match p.spots.first() {
        Some(s) if s.line > 0 => text(l, "spot", &[word, &s.file, &s.line.to_string()]),
        Some(s) => text(l, "spot-file", &[word, &s.file]),
        None => word.to_owned(),
    })
}

impl Newest<'_> {
    /// Words beside a plugin: what it would have saved in this round, if that is known.
    fn would(&self, l: Lang, plugin: &str) -> Option<String> {
        let saved = self.more.saved.as_ref().filter(|s| !s.not_counted)?;
        if plugin == GRADE || !self.more.taken(plugin) || !self.held(plugin) {
            return None;
        }
        // The test files that ran by themselves came on top of the project's command. Only
        // `instead` holds them against what the project does alone, and it is ③'s.
        let (saves, cost) = *saved.saves.get(plugin)?;
        let saves = if self.round.items.values().any(|p| p.file) {
            (plugin == SHADOW).then_some(self.more.instead).flatten()?
        } else {
            saves
        };
        let secs = Some(saves - cost);
        let secs = secs.filter(|s| *s >= LEAST)?;
        Some(span(l, secs, ["would-secs", "would-mins"]))
    }

    /// It named something in this round and every one it named came out as it said. Else nobody
    /// should hear what doing as it says would save.
    fn held(&self, plugin: &str) -> bool {
        let named = |(p, m): &&(&Past, More)| match plugin {
            PRECHECK => m.lacks.is_some(),
            SHADOW => m.heard[1] && (m.same || p.said),
            _ => true,
        };
        let came_out = |(p, m): &(&Past, More)| match plugin {
            PRECHECK => for_want(p, m),
            SHADOW => p.state == State::Bit,
            _ => true,
        };
        let mut named = self.ended.iter().filter(named).peekable();
        named.peek().is_some() && named.all(came_out)
    }

    fn runs(&self, l: Lang) -> Vec<Value> {
        let still = self.round.head.of_commit || !self.round.moved();
        let one = |(p, m): &(&Past, More)| {
            let again = still && m.heard[1] && p.state == State::Bit && (m.same || p.said);
            json!({"label": p.label, "secs": real(p.secs), "reused": p.state == State::Reused,
                "can_reuse": again, "result": result(l, p, self.knives)})
        };
        self.ended.iter().map(one).collect()
    }

    /// `rounds`: in how many of the kept ones ② was heard. None: it was not in this one.
    fn precheck(&self, l: Lang, rounds: usize) -> Option<Value> {
        if !self.more.taken(PRECHECK) {
            return None;
        }
        let ran = |p: &Past| p.state != State::Reused && real(p.secs).is_some();
        let ran = self.ended.iter().filter(|(p, _)| ran(p)).count();
        let why = |p: &Past| p.why.as_deref().is_some_and(|w| COULD_TELL.contains(&w));
        let lacked = |p: &Past| p.state == State::NoRun && why(p);
        let told: Vec<_> = self
            .ended
            .iter()
            .filter(|(_, m)| m.lacks.is_some())
            .collect();
        let missed = self
            .ended
            .iter()
            .filter(|(p, m)| m.heard[0] && m.lacks.is_none() && lacked(p));
        let missed: Vec<_> = missed.collect();
        let right = told.iter().filter(|(p, m)| for_want(p, m)).count();
        // that it did not pass, or hung, says neither
        let wrong = told.iter().filter(|(p, _)| p.state == State::Bit).count();
        // no longer than it says it took: the clock may have been set, and what a knife waits for
        // before its turn is no fault of its own
        let span = |(p, _): &&(&Past, More)| Some((p.at_ms - ms(real(p.secs)?), p.at_ms));
        let wasted = covered(missed.iter().filter_map(span).collect());
        let mut order: Vec<i64> = self.ended.iter().map(|(_, m)| m.began).collect();
        order.sort_unstable();
        let row = |p: &Past, m: &More| {
            let place = order.partition_point(|b| *b < m.began) + 1;
            let before = m.began - self.more.from;
            let before = (before >= 0).then(|| took(l, secs_of(before)));
            json!([{"host": text(l, "here", &[]), "place": place.to_string(),
                "of": self.round.head.count.to_string(), "before": before,
                "cost": real(p.secs).map(|s| took(l, s)), "kept": null}])
        };
        let mut list = Vec::new();
        for (p, m) in &told {
            let lacks = m.lacks.as_deref().unwrap_or_default();
            let (kind, what) = lacks.split_once(' ').unwrap_or((lacks, ""));
            let result = match p.state {
                State::Bit => Some(text(l, "told-wrong", &[])),
                _ if for_want(p, m) => Some(text(l, "told-right", &[])),
                _ => result(l, p, self.knives),
            };
            let said_right = match p.state {
                State::Bit => Some(false),
                _ => for_want(p, m).then_some(true),
            };
            let what = say_with(l, &format!("need-{kind}"), &[what]);
            list.push(
                json!({"title": text(l, "told", &[&p.label]), "caught": true, "right": said_right,
                "result": result, "why": format!("{} {what}", say(l, "would-not-run")),
                "note": text(l, "only-told", &[]), "rows": row(p, m)}),
            );
        }
        for (p, m) in &missed {
            let why = p.why.as_deref().map(|w| say(l, w));
            list.push(
                json!({"title": text(l, "not-told", &[&p.label]), "caught": false,
                "result": say(l, "norun"), "why": why, "note": text(l, "said-nothing", &[]),
                "rows": row(p, m)}),
            );
        }
        Some(
            json!({"rounds_seen": rounds, "ran": ran, "rounds": [], "by_file": [],
            "warned": told.len(), "missed": missed.len(),
            "missed_wasted": (wasted > 0).then(|| secs_of(wasted)),
            "checked": right + wrong, "right": right, "list": list}),
        )
    }
}

/// It did not run, and for want of just what ② named.
fn for_want(p: &Past, m: &More) -> bool {
    let kind = m.lacks.as_deref().and_then(|w| w.split(' ').next());
    let why = p.why.as_deref().unwrap_or_default();
    p.state == State::NoRun
        && match kind {
            Some("text-once") => why == "anchor",
            Some(_) => COULD_TELL.contains(&why) && why != "anchor",
            None => false,
        }
}

fn secs_of(ms: i64) -> f64 {
    std::time::Duration::from_millis(ms.unsigned_abs()).as_secs_f64()
}

/// How often ③'s word was held against what happened, as [`crate::trust`] counts it.
fn right(h: &History) -> Option<Value> {
    let (mut right, mut wrong) = (0, 0);
    for s in &h.shown {
        match s {
            Shown::Right(all) => right += all.len(),
            Shown::Wrong(all) => wrong += all.len(),
            // one that was wrong may have stood there: what is older says nothing any more
            Shown::Gap => break,
        }
    }
    (right + wrong > 0).then(|| json!({"checked": right + wrong, "right": right}))
}

/// `dir`: our folder of the project at `root`. `on`: the plugins that are installed and on now; the
/// record only knows which were when the last round began.
pub fn page(dir: &Path, root: &Path, on: &BTreeSet<&str>, now: i64, l: Lang) -> Value {
    let mark = std::cell::OnceCell::new();
    let same = |r: &Round| {
        let last = r.marks.last().and_then(Option::as_ref)?;
        let here = mark.get_or_init(|| crate::tree::mark(root)).as_ref()?;
        Some(last == here)
    };
    let sides = [(dir.to_owned(), false), (dir.join("knives"), true)];
    let sides = sides.map(|(dir, knives)| Side::read(&dir, knives, now, &same));
    let lead = sides.iter().max_by_key(|s| s.last(now));
    // the side that was last at work, even if its newest round does not read: then these places are
    // empty, and "this round now" says why
    let newest = lead.and_then(Side::newest);
    let new = newest.as_ref();
    let named = [
        ("grade", GRADE),
        ("precheck", PRECHECK),
        ("shadow", SHADOW),
        ("hosts", HOSTS),
    ];
    let plugins = named.map(|(name, p)| {
        json!({"name": name, "on": on.contains(p), "say": new.and_then(|n| n.would(l, p))})
    });
    let rounds = || sides.iter().flat_map(|s| s.more.values());
    let known = |x: &&Extra| x.saved.as_ref().is_some_and(|s| !s.not_counted);
    let all = rounds().count();
    let mut newest_first: Vec<&Extra> = rounds().filter(|x| x.at > 0).collect();
    newest_first.sort_by_key(|x| std::cmp::Reverse(x.at));
    let mut items = Vec::new();
    for x in newest_first {
        let mut some: Vec<&More> = x.items.values().collect();
        some.retain(|i| i.ended && i.secs.is_some());
        // whole rounds only: half of one would make its time look short
        if items.len() + some.len() > ITEMS && !items.is_empty() {
            break;
        }
        // of one that is too long by itself, those that took longest
        some.sort_by(|a, b| {
            b.secs
                .partial_cmp(&a.secs)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for i in some.into_iter().take(ITEMS) {
            items.push(json!({"label": i.label, "round": x.at, "plugin": "shadow",
                "from_ms": i.began, "to_ms": i.at, "saved": null, "spent": i.secs, "count": 1}));
        }
    }
    let sooner = new.filter(|n| n.more.taken(GRADE)).and_then(|n| {
        let s = n.more.saved.as_ref().filter(|s| !s.not_counted)?;
        let (saves, cost) = *s.saves.get(GRADE)?;
        Some(saves - cost).filter(|s| *s >= LEAST)
    });
    let checks = &sides[0];
    // `shown` does not say which round is which: as long as one is kept that ③ was not heard in, how
    // often it was right is not known
    let heard = !checks.more.is_empty() && checks.more.values().all(|x| x.taken(SHADOW));
    json!({
        "v": 1, "kind": "timesave-page",
        "last_ms": rounds().map(|x| x.last).max().filter(|t| *t > 0),
        "detail": null, "unreachable": [], "plugins": plugins,
        "totals": (all > 0).then(|| json!({"estimated": null, "steady_rounds": null,
            "unknown_rounds": all - rounds().filter(known).count()})),
        "days": [], "items": items,
        "round": new.map(|n| json!({"name": n.more.at,
            "kind": if n.knives { "knife" } else { "test" },
            "total": n.round.head.count, "reuse": n.ended.iter().any(|(p, _)| p.state == State::Reused), "runs": n.runs(l)})),
        "shadow": heard.then(|| right(&checks.kept)).flatten(),
        "hosts_round": new.map(|n| {
            let now = n.ended.iter().filter(|(p, _)| p.at_ms >= n.more.from);
            let runs = now.map(|(p, _)| json!({"end_ms": p.at_ms, "secs": real(p.secs)}));
            json!({"name": n.more.at, "hosts": [{"name": text(l, "here", &[]),
                "runs": runs.collect::<Vec<_>>()}]})
        }),
        "precheck": new.and_then(|n| n.precheck(l, rounds().filter(|x| x.taken(PRECHECK)).count())),
        "now": sides.iter().filter_map(|s| s.now(l)).collect::<Vec<_>>(),
        // which of them were touched is not on record yet
        "grade": new.map(|n| json!({"round": n.more.at, "items": [], "total": n.round.head.count,
            "sooner": sooner})),
        "release": null, "hosts": null, "learn": null,
    })
}

/// The four, all on: for a caller that has no plugin area at hand.
pub fn all_on() -> BTreeSet<&'static str> {
    PLUGINS.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aib_ledger::envelope::rfc3339_ms;

    const T0: i64 = 1_790_000_000_000;

    /// A round as the ledger writes it; each row a second after the one before it unless it says.
    struct Rows(Vec<String>, i64);

    fn mark(source: &str) -> Value {
        json!({"ev": "mark", "source": source, "built": "b", "whole": true})
    }

    fn heard(words: [&str; 4]) -> Value {
        let all: Vec<_> = PLUGINS
            .iter()
            .zip(words)
            .map(|(p, w)| json!([p, w]))
            .collect();
        json!({"ev": "asked", "plugins": all})
    }

    const TAKEN: [&str; 4] = ["taken"; 4];

    /// `more` goes over what a plain check has.
    fn state(id: &str, state: &str, more: Value) -> Value {
        let mut o = json!({"ev": "state", "id": id, "label": id.to_uppercase(), "state": state,
            "why": null, "seconds": 1.0, "would_same": false, "would_not_run": null, "guess": null});
        for (k, v) in more.as_object().into_iter().flatten() {
            o[k] = v.clone();
        }
        o
    }

    fn says_same(more: Value) -> Value {
        let mut o = json!({"one_file": true, "guess": {"same": false, "by_record": true}});
        for (k, v) in more.as_object().into_iter().flatten() {
            o[k] = v.clone();
        }
        o
    }

    impl Rows {
        fn new(at: i64, count: usize) -> Rows {
            let ids = ["a", "b", "c", "d", "e"].iter().take(count);
            let list: Vec<_> = ids.map(|i| json!([i, i.to_uppercase()])).collect();
            Rows(Vec::new(), at)
                .row(
                    json!({"ev": "open", "level": "dev", "tree": "t", "env": "e", "items": "i",
                    "count": count, "of": "folder"}),
                )
                .row(json!({"ev": "list", "items": list}))
        }
        fn row(mut self, mut o: Value) -> Rows {
            if let Some(at) = o.get("ms").and_then(Value::as_i64) {
                self.1 = T0 + at;
                o.as_object_mut().unwrap().remove("ms");
            }
            o["v"] = json!(1);
            o["at"] = json!(rfc3339_ms(self.1));
            self.1 += 1000;
            self.0.push(o.to_string());
            self
        }
        fn put(self, dir: &Path) {
            let rounds = dir.join("rounds");
            std::fs::create_dir_all(&rounds).unwrap();
            let first: Value = serde_json::from_str(&self.0[0]).unwrap();
            let at = parse_rfc3339_ms(first["at"].as_str().unwrap()).unwrap();
            std::fs::write(
                rounds.join(format!("{at:015}-7.jsonl")),
                self.0.join("\n") + "\n",
            )
            .unwrap();
        }
    }

    fn at(dir: &Path) -> Value {
        // the project's folder is one that is not there: whether it changed since is not known
        let root = dir.join("gone");
        page(dir, &root, &all_on(), T0 + 9_000_000_000, Lang::En)
    }

    fn says(v: &Value) -> &str {
        v.as_str().unwrap_or_default()
    }

    #[test]
    fn with_no_record_nothing_is_known_and_nothing_is_zero() {
        let d = tempfile::tempdir().unwrap();
        let p = at(d.path());
        for k in [
            "last_ms",
            "totals",
            "round",
            "shadow",
            "hosts_round",
            "precheck",
            "grade",
        ] {
            assert_eq!(p[k], Value::Null, "reason: made_up {k}");
        }
        assert_eq!((&p["days"], &p["now"]), (&json!([]), &json!([])));
    }

    #[test]
    fn an_everyday_round_that_passed_is_said_to_be_no_proof_and_saves_nothing() {
        let d = tempfile::tempdir().unwrap();
        let r = Rows::new(T0, 2).row(mark("s")).row(heard(TAKEN));
        let r =
            r.row(state("a", "bit", json!({})))
                .row(state("b", "bit", json!({"would_same": true})));
        r.row(mark("s")).row(json!({"ev": "close"})).put(d.path());
        let p = at(d.path());
        let now = &p["now"][0];
        assert!(
            says(&now["state"]).contains("no proof"),
            "reason: looks_ready {now}"
        );
        assert_eq!(
            (&now["done"], &now["ok"], &now["look"]),
            (&json!(2), &json!(2), &json!(0))
        );
        assert_eq!(p["days"], json!([]), "reason: said_saved");
        assert_eq!(p["round"]["reuse"], json!(false), "reason: said_reused");
        let again: Vec<_> = p["round"]["runs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| &r["can_reuse"])
            .collect();
        assert_eq!(again, [&json!(false), &json!(true)]);
        // one that was said to pass again and did not, and one nobody is sure of
        let d = tempfile::tempdir().unwrap();
        let said = |s| {
            state(
                if s == "miss" { "a" } else { "b" },
                s,
                json!({"would_same": true}),
            )
        };
        let r = Rows::new(T0, 2)
            .row(mark("s"))
            .row(heard(TAKEN))
            .row(said("miss"));
        r.row(said("unsure"))
            .row(mark("s"))
            .row(json!({"ev": "close"}))
            .put(d.path());
        let p = at(d.path());
        assert_eq!(p["now"][0]["look"], json!(2), "reason: unsure_is_fine");
        for r in p["round"]["runs"].as_array().unwrap() {
            assert_eq!(
                r["can_reuse"],
                json!(false),
                "reason: failed_can_be_reused {r}"
            );
        }
        // no `saved` row: how much is not known, and that is counted
        assert_eq!(p["totals"]["unknown_rounds"], json!(1));
    }

    #[test]
    fn a_newest_round_that_does_not_read_is_not_covered_up_by_the_one_before() {
        let d = tempfile::tempdir().unwrap();
        let good = |at| {
            let r = Rows::new(at, 1).row(mark("s")).row(heard(TAKEN));
            r.row(state("a", "bit", json!({})))
                .row(mark("s"))
                .row(json!({"ev": "close"}))
        };
        good(T0).put(d.path());
        let mut bad = good(T0 + 60_000);
        let whole = Rows(bad.0.clone(), 0);
        whole.put(d.path());
        bad.0[0] = "null".into();
        let file = d.path().join(format!("rounds/{:015}-7.jsonl", T0 + 60_000));
        std::fs::write(file, bad.0.join("\n")).unwrap();
        let p = at(d.path());
        assert_eq!(p["round"], Value::Null, "reason: older_round_shown");
        assert!(
            says(&p["now"][0]["state"]).contains("cannot be read"),
            "{}",
            p["now"]
        );
        assert_eq!(p["now"][0]["ok"], Value::Null, "reason: made_up");
    }

    #[test]
    fn what_makes_a_round_worth_nothing_is_said() {
        let run = |tail: &[Value], count| {
            let d = tempfile::tempdir().unwrap();
            let mut r = Rows::new(T0, count).row(mark("s")).row(heard(TAKEN));
            for t in tail {
                r = r.row(t.clone());
            }
            r.put(d.path());
            let p = at(d.path());
            (says(&p["now"][0]["state"]).to_owned(), p)
        };
        let bit = || state("a", "bit", json!({}));
        let close = || json!({"ev": "close"});
        let (s, _) = run(&[bit(), mark("other"), close()], 1);
        assert!(
            s.contains("files changed while") && !s.contains("proof"),
            "reason: moved {s}"
        );
        // one look at the project that could not be taken: it is not known to have held still
        let (s, _) = run(
            &[
                bit(),
                json!({"ev": "mark", "source": null}),
                mark("s"),
                close(),
            ],
            1,
        );
        assert!(s.contains("files changed while"), "reason: unseen {s}");
        let (s, _) = run(&[bit(), mark("s")], 1);
        assert!(
            s.contains("did not get to its end") && !s.contains("finished"),
            "reason: broken {s}"
        );
        // broken off at b, c had no turn
        let (s, p) = run(
            &[
                bit(),
                mark("s"),
                state("b", "run", json!({"seconds": null})),
            ],
            3,
        );
        assert!(
            s.contains("stopped after 2, 1 did not run"),
            "reason: held {s}"
        );
        assert_eq!(p["now"][0]["look"], json!(1), "reason: interrupted_is_fine");
        let (s, _) = run(&[bit(), json!({"ev": "what"}), mark("s"), close()], 1);
        assert!(s.contains("1 lines of the record"), "reason: bad_row {s}");
    }

    #[test]
    fn what_a_round_is_at_is_not_broken_off_while_it_runs() {
        let d = tempfile::tempdir().unwrap();
        let r = Rows::new(T0, 3).row(mark("s")).row(heard(TAKEN));
        let r = r.row(state("a", "bit", json!({})));
        r.row(state("b", "run", json!({"seconds": null})))
            .put(d.path());
        let held = crate::ledger::lock(d.path()).unwrap();
        let p = at(d.path());
        let now = &p["now"][0];
        assert_eq!(
            (&now["done"], &now["look"]),
            (&json!(1), &json!(0)),
            "{now}"
        );
        assert_eq!(now["running"], json!(true), "reason: not_seen_running");
        assert_eq!(says(&now["state"]), "running: 1 of 3 done");
        assert_eq!(
            p["round"]["runs"].as_array().unwrap().len(),
            1,
            "reason: at_it_is_red"
        );
        drop(held);
        assert_eq!(at(d.path())["now"][0]["look"], json!(1));
    }

    #[test]
    fn how_often_a_guess_was_right_is_what_trust_counts() {
        let round = |at, source: &str, words, a: &[Value]| {
            let mut r = Rows::new(at, 2).row(mark(source)).row(heard(words));
            for x in a {
                r = r.row(x.clone());
            }
            r.row(mark(source)).row(json!({"ev": "close"}))
        };
        let d = tempfile::tempdir().unwrap();
        let same = |s| state("a", s, says_same(json!({})));
        // an ordinary command said to need no run that failed is no test file's guess
        let whole = state("b", "miss", json!({"would_same": true}));
        round(T0, "1", TAKEN, &[same("bit"), whole.clone()]).put(d.path());
        round(T0 + 60_000, "2", TAKEN, &[same("bit"), whole]).put(d.path());
        assert_eq!(at(d.path())["shadow"], json!({"checked": 1, "right": 1}));
        // wrong once, and run again until it passed
        round(T0 + 120_000, "3", TAKEN, &[same("miss"), same("bit")]).put(d.path());
        assert_eq!(
            at(d.path())["shadow"],
            json!({"checked": 2, "right": 1}),
            "reason: wrong_forgotten"
        );
        // the guess is the test tool's: with ③ not there it is no merit of ③
        let none = ["taken", "taken", "not-installed", "taken"];
        round(T0 + 180_000, "4", none, &[same("bit")]).put(d.path());
        assert_eq!(
            at(d.path())["shadow"],
            Value::Null,
            "reason: not_installed_has_a_score"
        );
    }

    #[test]
    fn what_was_said_to_be_missing_is_right_only_if_it_did_not_run_for_want_of_it() {
        let lacks = |why: Value| json!({"would_not_run": "program playwright", "why": why});
        let rows = |words| {
            let r = Rows::new(T0, 5).row(mark("s")).row(heard(words));
            r.row(state("a", "norun", lacks(json!("tool-not-installed"))))
                .row(state("b", "norun", lacks(json!("timed-out"))))
                .row(state("c", "miss", lacks(Value::Null)))
                .row(state("d", "bit", lacks(Value::Null)))
                // stopped by a person: ② passed over nothing
                .row(state("e", "norun", json!({"why": "stopped"})))
                .row(mark("s"))
                .row(json!({"ev": "close"}))
        };
        let d = tempfile::tempdir().unwrap();
        rows(TAKEN).put(d.path());
        let p = &at(d.path())["precheck"];
        assert_eq!((&p["checked"], &p["right"]), (&json!(2), &json!(1)), "{p}");
        assert_eq!((&p["warned"], &p["missed"]), (&json!(4), &json!(0)), "{p}");
        assert_eq!(p["blocked"], Value::Null, "reason: said_held_back");
        let marks: Vec<_> = p["list"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| &m["right"])
            .collect();
        let n = &Value::Null;
        assert_eq!(
            marks,
            [&json!(true), n, n, &json!(false)],
            "reason: mark_beside_it"
        );
        assert!(says(&p["list"][0]["why"]).contains("playwright"), "{p}");
        let d = tempfile::tempdir().unwrap();
        rows(["taken", "not-installed", "taken", "taken"]).put(d.path());
        let p = &at(d.path())["precheck"];
        assert_eq!(*p, Value::Null, "reason: not_installed_has_a_score");
        // what was named is a program, and it did not run for another reason
        let d = tempfile::tempdir().unwrap();
        let r = Rows::new(T0, 1).row(mark("s")).row(heard(TAKEN));
        let r = r
            .row(state("a", "norun", lacks(json!("anchor"))))
            .row(mark("s"));
        r.row(json!({"ev": "close"})).put(d.path());
        assert_eq!(
            at(d.path())["precheck"]["checked"],
            json!(0),
            "reason: right_by_chance"
        );
    }

    #[test]
    fn two_at_a_time_are_not_twice_as_long_and_a_round_gone_on_with_begins_there() {
        let lack = json!({"why": "anchor", "seconds": 300.0});
        let run = |id: &str, ms: i64| {
            let mut o = state(id, "run", json!({"seconds": null}));
            o["ms"] = json!(ms);
            o
        };
        let end = |id: &str, ms: i64| {
            let mut o = state(id, "norun", lack.clone());
            o["ms"] = json!(ms);
            o
        };
        let d = tempfile::tempdir().unwrap();
        let day = 86_400_000;
        let k = Rows::new(T0, 3).row(mark("s")).row(heard(TAKEN));
        let k = k.row(state("c", "bit", json!({}))).row(mark("s"));
        // it was at this one when it broke off
        let k = k.row(state("a", "run", json!({"seconds": null})));
        let k = k
            .row(json!({"ev": "go-on", "ms": day}))
            .row(run("a", day + 10_000));
        let k = k.row(run("b", day + 10_000)).row(end("a", day + 310_000));
        let k = k
            .row(end("b", day + 310_000))
            .row(mark("s"))
            .row(json!({"ev": "close"}));
        k.put(&d.path().join("knives"));
        let p = at(d.path());
        let pc = &p["precheck"];
        assert_eq!(
            (&pc["missed"], &pc["missed_wasted"]),
            (&json!(2), &json!(300.0)),
            "{pc}"
        );
        for m in pc["list"].as_array().unwrap() {
            assert_eq!(m["rows"][0]["before"], json!("10 s"), "reason: days {pc}");
        }
        assert_eq!(p["round"]["kind"], json!("knife"));
        let drawn = p["hosts_round"]["hosts"][0]["runs"]
            .as_array()
            .unwrap()
            .len();
        assert_eq!(drawn, 2, "reason: a_day_of_nothing_drawn");
    }

    #[test]
    fn what_would_be_saved_is_held_against_the_projects_own_command() {
        // the words each plugin gets, and how much sooner the red was seen
        type Case<'a> = (&'a str, bool, [&'a str; 4], [f64; 2], Value, Value);
        let one = |(item, file, words, [saves, cost], instead, why): Case<'_>| {
            let mut a = state("a", "bit", serde_json::from_str(item).unwrap());
            a["one_file"] = json!(file);
            let d = tempfile::tempdir().unwrap();
            let r = Rows::new(T0, 1).row(mark("s")).row(heard(words)).row(a);
            let of = |n: &&str| json!({"name": n, "saves": saves, "cost": cost});
            let all: Vec<_> = PLUGINS.iter().map(of).collect();
            let r = r.row(mark("s")).row(json!({"ev": "close"}));
            let mut r = r.row(json!({"ev": "saved", "plugins": all, "not_counted": why}));
            if !instead.is_null() {
                r = r.row(instead);
            }
            r.put(d.path());
            let p = at(d.path());
            let say = p["plugins"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x["say"].clone());
            (say.collect::<Vec<_>>(), p["grade"]["sooner"].clone())
        };
        let n = Value::Null;
        let same = r#"{"would_same": true}"#;
        let guess = r#"{"guess": {"by_record": true}}"#;
        let less = |own: f64, files: f64, rest: f64| json!({"ev": "instead", "own": own, "files": files, "rest": rest});
        let (say, sooner) = one((same, false, TAKEN, [2.0, 0.5], n.clone(), n.clone()));
        assert_eq!(say[2], json!("would save 1.5 s"), "reason: cost_left_out");
        assert_eq!(
            (&say[0], sooner),
            (&n, json!(1.5)),
            "reason: grade_saves_time"
        );
        let third = |case| one(case).0[2].clone();
        let files = |i| third((guess, true, TAKEN, [2.0, 0.0], i, n.clone()));
        assert_eq!(files(less(0.429, 0.568, 0.304)), json!("would save 0.1 s"));
        assert_eq!(
            files(less(0.607, 0.75, 0.75)),
            n,
            "reason: longer_is_shown_as_saved"
        );
        assert_eq!(
            files(less(9.0, 4.0, 3.0)),
            json!("would save 1 s"),
            "reason: praised_for_the_files"
        );
        let nothing = third((
            "{}",
            true,
            TAKEN,
            [2.0, 0.0],
            less(9.0, 4.0, 3.0),
            n.clone(),
        ));
        assert_eq!(nothing, n, "reason: said_nothing_and_praised");
        for (saves, cost) in [(0.02, 0.0), (0.5, 8.0)] {
            let (say, sooner) = one((same, false, TAKEN, [saves, cost], n.clone(), n.clone()));
            assert_eq!(
                (say, sooner),
                (vec![n.clone(); 4], n.clone()),
                "reason: nothing_left"
            );
        }
        let some = ["p-twice", "taken", "p-twice", "taken"];
        let (say, sooner) = one((same, false, some, [2.0, 0.0], n.clone(), n.clone()));
        assert_eq!(
            (&say[2], sooner),
            (&n, n.clone()),
            "reason: not_taken_counts"
        );
        let wrong = r#"{"would_same": true, "state": "miss"}"#;
        assert_eq!(
            third((wrong, false, TAKEN, [2.0, 0.0], n.clone(), n.clone())),
            n,
            "reason: wrong_and_praised"
        );
        for (item, says) in [
            (r#"{"would_not_run": "path x"}"#, n.clone()),
            (r#"{"would_not_run": "path x", "state": "miss"}"#, n.clone()),
            (
                r#"{"would_not_run": "path x", "state": "norun", "why": "not-started"}"#,
                json!("would save 2 s"),
            ),
        ] {
            let (say, _) = one((item, false, TAKEN, [2.0, 0.0], n.clone(), n.clone()));
            assert_eq!(say[1], says, "reason: wrong_and_praised {item}");
        }
        let (say, sooner) = one((same, false, TAKEN, [2.0, 0.0], n.clone(), json!("again")));
        assert_eq!(
            (say, sooner),
            (vec![n.clone(); 4], n.clone()),
            "reason: not_counted_counts"
        );
        assert_eq!(
            span(Lang::En, 119.0, ["would-secs", "would-mins"]),
            "would save 1.9 min"
        );
        assert_eq!(
            span(Lang::En, 659.0, ["would-secs", "would-mins"]),
            "would save 10 min"
        );
    }

    #[test]
    fn a_red_row_that_does_not_read_does_not_turn_into_nothing_to_look_at() {
        let run = |count| {
            let d = tempfile::tempdir().unwrap();
            let mut r = Rows::new(T0, count).row(mark("s")).row(heard(TAKEN));
            if count > 1 {
                r = r.row(state("b", "bit", json!({})));
            }
            r = r.row(state("a", "miss", json!({})));
            let n = r.0.len() - 1;
            r.0[n] = r.0[n].replace("miss", "?");
            r.row(mark("s")).row(json!({"ev": "close"})).put(d.path());
            at(d.path())["now"][0].clone()
        };
        for count in [1, 2] {
            let now = run(count);
            assert!(
                says(&now["state"]).starts_with("finished, but how 1 of them"),
                "reason: lost {now}"
            );
            assert_eq!(now["look"], Value::Null, "reason: nothing_to_look_at");
        }
    }

    #[test]
    fn a_clock_that_was_wrong_once_hides_nothing_and_a_release_is_no_proof_either() {
        let d = tempfile::tempdir().unwrap();
        let round = |at, level: &str| {
            let mut r = Rows::new(at, 1);
            r.0[0] = r.0[0].replace("\"dev\"", &format!("\"{level}\""));
            let r = r
                .row(mark("s"))
                .row(heard(TAKEN))
                .row(state("a", "bit", json!({})));
            r.row(mark("s")).row(json!({"ev": "close"}))
        };
        round(T0 + 90_000_000_000, "dev").put(&d.path().join("knives"));
        round(T0, "release").put(d.path());
        let p = at(d.path());
        assert_eq!(
            p["round"]["kind"],
            json!("test"),
            "reason: hidden_by_the_future"
        );
        assert!(
            says(&p["now"][0]["state"]).contains("no proof"),
            "reason: looks_ready"
        );
    }

    #[test]
    fn two_that_ask_at_once_do_not_take_each_other_for_a_round() {
        let d = tempfile::tempdir().unwrap();
        drop(crate::ledger::lock(d.path()).unwrap());
        let seen = std::thread::scope(|s| {
            let ask = || (0..500).filter(|_| at_work(d.path())).count();
            let all: Vec<_> = (0..4).map(|_| s.spawn(ask)).collect();
            all.into_iter().map(|t| t.join().unwrap()).sum::<usize>()
        });
        assert_eq!(seen, 0, "reason: asking_looks_like_running");
    }

    #[test]
    fn what_nobody_could_look_at_is_not_said_to_have_changed() {
        let d = tempfile::tempdir().unwrap();
        let r = Rows::new(T0, 1).row(mark("s")).row(heard(TAKEN));
        let r = r.row(state("a", "bit", json!({"would_same": true})));
        let r = r
            .row(json!({"ev": "mark", "source": null}))
            .row(json!({"ev": "close"}));
        r.put(d.path());
        let p = at(d.path());
        let s = says(&p["now"][0]["state"]);
        assert!(
            s.contains("while it ran is not known"),
            "reason: seen_to_move {s}"
        );
        assert!(
            s.contains("since is not known"),
            "reason: seen_to_change {s}"
        );
        assert!(!s.contains("no proof"), "{s}");
        assert_eq!(
            p["round"]["runs"][0]["can_reuse"],
            json!(false),
            "reason: of_a_round_that_moved"
        );
    }

    #[test]
    fn while_a_round_begins_or_ends_the_one_before_is_not_said_to_run() {
        let d = tempfile::tempdir().unwrap();
        let r = Rows::new(T0, 1).row(mark("s")).row(heard(TAKEN));
        let r = r.row(state("a", "miss", json!({}))).row(mark("s"));
        r.row(json!({"ev": "close"})).put(d.path());
        let held = crate::ledger::lock(d.path()).unwrap();
        let between = |why: &str| {
            let now = &at(d.path())["now"][0];
            assert!(
                says(&now["state"]).contains("about to begin"),
                "reason: {why} {now}"
            );
            assert_eq!(
                (&now["done"], &now["look"]),
                (&Value::Null, &Value::Null),
                "reason: {why}"
            );
        };
        between("the_one_before_runs");
        std::fs::write(
            d.path().join(format!("rounds/{:015}-9.jsonl", T0 + 9000)),
            "",
        )
        .unwrap();
        between("a_file_just_made_is_damaged");
        drop(held);
    }

    #[test]
    fn a_plugin_that_came_later_gets_nothing_of_what_was_before_it() {
        let d = tempfile::tempdir().unwrap();
        let none = ["taken", "not-installed", "not-installed", "taken"];
        let r = Rows::new(T0, 3).row(mark("s")).row(heard(none));
        let r = r.row(state("a", "norun", json!({"why": "tool-not-installed"})));
        let r = r
            .row(state("b", "bit", says_same(json!({}))))
            .row(mark("s"));
        r.row(json!({"ev": "go-on"}))
            .row(heard(TAKEN))
            .put(d.path());
        let p = at(d.path());
        let missed = (&p["precheck"]["missed"], &p["precheck"]["missed_wasted"]);
        assert_eq!(
            missed,
            (&json!(0), &Value::Null),
            "reason: blamed_for_what_was_before"
        );
        assert_eq!(
            p["round"]["runs"][1]["can_reuse"],
            json!(false),
            "reason: praised_for_it"
        );
        // one of three had no turn, and the page can say so
        let r = &p["round"];
        assert_eq!(
            (&r["total"], r["runs"].as_array().unwrap().len()),
            (&json!(3), 2)
        );
    }

    #[test]
    fn a_clock_that_was_set_and_a_knife_that_waited_waste_nothing() {
        let d = tempfile::tempdir().unwrap();
        let run = |id: &str, s: &str| state(id, s, json!({"seconds": null}));
        let mut late = state("a", "norun", json!({"why": "not-started", "seconds": 2.0}));
        late["ms"] = json!(86_400_000);
        let r = Rows::new(T0, 2)
            .row(mark("s"))
            .row(heard(TAKEN))
            .row(run("a", "run"))
            .row(late);
        // its own text was not there; the 600 s before it were those of the check without a change
        let mut anchor = state("b", "norun", json!({"why": "anchor", "seconds": null}));
        anchor["ms"] = json!(87_100_000);
        let r = r
            .row(run("b", "base"))
            .row(anchor)
            .row(mark("s"))
            .row(json!({"ev": "close"}));
        r.put(d.path());
        let p = &at(d.path())["precheck"];
        assert_eq!(
            (&p["missed"], &p["missed_wasted"]),
            (&json!(2), &json!(2.0)),
            "reason: a_day {p}"
        );
        assert_eq!(p["ran"], json!(1));
        // set back while it ran: it did not end before it began
        let d = tempfile::tempdir().unwrap();
        let mut back = state("a", "bit", json!({}));
        back["ms"] = json!(-50_000);
        let r = Rows::new(T0, 1)
            .row(mark("s"))
            .row(run("a", "run"))
            .row(back);
        r.put(d.path());
        let i = &at(d.path())["items"][0];
        assert!(
            i["from_ms"].as_i64() <= i["to_ms"].as_i64(),
            "reason: ends_before_it_begins {i}"
        );
    }

    #[test]
    fn an_end_that_does_not_read_is_not_taken_for_a_break_and_the_list_has_a_limit() {
        let d = tempfile::tempdir().unwrap();
        let r = Rows::new(T0, 1).row(mark("s")).row(heard(TAKEN));
        let mut r = r.row(state("a", "run", json!({"seconds": null})));
        r.0.push("{".into());
        r.row(mark("s")).row(json!({"ev": "close"})).put(d.path());
        let p = at(d.path());
        assert!(
            says(&p["now"][0]["state"]).starts_with("finished, but how 1"),
            "{}",
            p["now"]
        );
        assert_eq!(
            p["round"]["runs"],
            json!([]),
            "reason: said_to_be_broken_off"
        );
        let d = tempfile::tempdir().unwrap();
        let mut r = Rows::new(T0, 1).row(mark("s"));
        for n in 0..=ITEMS {
            r = r.row(state(
                &format!("i{n}"),
                "bit",
                json!({"seconds": n, "ms": n}),
            ));
        }
        r.put(d.path());
        let items = at(d.path())["items"].as_array().unwrap().clone();
        assert_eq!(
            (items.len(), &items[0]["spent"]),
            (ITEMS, &json!(5000.0)),
            "reason: no_limit"
        );
    }

    #[test]
    fn the_words_are_there_in_four_languages_and_a_name_stays_as_it_is() {
        for (w, t) in LINES {
            let holes = |t: &str| t.matches("{}").count();
            assert!(
                t.iter().all(|x| !x.is_empty() && holes(x) == holes(t[0])),
                "reason: {w}"
            );
        }
        let odd = text(Lang::ZhTw, "spot", &["沒過", "a{}b.js", "3"]);
        assert_eq!(odd, "沒過：a{}b.js 第 3 行", "reason: hole_in_a_name");
        let p = Past {
            state: State::Miss,
            spots: vec![crate::wrong::Spot {
                file: "x.js".into(),
                line: 0,
            }],
            ..Past::default()
        };
        assert_eq!(result(Lang::ZhTw, &p, true).unwrap(), "沒抓到：x.js");
    }
}
