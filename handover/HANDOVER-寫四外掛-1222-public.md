# 交接：寫四外掛（公開版，第四版）

完整版在專案資料夾。寫於 2026-12-22 20:10（台北）。取代 18:14 那版。

## 接手的人先做這幾步
1. 拿程式（應該是 `02f9ad8cf34299b8324dd6b840e29a9f64b45629` 或更新的提交）：
```
git clone https://github.com/ez2app/ez2-aib && cd ez2-aib
git checkout claude/project-thread-aelxka && git rev-parse HEAD
```
2. 編譯和測試（要有 node；不含第一次編譯，約二十秒）：
```
cargo test --locked -p aib-timesave -p aib-timesave-api -p aib-timesave-plugins
```
3. 在一個**丟掉也沒關係的副本**看它實際的樣子。`check` 第一次只列出要跑的指令和一串確認碼，照它印的那行再打一次才會真的跑：
```
export EZ2_AIB_HOME=$(mktemp -d)
cargo run -q -p aib-timesave -- check --root 副本資料夾 --lang zh-TW
```
4. 讀 `crates/aib-timesave/src/` 的 `decide.rs`（唯一能說「過」的地方）、`shell.rs`、`detect.rs`、`saved.rs`，和 lfu0327 倉 `design/DESIGN-four-plugins-delta-1222-r3.md` 第 11、12 節。

## 現在到哪
九步順序的第 1、2 步，程式寫完了。草稿 PR：#1039（基底 `base/r40-ui-same` = `902a4b0322d2a2d55efef4e4f63c5b4a033dd9d6`，不合併）。
四支外掛和共用底座都是 Rust，沒加外部套件。**這一版不會讓任何東西少跑，所以還不省時間**；它先把「照外掛說的做會省多少」記下來。

| | 編得過 | 測試跑過 | 真的用過 |
|---|---|---|---|
| Linux | 是，clippy 零警告 | 是：底座 62、指令 12、樣本 1（170 種專案）、合用 19（含 16 種開關組合）、外掛和介面 6 | 小樣本專案，兩百多個 |
| Windows | 只有型別檢查，零警告 | 沒有 | 沒有 |
| Mac | 只有型別檢查，零警告 | 沒有 | 沒有 |

- **GitHub 的檢查還沒跑**：最後一個提交有 `[skip ci]`。要它跑，等通知那邊說可以，再推一個不寫這幾個字的提交。草稿 PR 的 Mac 那幾格實際沒跑，綠燈不算證據。
- 刀（AI 自己跑的，不能當放行證據）：在 `02f9ad8c` 上跑了 215 把（底座 190、外掛和改到的舊程式 25），**全部咬到**
- `aib-xtask knife-anchors`：19,397 把，0 個問題。外洩掃描：0 筆（禁字名單沒設，只驗了 IP；帳號、信箱、金鑰、個人路徑另外用關鍵字找過，沒有）。
- 和別的草稿：#1035 到 #1038 都不會撞；只有 `xtask/src/deps.rs` 會和 `claude/python-to-rust-80heg2` 撞。`Cargo.lock` 撞到就重新產生。

## 從第三版到現在變了什麼
| 提交 | 內容 |
|---|---|
| `277aeb02` | 第三版交接的那個 |
| `579e59c5` | 試著讀 Makefile 找被蓋掉的錯，複看試出 85 種寫法有 53 種騙得過，所以整個拿掉 |
| `551c3005` | 改成只信讀得懂的一行；shell 檔、Makefile 一律不讀，直接算「不確定」 |
| `bf187bd0` | 一行指令叫到的每支腳本、每個子專案都跟進去看，並指出是哪個字看不懂 |
| `832d583d` | 設定檔（turbo、nx、pnpm、yarn、lerna、.npmrc）裡看不懂的也算不確定；工具說出了錯誤但回報成功，算不確定 |
| `be77c429` | 說出哪支測試沒過、為什麼、在哪個檔案第幾行（jest、vitest、mocha、playwright、pytest、PHPUnit、Pest、Django、Go、Rust、node）；用檔案路徑叫工具也認得；專案程式載入的檔案也看 |
| `02f9ad8c` | 理由只取沒過的那支，不拿別支測試印的訊息；密碼不顯示 |

每次都有兩個沒看過的 AI 各審一次（安全、驗收），都是「先修再過」，指出的都修了。最後那個提交修的五點，用他們的重現步驟重跑過，攔得住；**這五點修完以後沒有再請人看一次**。這些都是 AI 審，不是 Andy 的 aib 安全席位。

## 判定的設計（最重要，不要改回去）
1. 只有 `decide.rs` 能說「過」，三樣都要有：指令自己以 0 結束；這一行看得懂，錯誤不會被蓋掉；測試要有認得的工具說「至少一支過、零支沒過」。打包和型別檢查不能說出自己的錯誤。
2. 缺任何一樣就是「不確定」，整輪結束碼 4，不是 0。
3. **不列「壞的寫法」**：試過好幾次，每次複看都有新的。現在是列「認得的」，其他都算不確定。要多認一個工具，先確定它自己的失敗一定會傳出來，再加進 `KNOWN`。
4. 樣本專案是固定考題（`tests/samples/projects.txt`）。改 `detect.rs`、`shell.rs`、`said.rs` 以後一定要跑 `cargo test -p aib-timesave --locked --test samples`。

## 已知限制
- **會被說成過的**：專案自己的程式把錯誤吞掉，又什麼都沒印（從外面看不出來）；自己寫的測試程式用自己的話說「沒過」又回報成功；用別名（`@/…`）或自己的套件名載入會叫別人的檔案；nx 的 `force`、nx 用專案自己的執行器；`phpcs.xml` 裡叫它忽略錯誤；舊的 `lerna.json` 另外列了子專案。
- **永遠是不確定的**：make、gulp、start-server-and-test，和會去叫別的程式的專案腳本（`child_process` 等，寫在註解裡也算）。這是刻意的。
- 沒有測試的子專案每個都會列一行「沒有測試可跑」。全域是 yarn 1、專案要 yarn 4 時會說「沒過」，理由寫得出來。
- playwright 重試後才過的那支會列在沒過的名單。Android／Gradle 一律不確定。
- 沒裝進真的 aib。沒裝真的 Flutter、Android、WordPress、turbo、nx；這些用假的工具試。

## 不能碰的
- **不要接 `aib-test`**：最新 `577376bc2f3c8187a4adfe2c2f0eac2b38c2011d` 還有 13 項會錯誤沿用。將來接的時候：測試改到的檔案不再自動放回去，只報紅並把原件放旁邊；`--json` 多一種 `"kind":"note"`；`why` 多了 `new:名字` 和 `node-options`；同一個 `Project` 不要開著一直問 `why`，每次重開。接了也只顯示，每一項照樣真跑，只在副本上試。
- 不要在雲端跑 `crates/aib-lease` 的 `tests/run.rs`，它會停掉整台的程式。
- `cargo fmt` 以後要重跑 `aib-xtask knife-anchors`。
- 推之前掃外洩，兩個倉都當公開。推上去的提交帶 `[skip ci]`，除非說好要用 GitHub 的檢查名額。
