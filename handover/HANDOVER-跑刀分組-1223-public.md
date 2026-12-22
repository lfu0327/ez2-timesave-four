# 交接：GitHub 跑刀自動分組（12-23 01:17）

下一個 AI 只看這份就能接手。這條線原來是「草稿 PR」，舊事見 HANDOVER-草稿PR-1222.md。

## 要做到什麼
Andy 12-23 00:32：「目前aib 在mac 自已在 git跑刀時，會一直撞最高上限，所以一定要分組跑」。00:40：「告訴所有ai，原aib 在git 跑刀測一定要分刀，不然一定撞git上限」。

原因：原本 Linux 固定 14 格、每格上限 300 分鐘，整輪要約 116～144 小時，一定跑不完。#1038 在 05f4a215 那輪，15,072 把裡有 5,297 把根本沒跑到。

## 現在在哪
- 倉 `ez2app/ez2-aib`，分支 `claude/wip-knife-groups-1223`，提交 `5188a7cae3f3f82b52055ad521ec17bb3cb41c1a`，底是 27 最後提交 `68167a1f2823292ea7acaaa8d7278bca0df49e15`。
- 這是備份分支，**沒有開 PR**。推完查過：0 個工作被啟動。
- **還沒在 GitHub 上真的跑過。** 要等 #1038 的整套測試和 Windows 格跑完，由協調席通知才開草稿 PR。永不合併。

## 做了什麼
只動 6 個檔，刀引擎 `crates/aib-knife`、產品、原有測試和刀檔都沒動：
- `xtask/src/knife_groups.rs`：工具 `aib-xtask knife-groups`，四個指令
  - `plan`：讀刀檔和時間表，自動排組。今天是 **55 組**，965 份，最長預計 2 小時 38 分。
  - `run`：跑一組。長刀檔切成幾份：把別份的刀行清空成空行，再用引擎自己的讀法核對，讀出來要剛好是這一份的刀，不然不切。
  - `report`：對總數。`learn`：從結果更新時間表。
- `xtask/knife-times.tsv`：量到的時間。沒量過的先多抓三分之一。
- `.github/workflows/aibd.yml`：先排組，再同時跑最多 28 組（改 `max-parallel: 28` 這一行就好），最後一格對總數。
- `.github/workflows/knife-secs-refresh.yml`：每週一更新時間表。
- `xtask/knives/knives-knife-groups.sh`：工具自己的 18 把刀。
- `xtask/src/main.rs`：接上指令。

## 為什麼這樣設計
- **三種紅分開說：** 「有洞」是沒咬住；「跑不成」是下刀前就紅；「時間不夠」是沒跑到。第三種也是紅，但不是洞。
- **每組結尾再查一次：** 組尾不下刀再跑一次，紅的那條指令底下的刀都不算。
- **只重跑紅的組：** 同一個提交、樹、PR 頭、RUSTFLAGS、分法才算同一輪；差一個就一把都不沿用。映像版本只記錄。
- **每個工作都自己重算一次分法**，跟第一格的指紋不同就停，不會有刀掉在兩組中間。
- 結果只能寫「GitHub 的 Linux 上咬到」，**不能拿來省 Mac 的刀**。

## 怎麼編、怎麼測
```
git fetch origin claude/wip-knife-groups-1223 && git checkout 5188a7cae3f3f82b52055ad521ec17bb3cb41c1a
export RUSTFLAGS="-D warnings"
cargo test -p aib-xtask --locked
cargo clippy -p aib-xtask --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings
cargo run -q --locked -p aib-xtask -- knife-groups plan --job rust --only-os unix,any > plan.tsv
cargo build --locked -p aib-knife   # 把 aib-knife、aib-xtask 複製到倉外再用
<倉外>/aib-xtask knife-groups run --plan plan.tsv --group 1 --runner <倉外>/aib-knife --results linux-1-a1.tsv --stop-mins 60
<倉外>/aib-xtask knife-groups report --plan plan.tsv linux-*.tsv
```

## 結果和證據
- `aib-xtask` 測試 277 + 1 項全過；格式過；clippy 在 Linux、Windows、Mac 三個目標都 0 警告（Windows 和 Mac 只檢查能不能編，沒真的跑）。
- 工具自己的 18 把刀全咬到。刀的定位 19,336 把、0 個壞。
- 真刀小試跑：5 份、52 把，含 3 個對照刀、頁面刀和切開的刀檔。52 把全咬到，組尾複查全綠，總數對得起來。
- 讀 `aibd.yml` 的三支 Python 測試都過；流程檔裡每段 bash 語法過。
- 估的跟真的比：整體 64.5 對 64.9 小時。
- 受影響的刀 291 把，清單在內部資料夾。

## 踩過的坑
- 刀檔的字串不能真的換行，讀法會說引號沒關。要用 `$'...\n...'`。
- 刀改完會「沒用到的變數」就編不過，變成沒倒。替換的那行要讓變數還有人用。
- 一定要加 `RUSTFLAGS="-D warnings"`，不然咬到的刀在 GitHub 上可能編不過。
- 切刀檔以後，刀的編號會變、行號不會。所以對帳用行號。
- `jobs` 清單裡也有 macOS 的格子，只能認 `(Linux, `。

## 沒驗證的
- GitHub 上的整個流程，包括 55 格同時排、結果檔上傳下載。
- 「只重跑紅的組」：GitHub 說明說可以留住前一次的結果，我們的歷史裡只有整輪重跑，沒看過實例。
- 時間表是舊幾輪量的，有 92 份是估的；第一輪可能有一兩組超過 2 小時 38 分，離 300 分鐘上限還有空間。
- 真的 Windows、Mac 上執行。

## 在等誰
- 協調席通知可以推正式分支、開草稿 PR（它等帳號登入接力說 #1038 跑完）。

## 下一步的第一個指令
`gh api "repos/ez2app/ez2-aib/actions/runs?branch=claude/wip-knife-groups-1223" --jq .total_count`，應該是 0。收到通知後開草稿 PR，底用 #1038 同一個，然後看第一輪每組的 `KNIVES-GROUP` 那行。
