# 交接：把 aib 的 Python 換成 Rust（公開版）

這是公開版；完整版在專案資料夾，待修的弱點細節只寫在那裡。第三版，寫於 2026-12-22 18:23（台北），取代 16:48 那版。

## 接手的人先做這幾步
1. 拿程式，最上面應該是 `577376bc…` 或更新的：
   ```
   git clone https://github.com/ez2app/ez2-aib && cd ez2-aib
   git checkout claude/python-to-rust-80heg2 && git log --oneline -5
   ```
2. 確認是綠的（要 Node 22.15 以上）：`cargo test -p aib-test --locked`，應該 122 項全過。
3. 讀 `crates/aib-test/README.md`（對外的約定，別的程式已經照它做，要改先講）。
4. 拿完整版和它的附件，照附件的 13 項修。每一項先寫成會紅的考題，再修，再加一把刀。
5. 照下面「下一步」往下做。

## 1. 一句話
找出 aib 2.0 必要的 Python，換成 Rust。第 1 批換好；第 2 批寫好沒接線；第 3 批第一支寫好沒接線；Rust 版 `aib test` 能跑，但**「可以沿用」還不能真的用**，只能顯示。大約 84%（自己估的）。

從 16:48 到現在：
- 第二次、第三次審查找到的錯誤沿用（11 種、19 種）和 2 種強制關閉的情況，都修了、都有考題。
- `aib test` 重新設計：改用機器跑的表來查漏，而且不再寫專案裡任何檔。
- 第四次審查：做法對，但表還有漏縫，有 13 項待修，還沒動手。
- `docs_only.py` 的 Rust 版寫好。

## 2. 目標和決定
- 2.0 要能只靠 Rust 建、測、發佈，Mac、Windows、Linux 都能跑。
- 只換 2.0 必要的；其他的只記錄。舊檔現在不刪、不補，重發最新版時再一起處理。
- 例外一：`aib test` 可以放**一支小 JS** 進 Node 測試裡（已做）。
- 例外二：PHP 測試也可以放**一支小 PHP 檔**（17:22 准的），條件和 JS 一樣：只准一個小檔、只記讀過什麼、判斷全部留在 Rust、要過安全審查、看不出來的一律真的跑。**還沒開工**，排在 Node 穩了、第 2 批接好之後，含 WordPress。
- Python 不准放，每次全跑。

## 3. 分支和提交（18:20 用 git ls-remote 對過）
| 倉 | 分支 | commit |
|---|---|---|
| ez2app/ez2-aib | `claude/python-to-rust-80heg2` | `577376bc2f3c8187a4adfe2c2f0eac2b38c2011d` |
| 基底 | `base/r40-ui-same` | `902a4b0322d2a2d55efef4e4f63c5b4a033dd9d6` |

沒有開 PR。這次多的三顆：`d70b936f` 補第二次審查；`a1f0bcbb` 重新設計、補第三次審查；`577376bc` docs_only 的 Rust 版（半成品：沒接線、沒有刀）。

## 4. 已做完的
全倉 978 支 `.py`、約 33.9 萬行；2.0 必要的 17 個檔、4,545 行。

| 批 | Python 檔 | 狀態 | Rust 位置 |
|---|---|---|---|
| 1 | scripts/check-ip-literals.py | 換好、已接線 | `xtask/src/ip_literals.rs` |
| 1 | scripts/check-hide-words.py | 換好、已接線 | `crates/aib-public-leak/src/hide_words.rs` |
| 1 | tests/test_check_hide_words.py | 換好 | `crates/aib-public-leak/tests/hide_words.rs` |
| 2 | scripts/aibd-api-smoke.py、scripts/aibd-sessions-smoke.py | 寫好、沒接線 | `crates/aib-verify/src/smoke.rs` |
| 2 | 上面兩支的測試 | 寫好、沒接線 | `crates/aib-verify/tests/smoke.rs` |
| 3 | aib/tools/release/docs_only.py | 寫好、沒接線、沒有刀 | `xtask/src/docs_only.rs` |
| 3 | aib/tools/release/ci_catchup.py 和 test-ci-catchup | 沒動 | |
| 3 | test-ci-concurrency、test-ci-macos-capacity | 沒動 | |
| 3 | aib/tools/verify/prepr.py、tests/test_aib_prepr.py | 沒動 | |
| 3 | aib/tests/test-invisible-chars-d07f9-1021.py | 沒動 | |
| 4 | scripts/knife.py、scripts/knife-build.py | 沒動，等換版後 | |

怎麼驗的（全部只在雲端 Linux）：
- 第 1 批：IP 檢查新舊各跑 160 萬筆，0 不同；推送前擋字比 81 段真實歷史，0 不同（71 段太大的沒比）。
- 第 2 批：同一支真的 aibd，新舊兩種試跑答案一樣；另有 14 項測試。
- 第 3 批 docs_only：舊的 29 項檢查全過；亂數 1,080 題新舊比，0 不同。aib-xtask 全部的測試這次沒重跑。
- `aib test`：122 項在 Node 22 全過，要叫 Node 的在 Node 24 也過；61 把刀都咬（其中一把修好後單獨重跑）。`knife-anchors` 0 個問題。

### `aib test` 的做法
測試讀過的東西都沒變才沿用上次的綠，看不出來的一律真的跑。
- `hook/record.cjs` 只負責記下讀了什麼（名字和雜湊），不判斷。所有判斷在 Rust。
- `src/decide.rs` 是唯一能說「可以沿用」的地方。發佈等級根本不問它，全部真的跑。
- 測試改了專案的檔：報紅、留在原樣，原內容放在帳本旁邊並說在哪，不再自動放回。
- `tests/matrix.rs`：1,074 種讀檔寫法 × 25 種改動，拿沒掛記錄的 Node 當答案，判錯 0。
- `tests/surface.rs`：Node 約 3,300 個名字，每個都要有著落；新版多的名字算看不出來（還有幾類名字沒算進去）。
- 快慢（小專案）：第一輪約是直接跑的 2 到 2.5 倍，第二輪和直接跑差不多或快一點；測試越久省越多。

### 三次審查找到的，狀態
| 哪一次 | 找到 | 狀態 | 考題 |
|---|---|---|---|
| 第一次 | 約 55 種錯誤沿用 | 都修了（`182c8cdd`） | `tests/review.rs`、`tests/outcome.rs` |
| 第二次 | 11 種，加 1 個收拾問題 | 都修了（`d70b936f`） | 同上 |
| 第三次 | 19 種，加 2 種強制關閉 | 都修了（`a1f0bcbb`），其中幾種旁邊又找到新的 | 同上，後段 |
| 第四次 | 13 項 | **都還沒修** | 要先寫 |

逐項的表在完整版。

## 5. 做到一半的
- `aib test`：第四次審查的 13 項和表的漏縫。在補好、再審過之前：「可以沿用」只顯示，照樣真的跑。
- `docs_only`：缺刀和接線。第 2 批：缺接線。

## 6. 沒驗過的
- Mac、Windows 都沒編、沒跑過。草稿 PR 的 Mac 綠燈不算證據。
- 第 1 批沒有獨立審查。審查都是 AI 做的。
- 真的用戶專案沒試過。

## 7. 限制和踩過的坑
- 雲端 Linux 上不要跑 `crates/aib-lease` 的 `tests/run.rs`，它會停掉所有程式。
- 倉規 R1：不准新增或改 `.py`，只准刪。
- 刀檔的原字、新字各在一行；函式裡的路徑只能用 `$1`–`$9`。
- `NODE_TEST_CONTEXT` 是空字串和沒設不一樣，空字串會讓 Node 的 `run()` 跳過不跑。
- Node 22 的 `require.resolve` 不經過模組掛勾。
- 放棄過的：照規則猜會試哪些檔名（改記同名開頭的檔）；自動還原被測試改到的檔（可能蓋掉人剛改的）；一種一種補漏洞（改用表）。
- **為什麼 Python 不准放小檔**：要一樣做就得留一支 `.py`，和目標相反。
- **`knife.py` 為什麼最後換**：一千多個檔提到它，換版前正在用它跑刀，中途換等於換量尺。

## 8. 下一步
1. 修第四次審查的 13 項，補表，再加一張「寫檔」的表，找新的 AI 再審一次。
2. `docs_only` 補刀、對照刀。
3. 第 2 批接線：`aibd-release.yml`、`xtask/src/release_wf.rs`、`xtask/src/docs_only_ci.rs`，加刀。先跟管發佈的那條線說。
4. 第 3 批剩的 7 個檔。
5. 第 1 批補對照刀、獨立審查；看 GitHub 排隊再開草稿 PR。
6. PHP 小檔（含 WordPress）。
7. 第 4 批等換版。
8. 1.x 才用的 Python 分組記錄，和值得升級的舊功能清單，都還沒寫。

## 9. 要維護者決定的（都不急）
| 題 | 建議 | 優點 | 缺點 |
|---|---|---|---|
| 1.x 才用的 Python：逐支改寫或跟 1.x 一起退 | 一起退，挑有用的升級 | 省掉大量改寫 | 退之前 1.x 還要靠 Python |
| 要升級哪些舊功能 | 等清單列好再挑 | 看得到好壞再選 | 現在還不能選 |

## 10. 別人在動、不能碰
帳號接力（#1035）、環境檢查（#1036）、下一次換版的檔。`Cargo.toml`、`Cargo.lock`、`xtask/src/main.rs`、`xtask/src/deps.rs` 別條線也改到，合的時候要手動併。
