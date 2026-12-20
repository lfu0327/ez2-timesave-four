# RETRO, four time-saving plugins, 12-12 to 12-19: seat-18xxx

Written 2026-12-19 16:33 while three hosts run P231 / B2 rest. Not repeated here: LESSON-timesave-48h-seat-18xxx-1218, SUMMARY / SUPPLEMENT-before-r45-seat-18xxx. "Measured" = from an engine ledger or a script's own clock. "Guess" = not checked. Only what I did or read myself.

## 1. Missed

| plugin | what happened (evidence) | cost | what stops it now | how to fix |
|---|---|---|---|---|
| ③ | **The check of the unchanged tree is run between mutants, so each first use of a test rebuilds the crate.** r46 B1 + B2, two hosts, ledgers | measured: 718 such rows under 60 s = 10,086 s of 54,461 s, median 13–15 s each. Up to 2.4 machine hours, 1/6 of the round, if they ran first and back to back AND the next row is fixed | nothing | engine: all distinct tests of the host's share once on the unchanged tree, then the mutants. Also shows every red baseline in the first minutes, not after hours |
| ③ all | **New today: every cargo command rebuilds aibd even when nothing changed.** crates/aib-cireuse/build.rs watches `.cargo`, which the repository does not have; a missing path makes cargo run it every time, then aib-cireuse → aib-plan → aibd are compiled again. Its comment says "slower, never stale", written 11-13; aibd depends on aib-plan since 11-18. Host 3, 16:36, two calls in a row on an unchanged tree | measured: 17.9 of 19 s were compiling, the test itself 0.00 s. 19 unchanged tests in a row took about 17 s each. Every seat, suite and CI job pays it per cargo call | nothing | build.rs: watch `.cargo` only when it is there, and the repository folder for its coming; knife for "a new .cargo is seen". Until then an empty `.cargo` folder in a throwaway copy might do it (git does not see an empty folder): not tried yet |
| ④ | **41 knives over 150 s took 19,665 s = 36% of that round**: whole modules (dev_flow_api) as the test filter. Host 1 ended B2 at 15:20; host 2 was at 383 of 425 at 16:28 (other causes not separated) | measured | skill 2g-D says spread them by hand | plan: per-knife seconds from ledgers (`--secs` is there), longest first. Better: narrow those knives to one test name, then no rule is needed |
| ④ | Host 1 was done with its half of B2 at 15:20; the rest of host 2's half could not go to it: a plan is fixed per host | over an hour later end of B2; host 1 was not idle, it took the whole suite and S30 | by hand (P231 split again for host 3, 16:10) | `knife-fleet queue init / drive / merge` is in the tool already; I know of no round that used it, mine included |
| ② | agy knives NOT-RUN in B1: the engine's temp folder sits inside a repository copy; those tests refuse that | 8 knives lost, plus k18, k20, k21 to find out why | listed as NOT-RUN with the cause | engine: temp folder outside any repository |
| ② | Commands with a quoted test name were split at the spaces: cargo rc 1, NOT-RUN | 12 knives planned again by hand as B3 (51 more in C) | precheck does not see it: rc 0 | plan must keep the words; precheck: every command must find at least 1 test |
| ② | Four knives SURVIVED in B1 after passing anchors and precheck: code moved on and a second guard stands behind the first (k97a9, k11f4) or the case is missing (k6851, k225f) | 4 of 961; hours of reading | reported the same day | no tool can tell this in advance; run "bit before, file changed since" first (N2) |
| ② | 43 knives name neither `--lib` nor `--test`: cargo builds every test program of the crate | not measured | nothing | knife-names: red for a cargo command without a target |
| ③ | A stopped run writes no `.meta.json` and its totals line is missing; B2 stopped at 383 (16:28) had to be read row by row | minutes | `--continue` works from the ledger alone (checked today: 383 kept) | engine: totals row on TERM |
| ④ | My watch read an old SURVIVED line and stopped B2 (16:28, my mistake) | one cold build, about 8 min, and one knife cut | fixed by hand | stopping at a miss belongs in the engine, not in a watcher |
| ④ | Load limit 2.5 on host 3 kept 50 knives waiting 16:10–16:27 for the system's own indexing | 17 min measured | seat-9axxx raised it to 4.0 for this share | limit per core, and by other people's work, not by the load number alone |
| ④ | Orders said "two hosts" for three rounds although a third was free | not measured | roll call rule (16:00) | `plan` asks the hosts itself and prints used / why not |
| ① | 7,690 skipped knives got 30 samples: all bit. That does not show the rest is good (95%: under about 1 in 10) | 19 min | the catch-up list | stratify: the sample had 20 aibd lib but only 2 aibd integration tests |
| all | Every round's receipt is put together by hand (by type, causes, "not run on this head") | about 10–15 min a round, not measured | nothing | `merge` prints it |

## 2. Made by hand, still in use

| what | does | rounds | same result | in → out | should go to | state |
|---|---|---|---|---|---|---|
| hosts: seat-18xxx-kf/k17.sh → k17w.sh → k17h3b.sh | one round on one host: lease, clean source, env line, disk gate, engine, clean-up, release | A, B1, B2, S30, C1 (5) | yes; h3b is one round old | bundle + plan sha → ledger + log | `knife-fleet round` | k17 core stable; what / load / baseline-first: changing |
| fr2.sh (from seat-00xxx's fr.sh) | check / run / spot / merge | 6+ | yes | plan, ledgers → receipt | same command | stable, but a wrapper of one command |
| k2…k31 and the like, about 60 files on two hosts | copies of the same frame with other contents | 1–2 each | – | – | nowhere: they exist because there is no `round` | should not be programs |
| w.sh | stop at a miss, 3 not run, load | 1 | no, failed once | run log → TERM | engine (`--stop-on-miss`) | changing |
| p231.py, split.py, ext.py | choose ids by path or by what a test starts; cut a plan for other hosts, none twice | 2 | yes, checked by seat-9axxx | plan + ids → plans | `knife-fleet plan --only-ids FILE --host-share` | changing |
| pieces.py | 7,019 ids → 148 pieces of about 20 min | 2 | yes | ids + seconds → plans | idle catch-up design, through the queue | changing |
| st.py | sums, means, medians by type | 3 (by hand twice) | yes | ledger → table | `knife-fleet merge` | nearly stable |
| my precheck for anchors (inline Python) | each anchor once, before a commit | 10+ | yes | knife file → count | `knife-anchors FILE`: one file, no build | stable |
| roll call → ROLLCALL file | fresh host list before each run | 11 files | yes | – → json | is Rust; the engine should call it | stable |
| EXPECT file before a round | what is expected, limits, stops | 10+ | – | – | fields of the plan; words stay by hand | changing |
| idle-fill script | stopped on Andy's rule, never ran on a host | 0 | – | – | DESIGN-rollcall-idlefill | not to be used |

## 3. Already Rust, not used or used wrongly
- `knife-fleet queue init / drive / merge`: use it instead of fixed halves whenever two or more hosts take part. Not tried by me; read its stop and lease behaviour first.
- `knife-fleet plan --secs LEDGER`: give it all ledgers of the round before. B1's halves ended 7 min apart, B2's over 70.
- `knife-fleet audit --spot`: after every `--continue` that crossed hosts or days. Not run for B2's continue yet.
- `knife-affected --skip-out`: not run in r46's grading; it goes "all" whenever Cargo.lock changes (skill N6).
- `knife-control`: for one knife by hand with several tests; people still write a small script for that.
- `aib lease queue add`: we still wait by letters and by watching.

## 4. Skill r19: wrong, old, double, can go (79,858 bytes; I read 1, 2 step 0–1, 2c, 2e, 2g, 4, 5; not 2b, 2d, 2f, 3)
- 2 step 0: "跑 `aib-lease-hosts hosts` …" has 10 points, 2g-B points 2–4 say the same again. Keep it in step 0, delete in 2g-B.
- 2g-B 1: "這份 = LIST-idle-catchup-seat-18xxx-1219" is void: r2, 7,019 knives, 148 pieces, index 6a1f2ca1ff3c0aff.
- 2g-B 3: "第三台(有真人的 AIB 在跑)…負載 2.5、不給吃新版 git" : git 2.50.1 is there since 16:20, in a seat's folder, first on PATH; 2.5 on 8 cores is below the machine's own indexing. Write the limit per core.
- 2 step 2: "跑的時候每 15 分鐘看一次各台磁碟" breaks the energy rule; the engine should look between knives (the skill itself says it looks only at the start).
- 2e-J: "長輪用「席不在也跑完…」" against 2c; a detached run of mine died in a seat swap all the same. One place, one rule: a live connection.
- 2e-B and 2g-D: "估時間只用帳本的秒數" twice. 2c and 2e-H: one table.
- 2c "派工的人(統籌)" (the letters around the environment table) can go once that check is a command.
- 5: move to a file of past cases; only what is not yet a check stays.
- All 〔rN〕 marks and the version history at the end: to a change file. Guess: a third shorter with nothing lost.

## 5. Energy
- Rebuilding with nothing changed (rows 1 and 2 of section 1): up to 2.4 machine hours in this round's unchanged tests alone, and some 15 s per cargo call for everybody else.
- The whole-tree precheck ran again before every share: measured 74–199 s, 7 on record today, several of the same head with the same answer. Once per head and toolchain, kept with its hash; a host then checks only its environment.
- Each lease starts from an empty build folder: about 8 min cold (33–45 GB written). Keep the target while the same head goes on under the same seat, with a size limit and an end date; delete at the end.
- My watches asked every 20, 30 and 60 s over ssh, for days. Since 16:28 they wait for a line. An engine event would need no connection at all.

## 6. Only tried on a Mac
- All of my rounds this week through fleet: three Macs. Windows: 10 knives on 12-18 (seat-39xxx, 10 / 10 BIT, an earlier tree). Linux: none through the engine on a host; CI only.
- My drivers are bash with df, sysctl, pgrep, lsof: none works on Windows. not_yet_windows_verified: lease log, disk and load limits, clean-up, stop by signal.

## 7. First to become Rust: `knife-fleet round`
One command for one host's share: checks the environment (the table of 2c), takes the lease with round / piece / count / why, makes the clean source copy, runs every unchanged test first in one build, then the mutants, stops at a miss or 3 not run or at a limit between knives, prints totals even when stopped, cleans and releases.
Why this one: it replaces some 60 scripts that are copies of one frame; today's false stop, the plan with the wrong file name (16:05) and the late red baselines all sat in that frame; it makes no knife run less, so it needs no loosening of a rule; and bash is what keeps Windows out. The r46 frame (k17) ran 5 rounds with the same results and is the specification.
