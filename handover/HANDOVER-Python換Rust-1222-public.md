# 交接：把 aib 的 Python 換成 Rust（公開版）

這是公開版；完整版在專案資料夾，待修的弱點細節只寫在那裡。第七版，寫於 2026-12-23 12:33（台北），取代 01:47 那版。**程式有新的**：`82d9e78da569d90d2762fac9e7b5591a239e4239`。

## 接手的人先做這幾步
1. 拿程式，最上面應該是 `82d9e78d…` 或更新的：
   ```
   git clone https://github.com/ez2app/ez2-aib && cd ez2-aib
   git checkout claude/python-to-rust-80heg2 && git log --oneline -5
   ```
2. 確認是綠的（要 Node 22.15 以上）：`cargo test -p aib-test --locked`，應該 236 項全過（量各種寫檔方法的那 6 項要四、五分鐘）。
3. 讀 `crates/aib-test/README.md` 和 `INTERFACE-lanes.md`（同時跑，對外的約定，別的程式已經照它做，要改先講）。
4. 改 `aib test` 任何一行之後，考題、刀和舊例子都要重跑。
5. 照下面「下一步」往下做。

### 接手時要知道的規矩
- 只推 `claude/python-to-rust-80heg2` 這條分支，提交說明最後加 `[skip ci]`；不開正式 PR、不合併、不強推、不刪分支。
- 推之前掃一次整段新提交：沒有機器名、IP、帳號、金鑰、家目錄路徑。
- 只編要編的（`cargo test -p <套件> --locked`），編完沒用的自己清掉，只清自己做的。
- 檢查因為環境壞掉而失敗的，記下來就好，不重跑到綠為止。
- 改 `aib test` 的行為：先改 README 的約定，再改考題，最後改程式；改完跑 `cargo test -p aib-test`（Node 22 和 24 各一次）和四個刀檔。

## 1. 一句話
找出 aib 2.0 必要的 Python，換成 Rust。四批都換好、接好，**整份排在 29**（28 要靠發版流程編正式版，這份改了發版流程檔，還沒在真的 GitHub 跑過）。Rust 版 `aib test` 在 **Linux 可以真的沿用**，只在整個專案一個字都沒變時；Mac、Windows 只有編譯檢查過，先只顯示。

從 01:47 到現在：
- **第 2 批接好**：發版時的兩支煙霧測試、讀版本號改叫 Rust（`crates/aib-verify`、`aibd-release.yml`、`cloud-host.yml`）。
- **第 4 批換好**：GitHub 上叫 `python3 -I scripts/knife.py` 的地方改成 `aib-knife scripts/knife.py`，後面的字一個不變（十幾個讀刀的程式靠這個字找刀）。程式在 `crates/aib-knife/src/onecall.rs`；約 1,020 個刀檔的字沒改。
- **推送前的掛鉤**：樹裡還沒有 Rust 檢查時，舊的那支只負責說；這台有私有清單就一律擋下。
- **`aib test` 可以同時跑好幾個檔**：`many`、`run_lanes`、`--lanes`。60 個小檔：1 條 13.6 秒、4 條 4.8 秒。八次獨立審查加兩次差異審查，最後零必改。
- 一起修掉：只跑一條線時，照順序重問，改到 git 管的檔的那支第二次寫一樣的內容會變綠。

更早（20:07 到 01:47）：
- **測試動到人的檔時先留一份**：會被蓋掉或刪掉的一律先留副本，只決定要不要出聲。看起來是輸出的放 `output-before/`（兩週、256 MB），其他的放 `aside/`（兩週、1 GiB）並說在哪；留不下來的每次都說。沒看過的 AI 又審了九次，最後一次可以用。
- **大專案變快**：新增 `Project::round()`。60 支測試加 2 萬個小檔（Linux、除錯版）：沿用 11.7 → 0.7 秒，全部真跑 26.8 → 15.3 秒。
- **第 1 批和第 3 批第一次請沒寫過的 AI 審**：平常的情況新舊一樣；找到 7 個小洞，都補了、都有考題和刀（補的也請另一個 AI 審過，又改了 5 個很少見的，這 5 個沒有再審）。
- `ci.yml` 的文件那一段、`ci-catchup.yml` 改叫 Rust；第一個判斷先留 Python，等基底有 Rust 版才換。
- 四個新的刀檔都加了對照刀。

## 2. 目標和決定
- 2.0 要能只靠 Rust 建、測、發佈，Mac、Windows、Linux 都能跑。
- 只換 2.0 必要的；其他的只記錄。舊檔現在不刪、不補，重發最新版時再一起處理。
- 例外一：`aib test` 可以放**一支小 JS** 進 Node 測試裡（已做）。
- 例外二：PHP 測試也可以放**一支小 PHP 檔**（17:22 准的），條件和 JS 一樣：只准一個小檔、只記讀過什麼、判斷全部留在 Rust、要過安全審查、看不出來的一律真的跑。**還沒開工**，排在 Node 穩了、第 2 批接好之後，含 WordPress。
- Python 不准放，每次全跑。

## 3. 分支和提交（12-23 12:31 用 git ls-remote 對過）
| 倉 | 分支 | commit |
|---|---|---|
| ez2app/ez2-aib | `claude/python-to-rust-80heg2` | `82d9e78da569d90d2762fac9e7b5591a239e4239` |
| 基底 | 27 | `68167a1f2823292ea7acaaa8d7278bca0df49e15` |

沒有開 PR。

## 4. 已做完的
全倉 978 支 `.py`、約 33.9 萬行；2.0 必要的 17 個檔、4,545 行。

| 批 | Python 檔 | 狀態 | Rust 位置 |
|---|---|---|---|
| 1 | scripts/check-ip-literals.py | 換好、已接線 | `xtask/src/ip_literals.rs` |
| 1 | scripts/check-hide-words.py | 換好、已接線 | `crates/aib-public-leak/src/hide_words.rs` |
| 1 | tests/test_check_hide_words.py | 換好 | `crates/aib-public-leak/tests/hide_words.rs` |
| 2 | scripts/aibd-api-smoke.py、scripts/aibd-sessions-smoke.py | 接好、沒在真的 GitHub 上跑過 | `crates/aib-verify/src/smoke.rs` |
| 2 | 上面兩支的測試 | 接好、沒在真的 GitHub 上跑過 | `crates/aib-verify/tests/smoke.rs` |
| 3 | aib/tools/release/docs_only.py | `ci.yml` 接好；第一個判斷和 `aibd.yml` 的 `changes` 還是 Python | `xtask/src/docs_only.rs` |
| 3 | aib/tools/release/ci_catchup.py 和 test-ci-catchup | 接好、沒在真的 GitHub 上跑過 | `xtask/src/ci_catchup.rs` |
| 3 | test-ci-concurrency、test-ci-macos-capacity | 寫好 | `xtask/tests/ci_cells.rs` |
| 3 | aib/tools/verify/prepr.py、tests/test_aib_prepr.py | 寫好、沒接線 | `xtask/src/prepr.rs`、`xtask/tests/wincheck.rs` |
| 3 | aib/tests/test-invisible-chars-d07f9-1021.py | 寫好、沒接線（底版本來就有 19 處紅） | `xtask/src/invisible.rs` |
| 4 | scripts/knife.py、scripts/knife-build.py | 接好、沒在真的 GitHub 上跑過 | `crates/aib-knife/src/onecall.rs`、`xtask/ci/knife-tools.sh` |

怎麼驗的（全部只在雲端 Linux）：
- 第 1 批：IP 檢查新舊各跑 160 萬筆，0 不同；推送前擋字比 81 段真實歷史，0 不同（71 段太大的沒比）。
- 第 2 批：同一支真的 aibd，新舊兩種試跑答案一樣；另有 14 項測試。
- 第 3 批：docs_only 亂數 1,080 題、ci_catchup 240 題，新舊 0 不同；看不見的字新舊找到同樣 19 處；總檢查用假的 cargo 比，能比的答案一樣（Windows 那兩格沒真的跑過）。
- `aib test`：236 項裡 230 項在 Node 22、24 都過，另外 6 項（各種讀檔寫法）是改最後幾行之前在 Node 22 跑過的；230 把刀都咬（用 `RUSTFLAGS="-D warnings"`）。
- 第 1、3 批的獨立審查：擋字 73 個亂數倉和 4 萬行、IP 檢查 18 萬行、docs_only 3,759 題、ci_catchup 4,666 題；平常的情況新舊一樣，少見的差別都補了。

### `aib test` 的做法
整個專案一個字都沒變（含 node_modules）、環境和版本一樣、記錄裡也沒有看不出來的事，才沿用上次的綠；其他一律真的跑。
- `hook/record.cjs` 只負責記下讀了什麼（名字和雜湊），不判斷。所有判斷在 Rust。
- `src/decide.rs` 是唯一能說「可以沿用」的地方。發佈等級根本不問它，全部真的跑。
- 測試改了專案的檔：報紅、留在原樣，原內容放在帳本旁邊並說在哪，不再自動放回。
- `tests/matrix.rs`：1,074 種讀檔寫法 × 25 種改動，拿沒掛記錄的 Node 當答案，判錯 0。
- `tests/surface.rs`：Node 約 3,300 個名字，每個都要有著落；新版多的名字算看不出來（還有幾類名字沒算進去）。
- 快慢（小專案）：第一輪約是直接跑的 2 到 2.5 倍，第二輪和直接跑差不多或快一點；測試越久省越多。

### 同時跑的規則
結束碼 0 要等於「一支接一支跑也是 0」。所以只有上次有紀錄、測試檔沒改、而且只寫自己的 `mkdtemp`、不跑別的程式、不用網路和固定連接埠、不列專案外資料夾的才一起跑；其他的留在原位單獨跑。一起跑時忽然有一支不照這樣做：這輪就停，說 `out-of-order`，結束碼 4，下一輪名單上的一支接一支跑一次。發佈等級沒有記錄，所以不會變快。

### 每次審查找到的，狀態
| 哪一次 | 找到 | 狀態 | 考題 |
|---|---|---|---|
| 第一次 | 約 55 種錯誤沿用 | 都修了（`182c8cdd`） | `tests/review.rs`、`tests/outcome.rs` |
| 第二次 | 11 種，加 1 個收拾問題 | 都修了（`d70b936f`） | 同上 |
| 第三次 | 19 種，加 2 種強制關閉 | 都修了（`a1f0bcbb`），其中幾種旁邊又找到新的 | 同上，後段 |
| 第四次 | 13 項 | 都修了（`71964293`） | 同上 |
| 第五、六、七次 | 共約 20 項 | 都修了（`1938df10`、`84b2d7b3`、`faf11e3a`）；多半是測試改到人的檔時的備份，不是錯放 | 同上 |
| 第八到十六次（只審「先留一份」） | 每次幾項，一次比一次少見 | 都修了；最後一次沒有找到不出聲就丟檔的 | `tests/outcome.rs` |

逐項的表在完整版。

## 5. 做到一半的
- 第 3 批：剩看不見的字（有 19 處舊的，不是這條線的檔）、總檢查。

## 6. 沒驗過的
- Mac、Windows 沒跑過；四個改到的套件用 clippy 檢查過兩邊都過（只查程式，沒有真的編成執行檔）。草稿 PR 的 Mac 綠燈不算證據。
- 審查都是 AI 做的。`ci.yml`、`ci-catchup.yml` 的改動沒在真的 GitHub 上跑過。
- 真的用戶專案沒試過。

## 7. 限制和踩過的坑
- 小刀沒咬到，不要先當成多餘的那一行刪掉：先想一個用得到它的情況、寫成考題再試。
- 審查一直找到新的假綠時，先問「結束碼 0 能證明什麼」；說不出一句話的證明，就是規則太聰明，改成看不準就說沒跑成。
- 一起跑時不要改測試的先後；「再跑一次確認」本身也會製造假綠。
- 安全的檢查不要悄悄退回舊的那支。
- 只在 Mac、Windows、打標籤才走的流程，雲端 Linux 全綠也看不到；把那一步抽出來用真的程式跑一次。
- 兩份工作樹不要共用編譯資料夾。
- 雲端 Linux 上不要跑 `crates/aib-lease` 的 `tests/run.rs`，它會停掉所有程式。
- 倉規 R1：不准新增或改 `.py`，只准刪。
- 刀檔的原字、新字各在一行；函式裡的路徑只能用 `$1`–`$9`。
- `NODE_TEST_CONTEXT` 是空字串和沒設不一樣，空字串會讓 Node 的 `run()` 跳過不跑。
- Node 22 的 `require.resolve` 不經過模組掛勾。
- 放棄過的：照規則猜會試哪些檔名（改記同名開頭的檔）；自動還原被測試改到的檔（可能蓋掉人剛改的）；一種一種補漏洞（改用表）。
- **為什麼 Python 不准放小檔**：要一樣做就得留一支 `.py`，和目標相反。
- 不出聲只能用在有副本的檔：每一個「不說」的條件都要問一次副本在不在。
- 給測試量毫秒會在機器忙的時候假紅；要量就多試幾次，有一次對就算對。
- 寫好之後一定請一個沒看過的 AI 審，只給程式和要做到的事，不給自己的結論；自己寫的考題全綠時，它還是常常找得到洞。
- macOS 預設一次只能開 256 個檔，跑一大批測試前先 `ulimit -S -n 4096`。
- 請 AI 審時先講好標準：真的專案容易碰到的、很少見的分開列，不然停不下來。
- 刀換進去要編得過：`rc=101` 而沒有失敗的考題名，就是沒編過、不算咬到。
- **`knife.py` 為什麼最後換**：一千多個檔提到它，換版前正在用它跑刀，中途換等於換量尺。

## 8. 下一步
1. 草稿 PR：等 28 發完、管 GitHub 排隊的那條線放行。跑刀一定要分組，不然會撞上限；把我們的新刀檔排進分組再開。
2. 在草稿上試跑一次發版流程（只試、不發）：做法寫好了，在專案資料夾。
3. 第一次在 Mac、Windows 編和跑。
4. 第 3 批剩的：`changes` 那一步要等 Rust 版先進主線；總檢查、看不見的字還沒接流程。
5. 累積逐檔判斷準不準的數字，夠準了再決定要不要放寬。
6. PHP 小檔（含 WordPress）：設計初稿有了，建議先量幾個真的 PHP 專案省不省得到再寫。

## 9. 要維護者決定的（都不急）
| 題 | 建議 | 優點 | 缺點 |
|---|---|---|---|
| 1.x 才用的 Python：逐支改寫或跟 1.x 一起退 | 一起退，挑有用的升級 | 省掉大量改寫 | 退之前 1.x 還要靠 Python |

## 10. 別人在動、不能碰
帳號接力（#1035）、環境檢查（#1036）、下一次換版的檔。`Cargo.toml`、`Cargo.lock`、`xtask/src/main.rs`、`xtask/src/deps.rs` 別條線也改到，合的時候要手動併。
