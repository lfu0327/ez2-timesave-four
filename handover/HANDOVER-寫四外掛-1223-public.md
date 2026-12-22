# 交接：寫四外掛（12-23 01:55，台北）

這份公開版和專案資料夾那份內容一樣。沒有帳號、金鑰、機器名、個人路徑。前一份（第 1、2 步的細節、判定的設計、已知限制）還有效：`HANDOVER-寫四外掛-1222-public.md`。

## 0. 一分鐘看懂
- **要做的事**（Andy）：「四個個別的外掛，以rust開發並在aib上協作運行、並能個別在四個外掛獨立使用、或聯合使用取得順暢的應用，當然我是為了讓用戶四個合用有最大的成效」。順序照 `design/PLAN-users-order-1222-r4.md`（15:30 「照順序做」；22:58 「九步做完再出」= 九步全做完才出第一版）。
- **現在**：第 1、2 步在 GitHub 草稿 #1039（不合併）；第 3、4 步做完；第 5 步做了第一塊「沒省到就自動關」，**開關關著，程式現在還是每一項都真跑**。
- **卡在 Andy**：第 5 步真的少跑、第 3 步用真 AI 試、第 3 步以後的程式要不要放進 ez2-aib（見第 7 節）。

## 1. 程式在哪
| 內容 | 倉、分支 | 提交 |
|---|---|---|
| 第 1、2 步 | ez2app/ez2-aib `claude/project-thread-aelxka`（草稿 #1039，底 `base/r40-ui-same`） | `02f9ad8cf34299b8324dd6b840e29a9f64b45629` |
| 第 3 到第 5 步第一塊 | 這個倉 `progress/timesave-step5/step3-to-5.patch`，接在上面那個提交 | 套完等於本機 `b0e49b8d0e5668dff0fc50801187362d6c3af325`（驗過，一模一樣） |
| 裡面用到的測試工具 aib-test | ez2app/ez2-aib `claude/python-to-rust-80heg2`（別條線的，只能用不能改） | `6e66739e88ca33b18d8926b4e85f7e82d2137edb` |

拿到能編的樣子：
```
git clone https://github.com/ez2app/ez2-aib && cd ez2-aib
git checkout 02f9ad8cf34299b8324dd6b840e29a9f64b45629
git apply --index 路徑/step3-to-5.patch
cargo test --locked -p aib-timesave -p aib-timesave-api -p aib-timesave-plugins
cargo clippy -p aib-timesave -p aib-timesave-api -p aib-timesave-plugins --all-targets -- -D warnings
cargo run -q -p aib-xtask -- knife-anchors
```
跑刀：`crates/aib-timesave/knives/knives-01-base.sh`（TB1–TB420）、`crates/aib-timesave-plugins/knives/knives-01-plugins.sh`（TP1–TP7），用倉裡的 aib-knife `--from-commit`。只在本機、分批跑。Andy：「原aib 在git 跑刀測一定要分刀，不然一定撞git上限」。

看它實際的樣子（在丟掉也沒關係的副本裡）：
```
export EZ2_AIB_HOME=$(mktemp -d)
cargo run -q -p aib-timesave -- check --root 副本 --lang zh-TW            # 第一次只列指令和確認碼
cargo run -q -p aib-timesave -- check --root 副本 --by-file --lang zh-TW  # 另外一個一個測試檔跑並比對
cargo run -q -p aib-timesave -- card  --root 副本                         # 沒過時給 AI 看的短內容
```

## 2. 哪個檔管什麼（crates/aib-timesave/src）
- `round.rs` 一輪怎麼跑；`decide.rs` 唯一能說「過」的地方；`detect.rs`、`shell.rs`、`said.rs` 看懂專案、指令、工具說的話。
- `ask.rs` 問四顆外掛並檢查答案；外掛只能給意見。`ledger.rs` 每輪一個 jsonl 紀錄；`saved.rs` 照做會省幾秒。
- `by_file.rs` 接 aib-test，一個一個測試檔跑，和整條指令比。
- `trust.rs` ③ 連續說對幾次（**只從紀錄讀**，說錯永遠歸零）。
- `card.rs`、`secret.rs` 給 AI 看的短內容、遮密碼。
- `auto.rs`（第 5 步）十輪沒省到就自動關。`Opts.follow` 是空的 ⇒ 不生效。**要打開就是填它，先問 Andy。**

## 3. 結果
| 哪裡 | 編得過 | 測試跑過 | 真的用過 |
|---|---|---|---|
| Linux | 是 | 是，全過 | 自己造的專案；六種工具的真輸出 |
| Windows、Mac | 只有型別檢查，零警告（到 `b0e49b8d`） | 沒有 | 沒有 |

- 刀：第 4 步 338 把全咬住（`987c5b2e`）；第 5 步 45 把全咬住。
- 說錯：12 檔 5 輪、60 檔 6 輪，比對 398 次，0 次說錯；審查的 AI 另外隨機跑 270 輪，數字和手算一樣。
- 一個一個檔跑比 `node --test` 慢 3 到 4 倍（60 檔 3.9 秒對 15.1 秒），因為它一次只跑一個 ⇒ 真的省之前要能同時跑好幾個，已請 aib-test 那條線加。

## 4. 第 5 步剛複看完：還沒改的（下一個要做的）
沒打開時不影響「過不過」。打開前一定要改：
1. 發佈那種輪抓到 ③ 說錯，`auto.json` 又沒存成時，下一輪會忘記。讀紀錄時也要看 `switched` 那行（`ledger.rs`、`round.rs`）。
2. 先寫了「有照做」才存檔；存檔失敗時，③ 會被當成說錯過、永遠關掉。順序要反過來。
3. 畫面上關掉的理由永遠寫「沒省到」；其實可能是說錯過、檔案壞了、人關的。
4. `check` 和 `check --by-file` 共用同一個十輪，項目不同，會誤說「專案變兩倍慢」。
現在就有的小地方：③ 沒答時，省多少從「沒有資料」變成 0（`round.rs`），要改回「沒有資料」。
另外幾處小的和「改了程式也沒有考題發現」的清單，在專案資料夾的工作筆記。

## 5. 踩過的坑
- 「說對」要整輪跑完、真的有人改過才算；「說錯」不管怎麼結束都要算。
- 測試自己寫的記錄檔、涵蓋率檔會讓「有沒有改」誤判，只看專案自己的檔。
- 認密碼、認輸出：用「只丟認得的」，不要列「壞的寫法」；試了很多次，每次都有新的。
- npm 裡跑的 node 測試，每行前面會多「# 」；規則要在縮排、包一層的樣子上也試。
- 請審查的 AI 把舊版和新版並排餵同一批例子，最能抓到改壞的。
- `cargo fmt` 會動到刀要找的那段字，之後要重跑 `knife-anchors`。
- 不要在雲端跑 `crates/aib-lease` 的 `tests/run.rs`，它會停掉整台的程式。

## 6. 沒驗證的
Mac、Windows 沒真的跑過；沒裝進真的 aib；第 3 步沒用真 AI 考過；兩個程式同時搶同一輪、斷電沒試過；這些都是 AI 審的，不是安全席。

## 7. 等 Andy（各附建議）
1. 第 3 步以後的程式放進 ez2-aib 的草稿 #1039？建議：等換版完成再放。好處：檢查和人都看得到；壞處：草稿變大。
2. 第 5 步怎麼打開？建議分兩段：先「整個專案都沒變」才沿用；再來是「這個測試檔讀過的都沒變、而且連續說對 3 輪以上」，那時再問一次。發佈前永遠全跑。好處：先開最不會錯的；壞處：一開始省得少。
3. ③ 自動關掉後，30 天再試一次？建議：要。好處：專案變大後會自己回來；壞處：每 30 天可能多花幾秒。
4. 用真 AI 考那 10 題（最多啟動 80 次，會花額度）？建議：做，平手就用短的。好處：知道短內容會不會讓 AI 修錯；壞處：花額度。

## 8. 之後
- 第 6 步（公版頁接數據）：算的那支別條線已寫好，在分支 `claude/project-thread-mkaw51` 的 `prototype/page-1223/rust/`（補丁接在 `987c5b2e`），欄位說明 `design/FIELDS-page-to-program-1223-r1.md`。要做：接上、加一個指令、字搬進 `words.rs`、① 的排名多存一欄、每天一列的加總檔。
- 第 7 步要改規矩，要安全席和 Andy；第 8 步提醒撞檔；第 9 步其他語言（PHP 先量真的專案）。
