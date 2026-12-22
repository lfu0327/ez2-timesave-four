# 交接（公開版）：環境檢查與舊測試的兩張草稿 PR

**這是公開版，完整版在專案資料夾。** 2026-12-22，台北時間。

## 0. 接手的人先做這幾步
1. 對三條分支有沒有被動過，編號要跟第 2 段一樣：
   ```
   git ls-remote https://github.com/ez2app/ez2-aib 'claude/project-thread-6dphrc*'
   ```
2. 看 #1036 的 Linux 刀格。只看，不重跑、不取消、不推：
   ```
   gh api "repos/ez2app/ez2-aib/commits/f0da299ef91324199118652aa0b2ca55db2652b7/check-runs?per_page=100" --jq '.check_runs[]|select(.name|test("Linux"))|[.name,.status,.conclusion]|@tsv'
   ```
3. 看別條線有沒有工作在排隊，要數到格，不能只看整輪的狀態：
   ```
   for s in queued in_progress; do gh api "repos/ez2app/ez2-aib/actions/runs?status=$s&per_page=100" --jq '.workflow_runs[]|select(.head_branch|startswith("claude/project-thread-6dphrc")|not)|[.id,.name,.head_branch]|@tsv'; done | sort -u | while IFS=$'\t' read -r id n b; do c=$(gh api "repos/ez2app/ez2-aib/actions/runs/$id/jobs?per_page=100" --jq '[.jobs[]|select(.status=="queued")]|length' </dev/null); echo "$c 格在排隊  $b  $n"; done
   ```
4. #1036 第一批刀格結束，而且 #1027、#1035、#1037、#1038 都沒有格在排隊，才開第二張草稿 PR。#1038 優先。標題用該分支的提交標題，底 `base/r40-ui-same`，一開始就是草稿；內文在完整版的附件。
5. 不推 #1036 的分支（會取消它正在跑的整輪）、不貼標籤、不轉成待審、不合併。
6. 在 Linux 跑整包測試之前，先有 `-lease` 那條分支的修正。

## 1. 一句話
兩份補丁要開成 ez2app/ez2-aib 的草稿 PR。#1036（環境檢查）已開，自己的 Windows 錯都修完，在等 Linux 的刀格；舊測試那一行的分支已推，PR 還沒開。

## 2. 分支和提交
底都是 `base/r40-ui-same` = `902a4b0322d2a2d55efef4e4f63c5b4a033dd9d6`。

| 什麼 | 分支 | 提交 | PR |
|---|---|---|---|
| 環境檢查 env-check、suite-run | `claude/project-thread-6dphrc` | `f0da299ef91324199118652aa0b2ca55db2652b7` | #1036 草稿 |
| 舊測試一行 | `claude/project-thread-6dphrc-lease` | `54e869af70d8685e717f878fdc0fa0177ca3ca14` | 還沒開 |
| 升 fips204（重複） | `claude/project-thread-6dphrc-fips204` | `46a6d33f4ae764f67aa1b1807a2b5cf1fc9f0a49` | 不開，用 #1037 |

這個倉的 `patches/env-suite-1222-r1` 落後 #1036 兩個提交，以 #1036 為準。`patches/lease-kill-1222-r1` 和舊測試分支內容相同。

## 3. 三次推送各修了什麼
1. `0520d3a3`：補丁本體。
2. `d678e6c9`：Windows 編不過。`env_check.rs` 有 4 個函式只有別的平台用到，改成「該平台和測試時才編」，行為沒變。
3. `f0da299e`：Windows 上 `suite_run` 5 支測試紅。加 2 支測試、3 把刀，刀從 74 變 77。

那 5 支有兩個原因：
- 測試給的根路徑帶著 Windows 的長路徑前綴，cargo 印的沒有。工具靠路徑認測試程式，認不出來就算「沒跑到」。5 支都中。現在正式指令和測試用同一個函式。
- 說明文件測試的名字在 Windows 用反斜線，名單的一行就不可能同時對上三個系統。其中 2 支也中。這是產品的錯，現在一律用 `/`。

兩個都是往「多報沒跑」錯，沒有把紅的說成綠的。

## 4. 5 處誤判怎麼找到的
程式審查之後，做補丁的那條線拿 `suite-run` 真的跑整包（505 個目標、9,760 支），用兩道對照抓：測試程式自己印的總數，和 cargo 自己說的成敗。5 處（T1、T2、T3、T5、T6）全是多報，沒有漏報，都已在 `0520d3a3`。逐條見 `design/REVIEW-env-disk-code-ai-1222-r1.md`（分支 `claude/project-thread-2cso38`）。

## 5. 為什麼拆成三張，還有別的理由
- **拆三張：** 舊測試那一行很急又很小，要能單獨先收；環境檢查五千多行，審得慢；動到 `aib-lease` 會讓它的舊收據不能沿用，不該連累新功能；升套件是第三方的事，底也不同。代價是 #1036 自己沒有舊測試的修正。
- **不叫編譯器別唸沒用到的函式：** 那樣以後真的沒人用的也看不到。
- **只改說明文件測試的名字：** 別的測試印的反斜線可能是它要測的內容。
- **網路路徑保留前綴：** 拿掉會指到別的地方。
- **分批跑、root、`--early` 永遠不回 0：** 那些結果不能當換版憑證。

## 6. 跟 #1037 重複的來由
`cargo-audit` 紅是 `fips204` 0.5.0 的公告（RUSTSEC-2026-0682），main 本來就紅。兩條線同時動手，#1037 建立和我們的提交只差 12 秒。開 PR 前比對，內容一字不差，所以留 #1037。**教訓：main 本來就紅的，動手前先看有沒有別人開的 PR，並說一聲。**

## 7. 試過又放棄的做法
| 做法 | 為什麼放棄 |
|---|---|
| 兩張 PR 一起開 | CI 名額共用，一張約 22 格，會讓別條線排隊 |
| 用 `cargo check --tests` 當 Windows 檢查 | 看不出正式程式裡沒人用的函式。改用 clippy 加 `--all-targets -- -D warnings` |
| 升到 fips204 0.5.2 | 0.5.1 就修好公告，少動一點 |
| 在 #1036 順手修底版的紅 | 別條線在修，重複修會打架 |
| 用環境變數 `CARGO_TARGET_DIR` 換輸出夾 | `suite_run` 的測試會另外叫 cargo，共用就假紅。改用 `--target-dir` |

## 8. 驗過什麼、沒驗什麼
| 系統 | 驗過 | 沒驗 |
|---|---|---|
| Linux | 雲端 root：最後一版相關測試 49 過；77 把刀都咬到過，最後一版只重跑新加的 3 把和對照 | 一般帳號；用一次跑完的方式跑整包 |
| Windows | GitHub 的 Windows：`aib-xtask` 280、`aib-knife` 101 全過 | 真人的電腦、77 把刀、用 suite-run 真跑整包 |
| macOS | 只有交叉語法檢查 | **全部**：測試和 77 把刀都要在真的 Mac 跑 |

- **草稿 PR 上的 macOS 綠燈是空的**：那幾格改到 Ubuntu，只印「this cell is not run」就通過。
- 舊測試那一行：隔離空間重現過改前改後，整個 `aib-lease` 103 項全過，只在一台雲端 Linux。
- `aib-xtask` 在 Linux 記的支數比 Windows 多，推測是只在 Unix 編的測試，沒有逐支對過。
- 合併試算：兩條分支跟 #1035、#1037、#1038 都沒有文字衝突；合完沒有編過。

#1036 還紅的都是底版帶來的：`docs`（另一條線在修，細節在完整版；`smoke`、`fresh-machine` 跟著它紅）、`cargo-audit`（#1037 修）、Windows 上 `aibd` 的 3 支（#1038 修）。

## 9. 刀格跑完怎麼判讀
同一個底的 #1027，Linux 14 格全紅，其中 12 格是跑滿 300 分鐘被停，所以 #1036 預期也是。這 14 格不含我們的 77 把刀。只看有沒有**新的**紅；沒跑到的不能寫成過。

## 10. 審查
都是另外的 AI 審的，不是專案自己的審查席。設計兩份要改，改完才寫程式；程式審有 6 條必改，都在 `0520d3a3`；舊測試一行可過，沒有必改。真跑後的修正和兩個 Windows 修正沒有再請人審。R8、R17 的獨立審查還沒做。

舊測試那支另有幾個輕的待改，細節在完整版。

## 11. 踩過的坑
- 沒有 `-lease` 那個修正的分支，不要在 Linux 跑 `aib-lease` 的 `tests/run.rs`，包括 `cargo test --workspace`，會停到不相干的程式。細節在完整版。
- 只改 PR 說明不會重跑刀；推提交會取消正在跑的整輪。

## 12. #1036 還要改的兩處
等它現在的 Linux 刀跑完才改，兩處一次推，考題和刀一起補：
1. `crates/aib-knife/src/room.rs` 的 `before()`：可用空間剛好等於下限也放行。改成要大於，跟跑刀引擎的磁碟檢查同一條線。
2. `xtask/src/suite_run.rs` 的分組：第一個執行檔很小時，下一組會直接跳到 40 個。改成每次最多長兩倍。

## 13. 等維護者決定
| 問題 | 建議 | 優點 | 缺點 |
|---|---|---|---|
| 在真的 Mac 跑兩張的測試 | 做 | 補上唯一沒測的系統 | 會佔那台電腦一段時間 |
| 刪重複的 fips204 分支 | 刪 | 少一條會搞混的分支 | 幾乎沒有 |
| 請專案自己的席審兩張 | 做，先審舊測試 | 收了以後 Linux 才能放心跑整包 | 要佔席的時間 |
| 「測試需要什麼環境」的名單逐行點頭 | 要 | 沒有人能把真的紅藏進環境問題 | 慢一點 |

Mac 上要跑的：
```
cargo test -p aib-xtask -p aib-knife --locked && bash xtask/knives/knives-env-suite.sh   # claude/project-thread-6dphrc
cargo test -p aib-lease --locked                                                          # claude/project-thread-6dphrc-lease
```

## 三行（R21）
- 真跑：第 8 段列的，一台雲端 Linux，加上 GitHub 的 Windows。
- 只讀：設計和審查紀錄。
- macOS 沒跑；Windows 只有 GitHub 的電腦。
