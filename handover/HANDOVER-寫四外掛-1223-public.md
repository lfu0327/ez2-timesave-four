# 交接：寫四外掛（12-23 06:21，台北）

這份公開版和專案資料夾那份內容一樣。沒有帳號、金鑰、機器名、個人路徑。前一份（第 1、2 步的細節、判定的設計、已知限制）還有效：`HANDOVER-寫四外掛-1222-public.md`。

## 0. 一分鐘看懂
- **要做的事**（Andy）：「四個個別的外掛，以rust開發並在aib上協作運行、並能個別在四個外掛獨立使用、或聯合使用取得順暢的應用，當然我是為了讓用戶四個合用有最大的成效」。順序照 `design/PLAN-users-order-1222-r4.md`（15:30 「照順序做」；22:58 「九步做完再出」= 九步全做完才出第一版）。
- **現在**：第 1、2 步在 GitHub 草稿 #1039（不合併）；第 3、4 步做完；第 5 步做了第一塊「沒省到就自動關」，三次審查的意見都改完，**開關關著，程式現在還是每一項都真跑**；第 6 步的結果頁已經放進 aib（`/timesave.html`），還沒用真的瀏覽器看過，aib 裡也還沒有連到它的按鈕；第 8 步第一版（提醒哪兩件事會改到同一個檔）寫好、審過一次、照意見重做過，每次改完都請一位新的 AI 量：53 種錯 28 種、149 種錯 43 種、224 種錯 47 種（一次比一次挑得難）；第四次改完再量 1,028 種：隨機造的 620 種裡 21 種有錯（3.4%），手挑的 408 種錯 46 種，歸成九個原因，其中三個必修，正在改（見第 4 節第 3 點）。
- **卡在 Andy**：第 5 步真的少跑、第 3 步用真 AI 試、第 3 步以後的程式要不要放進 ez2-aib（見第 7 節）。

## 1. 程式在哪
| 內容 | 倉、分支 | 提交 |
|---|---|---|
| 第 1、2 步 | ez2app/ez2-aib `claude/project-thread-aelxka`（草稿 #1039，底 `base/r40-ui-same`） | `02f9ad8cf34299b8324dd6b840e29a9f64b45629` |
| 第 3 到第 6 步、第 8 步第一版 | 這個倉 `progress/timesave-step5/step3-to-6.patch`，接在上面那個提交 | 套完等於本機 `262aa837414cefa9307d35ec05a81bde564db262`（驗過，一模一樣） |
| 裡面用到的測試工具 aib-test | ez2app/ez2-aib `claude/python-to-rust-80heg2`（別條線的，只能用不能改） | `6e66739e88ca33b18d8926b4e85f7e82d2137edb` |

拿到能編的樣子：
```
git clone https://github.com/ez2app/ez2-aib && cd ez2-aib
git checkout 02f9ad8cf34299b8324dd6b840e29a9f64b45629
git apply --index 路徑/step3-to-6.patch
cargo test --locked -p aib-timesave -p aib-timesave-api -p aib-timesave-plugins
cargo clippy -p aib-timesave -p aib-timesave-api -p aib-timesave-plugins --all-targets -- -D warnings
cargo run -q -p aib-xtask -- knife-anchors
```
跑刀：`crates/aib-timesave/knives/knives-01-base.sh`（TB1–TB563）、`knives-02-page.sh`（結果頁，71 把）、`crates/aibd/knives/knives-timesave-page.sh`（aib 那一支，19 把）、`crates/aib-timesave-plugins/knives/knives-01-plugins.sh`（TP1–TP7），用倉裡的 aib-knife `--from-commit`。只在本機、分批跑。Andy：「原aib 在git 跑刀測一定要分刀，不然一定撞git上限」。

看它實際的樣子（在丟掉也沒關係的副本裡）：
```
export EZ2_AIB_HOME=$(mktemp -d)
cargo run -q -p aib-timesave -- check --root 副本 --lang zh-TW            # 第一次只列指令和確認碼
cargo run -q -p aib-timesave -- check --root 副本 --by-file --lang zh-TW  # 另外一個一個測試檔跑並比對
cargo run -q -p aib-timesave -- card  --root 副本                         # 沒過時給 AI 看的短內容
cargo run -q -p aib-timesave -- plugin --root 副本 shadow off             # 這個專案不問 ③（on、auto 同樣寫）
cargo run -q -p aib-timesave -- jobs   --root 副本                        # 哪幾件正在做的事會互相影響
cargo run -q -p aib-timesave -- jobs   --root 副本 清單.json               # 開工前先看清單裡哪幾件要先後做
cargo run -q -p aib-timesave -- page  --root 副本 --lang zh-TW            # 結果頁要的整份 JSON，只讀不寫
```

## 2. 哪個檔管什麼（crates/aib-timesave/src）
- `round.rs` 一輪怎麼跑；`decide.rs` 唯一能說「過」的地方；`detect.rs`、`shell.rs`、`said.rs` 看懂專案、指令、工具說的話。
- `ask.rs` 問四顆外掛並檢查答案；外掛只能給意見。`ledger.rs` 每輪一個 jsonl 紀錄；`saved.rs` 照做會省幾秒。
- `by_file.rs` 接 aib-test，一個一個測試檔跑，和整條指令比。
- `trust.rs` ③ 連續說對幾次（**只從紀錄讀**，說錯永遠歸零）。
- `card.rs`、`secret.rs` 給 AI 看的短內容、遮密碼。
- `place.rs`（第 6 步）哪些專案有紀錄：每跑一輪在紀錄旁邊留 `root.json`，讀的時候要對得回同一個資料夾才算。
- `crates/aibd/src/timesave_page.rs`：aib 這邊的一支，`POST /api/v1/act {"type":"timesave_page"}`。只給內建頁；同一時間只有一個人在算，別人先回 `busy`；紀錄沒變就用上次的。
- `apps/web/dist/timesave.{html,css,js}`：由外殼的產生程式做出來（`build-shell.py` → `build-aib.py`，在專案資料夾 `timesave-four/page-r35/shell/work/`），**不要直接改**；`timesave-load.js` 是手寫的，跟 aib 要資料。
- `page.rs`（第 6 步）把紀錄算成結果頁的一份 JSON。不知道就是 null，絕不寫 0；最後 `tidy` 把密碼、家目錄、會翻轉文字的符號拿掉。
- `person.rs`（第 5 步）人自己開、關、交回自動：檢查和刀兩邊一起記；關了只是不問它，一項檢查都不會少。③ 說錯過的，要加 `--even-so` 才會再開。
- `jobs.rs`（第 8 步）只提醒，不擋人。清單寫的和 git 看到的（每個工作資料夾、還沒併回主線的）合在一起比；看不到的會說（別台電腦、沒開資料夾的分支）。
- `auto.rs`（第 5 步）十輪沒省到就自動關。`Opts.follow` 是空的 ⇒ 不生效。**要打開就是填它，先問 Andy。**

## 3. 結果
| 哪裡 | 編得過 | 測試跑過 | 真的用過 |
|---|---|---|---|
| Linux | 是 | 是，全過 | 自己造的專案；六種工具的真輸出 |
| Windows、Mac | 只有型別檢查，零警告（到 `f081c445`，`aibd` 只在 Linux 編過） | 沒有 | 沒有 |

- 刀：第 4 步 338 把全咬住（`987c5b2e`）；第 5 步 93 把、第 6 步 60 多把全咬住。
- 說錯：12 檔 5 輪、60 檔 6 輪，比對 398 次，0 次說錯；審查的 AI 另外隨機跑 270 輪，數字和手算一樣。
- 一個一個檔跑比 `node --test` 慢 3 到 4 倍（60 檔 3.9 秒對 15.1 秒），因為它一次只跑一個 ⇒ 真的省之前要能同時跑好幾個，已請 aib-test 那條線加。

## 4. 下一個要做的（照順序）
1. 第 6 步剩下的：
   - 用真的瀏覽器看電腦和手機兩種寬度（還沒有人看過）。
   - aib 裡放一個連過去的按鈕：外掛頁 `r40-plug.js`、工作台 `ws.js` 是別人的檔，要先講好。
   - 明細頁、發版總進度的紀錄（走到第幾步、等誰）：還沒有資料來源。
   - 畫面只有中文；程式給的句子四種語言都有。
2. 第 5 步打開前還缺：檔案要能同時跑好幾個；每天一列的加總檔。
3. 第 8 步還要改的三個必修：清單裡 `packages/*/src` 這種「中間有星號、最後是資料夾」的寫法會漏說；疊在「整個資料夾改名」上面的兩個分支會多說；舊資料夾還留在磁碟上時（裡面有沒進 git 的檔）會漏說；已知會多提醒的（接受，不再追）：清單裡中間有星號的寫法（`packages/*/src/**`）、`!` 開頭的「除了」直接退回請人改寫、同一個檔改不同地方也會提醒（故意的）；aib 裡開兩個 AI 之前先叫它（那是別人的檔，要先講好）。
4. 第 9 步先量真的 PHP 專案；第 7 步等安全席和 Andy。

已照建議先做、要改回來很容易的選擇：
- ③ 被自動關掉 30 天後再試一次：`auto.rs` 的 `AGAIN_MS` 改成 `None` 就回到不試。
- ② 對只用 `node` 跑專案自己檔案的指令，不再說缺 node_modules：`detect.rs` 的 `node_alone` 改成一律回 `false` 就回到以前。
- 每天一列的加總檔還沒做：現在沒有真的省，寫了也都是空的；第 5 步打開時一起做，不能晚於那時。

## 5. 踩過的坑
- 「說對」要整輪跑完、真的有人改過才算；「說錯」不管怎麼結束都要算。
- 測試自己寫的記錄檔、涵蓋率檔會讓「有沒有改」誤判，只看專案自己的檔。
- 認密碼、認輸出：用「只丟認得的」，不要列「壞的寫法」；試了很多次，每次都有新的。
- npm 裡跑的 node 測試，每行前面會多「# 」；規則要在縮排、包一層的樣子上也試。
- 外掛說對說錯：跑的時候檔案被改、時間上限被改短，都不是外掛的錯，不能因此關掉它。
- 「有動到」不能只看 git 還沒提交的：上一輪之後提交的也算；git 說不出來就是不知道，不是 0。
- 「全過」的綠色數字旁邊一定要看得到：跑完後檔案又改了、還有哪些檢查沒跑。寫在收起來的卡片裡等於沒說。
- 常駐程式讀檔前先看是不是真的檔、多大；一條管線或連結就能讓它一直等。
- 在別人的專案裡叫 git，要先關掉它自己去抓東西（`GIT_ALLOW_PROTOCOL=none`）。
- aib 的頁面不准寫 `style="…"` 和 `<style>`：畫面寫 `data-sty`，放進頁面後馬上由程式套上，不然緊接著量高度會量錯。
- 請審查的 AI 把舊版和新版並排餵同一批例子，最能抓到改壞的。
- 在別人的專案叫 git，只准它回答：它會自己做的事先關掉（見 `round.rs` 的 `STILL`），也不能動到正在那裡提交的 AI 的檔案清單。
- 主線不一定叫 main，也可能這台的比 origin 新；兩個都要算進去，不然全部都會被說成互相影響。
- 鎖要自己說「放」，不能只關檔：另一條線正在開程式時，那個程式會多拿著一下，看起來還在跑。
- 提醒類的功能，要用真的 `git merge` 對答案：第一版 53 種情況說錯 28 種，重寫後 149 種裡還錯 43 種，再改後 224 種錯 47 種，三次自己寫的考題都全過。
- 比兩件事要從「兩邊分開的那一點」算起，不是從主線算起；不然疊在別人上面的分支每次都會被說。
- 正在 rebase 的資料夾，git 看到的只有做到一半的樣子；沒做完的在 `orig-head` 那個提交裡。
- 併成一個提交進主線（squash）之後，主線同一個檔又被改過，內容就對不上了；要比「這一段改動」有沒有進去，不是比整個檔。
- 考題裡兩個分支在同一秒做一模一樣的提交，git 會給同一個編號，考題就白考了。
- `cargo fmt` 會動到刀要找的那段字，之後要重跑 `knife-anchors`。
- 不要在雲端跑 `crates/aib-lease` 的 `tests/run.rs`，它會停掉整台的程式。

## 6. 沒驗證的
Mac、Windows 沒真的跑過；沒裝進真的 aib；第 3 步沒用真 AI 考過；兩個程式同時搶同一輪、斷電沒試過；這些都是 AI 審的，不是安全席。

## 7. 等 Andy（各附建議）
1. 第 3 步以後的程式放進 ez2-aib 的草稿 #1039？Andy 01:33 「換完成之後，可以直接推新的就全推」，已換好，等草稿 PR 那條線叫號。好處：檢查和人都看得到；壞處：草稿變大。
2. 第 5 步怎麼打開？建議分兩段：先「整個專案都沒變」才沿用；再來是「這個測試檔讀過的都沒變、而且連續說對 3 輪以上」，那時再問一次。發佈前永遠全跑。好處：先開最不會錯的；壞處：一開始省得少。
3. 用真 AI 考那 10 題（最多啟動 80 次，會花額度）？建議：做，平手就用短的。好處：知道短內容會不會讓 AI 修錯；壞處：花額度。

## 8. 之後
- 第 7 步要改規矩，要安全席和 Andy；第 8 步提醒撞檔；第 9 步其他語言（PHP 先量真的專案）。
