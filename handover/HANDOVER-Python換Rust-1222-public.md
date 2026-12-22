# 交接：把 aib 的 Python 換成 Rust（公開版）

這是公開版；完整版在專案資料夾，有待修的弱點細節只寫在那裡。寫於 2026-12-22 16:48（台北）。

## 接手的人先做這幾步
1. `git clone https://github.com/ez2app/ez2-aib && cd ez2-aib && git checkout claude/python-to-rust-80heg2`
2. 確認是綠的（要 Node 22.15 以上）：`cargo test -p aib-test --locked`，應該 97 項全過。
3. 讀 `crates/aib-test/README.md`（對外的約定，別的程式已經照它做，要改先講）。
4. 看完整版的「做到一半的」，把那些例子先寫成會紅的考題（`crates/aib-test/tests/review.rs`），再修，再加一把刀。
5. 照下面「下一步」往下做。

## 1. 一句話
找出 aib 2.0 必要的 Python，換成 Rust。第 1 批 3 個換好；第 2 批寫好待接線；Rust 版 `aib test` 能用，還有少見情況待補。大約 77%（自己估的）。

## 2. 目標和決定
- 2.0 要能只靠 Rust 建、測、發佈，Mac、Windows、Linux 都能跑。
- 只換 2.0 必要的；其他的只記錄。舊檔現在不刪、不補，重發最新版時再一起處理。
- 唯一的例外：`aib test` 可以放**一支小 JS** 進 Node 測試裡。Python 用的不准，PHP 的還沒決定。

## 3. 分支和提交（16:47 用 git ls-remote 對過）
| 倉 | 分支 | commit |
|---|---|---|
| ez2app/ez2-aib | `claude/python-to-rust-80heg2` | `829f84cde3364f1c2998ab4acc834354cde0671d` |
| 基底 | `base/r40-ui-same` | `902a4b0322d2a2d55efef4e4f63c5b4a033dd9d6` |

沒有開 PR。

## 4. 已做完的
全倉 978 支 `.py`、約 33.9 萬行；2.0 必要的 17 個檔、4,545 行。

| 批 | Python 檔 | 狀態 | Rust 位置 |
|---|---|---|---|
| 1 | scripts/check-ip-literals.py | 換好、已接線 | `xtask/src/ip_literals.rs` |
| 1 | scripts/check-hide-words.py | 換好、已接線 | `crates/aib-public-leak/src/hide_words.rs` |
| 1 | tests/test_check_hide_words.py | 換好 | `crates/aib-public-leak/tests/hide_words.rs` |
| 2 | scripts/aibd-api-smoke.py、scripts/aibd-sessions-smoke.py | 寫好、沒接線 | `crates/aib-verify/src/smoke.rs` |
| 2 | 上面兩支的測試 | 寫好、沒接線 | `crates/aib-verify/tests/smoke.rs` |
| 3 | aib/tests/test-invisible-chars-d07f9-1021.py | 沒動 | |
| 3 | aib/tools/release/docs_only.py、ci_catchup.py | 沒動 | |
| 3 | test-ci-catchup、test-ci-concurrency、test-ci-macos-capacity | 沒動 | |
| 3 | aib/tools/verify/prepr.py、tests/test_aib_prepr.py | 沒動 | |
| 4 | scripts/knife.py、scripts/knife-build.py | 沒動，等換版後 | |

怎麼驗的（全部只在雲端 Linux）：
- 第 1 批：IP 檢查新舊各跑 160 萬筆，0 不同；推送前擋字比 81 段真實歷史，0 不同（71 段太大的沒比）。
- 第 2 批：同一支真的 aibd，新舊兩種試跑答案一樣；另有 14 項測試。
- `aib test`：97 項考題（Node 22 全部，Node 24 跑要叫 Node 的 58 項）；1.x 的 12 格（Node 版）全過；35 把刀全咬到。
- aib-xtask 266 項測試全過；`knife-anchors` 0 個問題。

### `aib test` 的做法
測試讀過的東西都沒變才沿用上次的綠，看不出來的一律真的跑。
- `hook/record.cjs` 只負責記下讀了什麼（名字和雜湊），不判斷。所有判斷在 Rust。
- `src/decide.rs` 是唯一能說「可以沿用」的地方。發佈等級根本不問它，全部真的跑。
- 記錄時**不認得的一律算看不出來**：Node 將來多了新的讀檔方法，結果是重跑，不是騙人。

補掉的三個舊的假綠燈：測試讀 `node:sqlite`；多出會先被載入的 `foo.js`；多出更近的 `node_modules`。考題是 `tests/node.rs` 的 `h1_`、`h2_`、`h3_`。

第一次審查找到約 55 種錯誤沿用，全部修在 `182c8cdd`：後來才有的模組、連結改指別處、檔案大小與權限、固定名字的暫存夾、子程式的特別參數、用戶自己的 `NODE_OPTIONS`、從別的門讀時鐘和亂數、假造的工作目錄、這台的狀態、兩個同時跑、沒跑到卻算綠、結果弄丟。考題在 `tests/review.rs` 和 `tests/outcome.rs`。

還原被測試改到的檔時，原本可能順著連結寫到專案外面，也修在同一顆：現在寫新檔再改名蓋過去、不跟連結走，而且只有確定是測試自己寫的才還原。考題 `nothing_outside_is_written_through_a_link`。

## 5. 做到一半的
第二次安全審查又找到十來種較少見的情況，還有一個強制關閉後的收拾問題，**有待修，細節在完整版**。在補好之前：「可以沿用」只當參考，照樣真的跑。

## 6. 沒驗過的
- Mac、Windows 都沒編、沒跑過。草稿 PR 的 Mac 綠燈不算證據。
- 快慢沒有正式量；小測試有可能沿用比直接跑還慢。
- 第 1 批沒有獨立審查。審查都是 AI 做的。

## 7. 限制和踩過的坑
- 雲端 Linux 上不要跑 `crates/aib-lease` 的 `tests/run.rs`，它會停掉所有程式。
- 倉規 R1：不准新增或改 `.py`，只准刪。
- 刀檔的原字、新字各在一行；函式裡的路徑只能用 `$1`–`$9`。
- `NODE_TEST_CONTEXT` 是空字串和沒設不一樣，空字串會讓 Node 的 `run()` 跳過不跑。
- Node 22 的 `require.resolve` 不經過模組掛勾。
- 放棄過的：照規則猜會試哪些檔名（改記同名開頭的檔）；用 git 狀態決定要不要還原（可能蓋掉別人正在改的）。
- **為什麼 Node 准一支小 JS、Python 不准**：要知道 Node 測試讀了什麼，只能在 Node 裡面聽。Python 要一樣做就得留一支 `.py`，和目標相反，所以 Python 測試每次真的跑。
- **`knife.py` 為什麼最後換**：一千多個檔提到它，換版前正在用它跑刀，中途換等於換量尺。

## 8. 下一步
1. 補第 5 節的，重考，重跑 35 把刀。
2. 讓掛了記錄的結果和沒掛的一樣；減少不必要的重跑。
3. 量快慢，寫進 README。
4. 第 2 批接線：`aibd-release.yml`、`xtask/src/release_wf.rs`、`xtask/src/docs_only_ci.rs`，加刀。
5. 第 1 批補對照刀、獨立審查；看 GitHub 排隊再開草稿 PR。
6. 第 3 批（先 docs_only）；第 4 批等換版。
7. 1.x 才用的 Python 分組記錄，和值得升級的舊功能清單，都還沒寫。

## 9. 要維護者決定的
| 題 | 建議 | 優點 | 缺點 |
|---|---|---|---|
| PHP 測試也放一支小 PHP 檔 | 可以，排在 Node 之後 | PHP 測試也能沿用 | 多一種語言要顧 |
| 1.x 才用的 Python：逐支改寫或跟 1.x 一起退 | 一起退，挑有用的升級 | 省掉大量改寫 | 退之前 1.x 還要靠 Python |

## 10. 別人在動、不能碰
帳號接力（#1035）、環境檢查（#1036）、下一次換版的檔。`Cargo.toml`、`xtask/src/main.rs`、`xtask/src/deps.rs` 別條線也改到，合的時候要手動併。
