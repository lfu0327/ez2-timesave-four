# 交接：GitHub 跑刀自動分組（12-23 14:55）

下一個 AI 只看這份就能接手。這條線原來是「草稿 PR」，舊事見 HANDOVER-草稿PR-1222.md。

## 先看這裡：下一個 AI 怎麼接手
**一句話總結：** 工具寫好、本機測過、程式已備份到 git；只差在 GitHub 上真的跑第一次，現在在等名額。

1. 拿程式：`git fetch origin claude/wip-knife-groups-1223`，提交要是 `12ab0401e6b2ee11596dd6950444a1dcd920f5b5`。
2. 看名額（只讀）。03:53 是 26 格在跑、0 格排隊、空 14 格。剩下的刀格每格最多 300 分鐘：uiux 那 13 格約 05:15–05:30 到時間，那時空 27 格；#1038 的 13 格約 05:45 開始陸續到時間，所以約 05:45 才夠 28 格：
   `for s in in_progress queued; do gh api "repos/ez2app/ez2-aib/actions/runs?status=$s&per_page=50" --jq '.workflow_runs[].id'; done | sort -u | while read i; do gh api "repos/ez2app/ez2-aib/actions/runs/$i/jobs?per_page=100" --jq '.jobs[]|select(.status!="completed")|.status'; done | sort | uniq -c`
> **12-23 13:35：草稿 PR #1041 開好了**，提交 `12ab0401e6b2ee11596dd6950444a1dcd920f5b5`，同時 28 組，執行編號 51257538491，該跑 15,072 把。上面第 1、2 步和下面第 3、4 步已做完，從第 5 步接。第一輪跑完前不要推這條分支，一推就整輪重來。

3. **沒有人排隊，而且在跑的不超過 12 格（28 格以上空著；不超過 10 格更好）**，才開草稿 PR。開之前核 #1038 的 head 還是 `68167a1f2823292ea7acaaa8d7278bca0df49e15`；不是就先停，問協調席。估約 05:45。
4. 開的標題、底、說明都在 PR-knife-groups-draft-body-1223.md（公開倉 handover/ 裡也有一份）。
5. `knives-14-threads` 這類真的沒咬的會照實寫「有洞」，不要當成分組壞掉。第一輪只看三件事：有沒有 55 組、同時不超過 28、最後一格寫「該跑=15072」而且對得起來。
6. 有 1 到 2 組超過 2 小時 38 分不算壞，離 300 分鐘上限還遠。有組寫「時間不夠」，就用 `knife-groups learn` 拿這輪的結果更新時間表。

**不能做：** 不合併、不強推、不貼標籤、不轉待審、不取消或重跑別人的工作、不推 #1036 和 #1038 的分支。#1036 的刀已經跑完，但一推就整輪重跑，會占掉名額。

**這條線全部的分支（遠端都在）：**

| 分支 | 提交 | 是什麼 |
|---|---|---|
| `claude/wip-knife-groups-1223` | `12ab0401e6b2ee11596dd6950444a1dcd920f5b5` | 跑刀分組，草稿 PR #1041 |
| `claude/wip-env-disk-fix-1223` | `3ad8c4b5fa53bde4416c8a96d4bc19281300840c` | #1036 審查後的 4 處修正，沒開 PR，審過才合到 #1036 |
| `claude/project-thread-6dphrc` | `a3a081a7e9ada8fa4663320057b930bd46522abd` | 環境檢查，草稿 #1036，等席審和真 Mac |
| `claude/project-thread-6dphrc-lease` | `54e869af70d8685e717f878fdc0fa0177ca3ca14` | 舊測試一行，27 已收，備用 |
| `claude/project-thread-6dphrc-fips204` | `46a6d33f4ae764f67aa1b1807a2b5cf1fc9f0a49` | 升套件，跟 #1037 重複，等 Andy 說可以刪 |

## 要做到什麼
Andy 12-23 00:32：「目前aib 在mac 自已在 git跑刀時，會一直撞最高上限，所以一定要分組跑」。00:40：「告訴所有ai，原aib 在git 跑刀測一定要分刀，不然一定撞git上限」。

原因：原本 Linux 固定 14 格、每格上限 300 分鐘，整輪要約 116～144 小時，一定跑不完。#1038 在 05f4a215 那輪，15,072 把裡有 5,297 把根本沒跑到。

## 現在在哪
- 倉 `ez2app/ez2-aib`，分支 `claude/wip-knife-groups-1223`，提交 `12ab0401e6b2ee11596dd6950444a1dcd920f5b5`，底是 27 最後提交 `68167a1f2823292ea7acaaa8d7278bca0df49e15`。
- 這是備份分支，**沒有開 PR**。推完查過：0 個工作被啟動。
- **還沒在 GitHub 上真的跑過。** 等名額空出來才開草稿 PR，條件在最上面。永不合併。

## 做了什麼
動 9 個檔，刀引擎 `crates/aib-knife`、產品、原有測試都沒動：
- `xtask/src/knife_groups.rs`：工具 `aib-xtask knife-groups`，四個指令
  - `plan`：讀刀檔和時間表，自動排組。今天是 **55 組**，965 份，最長預計 2 小時 38 分。
  - `run`：跑一組。長刀檔切成幾份：把別份的刀行清空成空行，再用引擎自己的讀法核對，讀出來要剛好是這一份的刀，不然不切。
  - `report`：對總數。`learn`：從結果更新時間表。
- `xtask/knife-times.tsv`：量到的時間。沒量過的先多抓三分之一。
- `.github/workflows/aibd.yml`：先排組，再同時跑最多 28 組（改 `max-parallel: 28` 這一行就好），最後一格對總數。
- `.github/workflows/knife-secs-refresh.yml`：每週一更新時間表。
- `xtask/knives/knives-knife-groups.sh`：工具自己的 21 把刀。
- `xtask/src/main.rs`：接上指令。
- `crates/aibd/knives/knives-r40-chat-b58db.sh`、`knives-r40-shell-39ac5.sh`：14 把刀的路徑原本寫成 `../`，引擎不收、從來沒跑過，改成倉內的寫法。刀的字和測試沒變。
- `xtask/ci/knife-zone.sh`：換電腦本身的時區再換回來。CK607、CK608、CK609 三把在 UTC 的電腦上怎麼跑都咬不到，只有它們換成台北時區跑（刀檔那一行上面寫 `# knife-zone: Asia/Taipei`），其他刀照舊在 UTC，全球用戶會遇到的時區錯才看得到。只設 `TZ` 不夠，CK609 還是咬不到。

## 為什麼這樣設計
- **三種紅分開說：** 「有洞」是沒咬住；「跑不成」是下刀前就紅；「時間不夠」是沒跑到。第三種也是紅，但不是洞。
- **每組結尾再查一次：** 組尾不下刀再跑一次，紅的那條指令底下的刀都不算。
- **只重跑紅的組：** 同一個提交、樹、PR 頭、RUSTFLAGS、分法才算同一輪；差一個就一把都不沿用。映像版本只記錄。
- **每個工作都自己重算一次分法**，跟第一格的指紋不同就停，不會有刀掉在兩組中間。
- 結果只能寫「GitHub 的 Linux 上咬到」，**不能拿來省 Mac 的刀**。

## 怎麼編、怎麼測
```
git fetch origin claude/wip-knife-groups-1223 && git checkout 12ab0401e6b2ee11596dd6950444a1dcd920f5b5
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
- 工具自己的 21 把刀全咬到。刀的定位 19,336 把、0 個壞。
- 真刀小試跑：5 份、52 把，含 3 個對照刀、頁面刀和切開的刀檔。52 把全咬到，組尾複查全綠，總數對得起來。
- 讀 `aibd.yml` 的三支 Python 測試都過；流程檔裡每段 bash 語法過。
- 估的跟真的比：整體 64.5 對 64.9 小時。
- 受影響的刀清單在內部資料夾。

## 踩過的坑
- 刀檔的字串不能真的換行，讀法會說引號沒關。要用 `$'...\n...'`。
- 刀改完會「沒用到的變數」就編不過，變成沒倒。替換的那行要讓變數還有人用。
- 一定要加 `RUSTFLAGS="-D warnings"`，不然咬到的刀在 GitHub 上可能編不過。
- 切刀檔以後，刀的編號會變、行號不會。所以對帳用行號。
- 看 GitHub 的刀格紅了，先分三種：沒咬、跑不成、沒跑到。#1036 第 2 格 12-23 01:34 紅，793 把其實全咬到，紅的是 3 把跑不成和 1 支滿 30 分鐘被停。
- 改總數或名單後，用 `git merge-tree --write-tree` 比兩種底合併出來的樹，一樣就代表刀數一樣，不用真的跑。
- `jobs` 清單裡也有 macOS 的格子，只能認 `(Linux, `。

## 補驗（12-23 02:50）
- 14 把舊刀加 CK607、CK608，在台北時區下 16 把全咬到。改成只有那 3 把換時區後又跑一次：3 把在台北時區咬到、旁邊 2 把在 UTC 咬到，跑完時區有換回來。
- 換時區會不會弄壞別的：整個工作區的測試（`aib-lease` 沒跑）在台北時區跑過，過 9,800 多項；紅的 23 項換回 UTC 一樣紅，沒有一項是時區造成的，都是雲端少了 ssh、用 root 跑這類原因。
- 分組重算還是 55 組、15,072 把。

- #1036 最後一輪的 14 格 03:26 跑完：咬到 10,067 把，11 格滿 300 分鐘被停。舊的分法每一輪都會這樣，這就是要分組的原因。

## 沒驗證的
- GitHub 上的整個流程，包括 55 格同時排、結果檔上傳下載。
- 「只重跑紅的組」：GitHub 說明說可以留住前一次的結果，我們的歷史裡只有整輪重跑，沒看過實例。
- 時間表是舊幾輪量的，有 92 份是估的；第一輪可能有一兩組超過 2 小時 38 分，離 300 分鐘上限還有空間。
- 真的 Windows、Mac 上執行。

## 在等誰
- GitHub 名額：沒人排隊、空出 28 格以上（30 更好）就開草稿 PR（協調席定）。
- Andy：#1036 的席審和真 Mac 測試，沒有急。

## 下一步的第一個指令
`gh api "repos/ez2app/ez2-aib/actions/runs?branch=claude/wip-knife-groups-1223" --jq .total_count`，應該是 0。名額夠了就照 handover/PR-knife-groups-draft-body-1223.md 開草稿 PR（底用 `claude/relay-auto-continue-1222`，查過刀數一樣是 15,072），再看第一輪每組的 `KNIVES-GROUP` 那行。第一次只看有沒有照組啟動、總數對不對，不取消任何人的工作。
