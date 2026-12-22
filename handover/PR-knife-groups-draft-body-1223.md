# 草稿 PR 說明（還沒開；等名額空出來）

- 倉：ez2app/ez2-aib，**草稿**，永不合併
- 底：`claude/relay-auto-continue-1222`（27 那條，#1038 的 head，要還是 `68167a1f2823292ea7acaaa8d7278bca0df49e15`）
- 頭：`claude/wip-knife-groups-1223`，最新提交見 hourly/草稿PR.md
- 什麼時候開（協調席 12-23 01:26 定）：沒有人在排隊，而且 40 個名額裡空出 30 格以上；開之前再核 #1038 的 head
- 標題：`ci: the Linux knives in as many groups as their measured time asks for`

底怎麼查的：
- `aibd.yml`、`ci.yml` 的 `pull_request` 沒有限制底是哪條分支，會照樣啟動。
- 「要不要真的跑」只看底的提交到 PR 頭差哪些檔。用底版自己的判斷程式算過：`rust_ci=true`，會真的跑。
- 兩種底合併出來的樹一模一樣，所以刀數都是 15,072，選 27 那條，差異只剩 9 個檔。
- 取消舊工作是按 PR 號分的，新 PR 不會取消 #1038 或別人的。
- `cloud-host` 那支也會因為 `aibd.yml` 有改而判斷「要跑」；草稿上它的 macOS 格照規定不真的跑。

開的指令（說明存成 body.md）：
```
gh api repos/ez2app/ez2-aib/pulls -f title='ci: the Linux knives in as many groups as their measured time asks for' -f head=claude/wip-knife-groups-1223 -f base=claude/relay-auto-continue-1222 -F draft=true -F body=@body.md
```

第一輪只看：55 組有沒有照 28 個啟動、每組的分法指紋一樣、最後一格「全部 55 組 該跑=15072」對得起來。

--- body.md 從下一行開始 ---
Before: the Linux knives ran in fourteen cells set by hand. The whole round needs about 144 hours of computer time, so most cells were cut at their 300-minute limit. In one round 5,297 of 15,072 knives were never reached, and that looked much the same as a knife that did not bite.

After: the number of groups is worked out from measured times, 55 today, 14 at once in this first round and 28 later (one number in the workflow), the longest planned at under 2 h 40 min. Every group and the last job say how many knives should run, ran, bit, did not bite, could not be judged and were not reached, with their names. "No time" is another red than "a hole", and a group still waiting for a computer is said to wait. Only the red groups need to be run again.

`aib-xtask knife-groups` weighs each knife script, cuts long ones into parts and gives every job the same plan.

How: a part is the script with the other parts' knives left empty, and it is used only if aib-knife's own parser reads exactly that part's knives from it. At the end of a group each command is run once more with no knife in; what bit on a command that is red by itself does not count. Results are counted only for the same commit, tree, pull request head, `RUSTFLAGS` and plan. To change how many groups run at once, change `max-parallel` in `aibd.yml`.

Files: `aibd.yml`, `knife-secs-refresh.yml`, `xtask/knife-times.tsv` (new), `xtask/src/knife_groups.rs` (new), `xtask/src/main.rs`, `xtask/knives/knives-knife-groups.sh` (new, 21 knives for this tool), and the two knife files named below. aib-knife, the product, its tests and all other knives are not changed.

Checked before opening: `cargo test -p aib-xtask` (279 pass), clippy with warnings as errors for Linux, Windows and macOS targets, the tool's own 21 knives all bite, and a small real run of 52 knives adds up.

Also here, so that the first round is worth its time: fourteen knives in `knives-r40-chat-b58db.sh` and `knives-r40-shell-39ac5.sh` named their file with `../`, which aib-knife refuses, so they were never run. They name it inside the tree now; the texts and tests are the same. Three knives (CK607, CK608, CK609) cannot bite on a computer that is on UTC, as GitHub's are, so those three alone run on a zone eight hours ahead (`# knife-zone:` on the line above them, `xtask/ci/knife-zone.sh`), and all others stay on UTC. All sixteen bite here.

Not checked yet: the whole workflow on GitHub, which is what this draft is for, and running only the red groups again. The times of 92 parts are estimates. A result here means "bit on GitHub's Linux" and does not stand in for a run on a Mac.

Draft only, not to be merged. It is on top of #1038.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
