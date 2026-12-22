# 給安全席的補充（草稿 r1，**還不要貼**）

等「最後提交」出來、重新核過，才和正式條件一起給。補的是交辦第 1 題最後一點：`trouble_of` 會不會把別的字誤認成付款或登入問題，讓席在沒人時被換號、被打一句。

帳號登入接力 12-22 15:54 查的，我們在 `ee91b2e85` 上讀程式核過。**只讀，沒跑測試。**

## 1. 會被當成「付款被拒、登入失效」的字，只有兩種來源

| 來源 | 在哪 | 核對 |
|---|---|---|
| 一回合失敗時的結果行：最外層 `type=result`、`is_error=true` 的 `result` | `usage.rs` `apply` → `saw_rate_limit_seat` | 對 |
| 程式自己發的正式錯誤：grok 的 `error`、copilot 的 `session.error`；agy 的 `error.message` | `turn_wire.rs` `formal_error`；`agy_work.rs` | 對 |

到不了的：正常回答、工具輸出、引用的內容。被切斷的回答也到不了：agy 逾時和 grok 失敗時，結果行會標 `result_is_answer`，`usage.rs` 看到就不讀；codex 只放錯誤訊息，copilot 不放回答。

## 2. 要補一句：stderr 沒有全擋

「stderr 到不了」只對付款和登入成立（`saw_rate_limit_stderr`）。
stderr 裡的**額度字**（例如 `rate limit`、`429`）照樣會把帳號記成額滿，之後可能自動換號、打一句。這是 26 就有的，不是 27 新加的；27 反而少收了付款和登入兩種。
工具也會往 stderr 印字，所以請安全席判：這一條要不要也列進代替的檢查（工具在 stderr 印 `429`，席不該被換號）。

## 3. 守著它的測試

- `account_relay::tests::an_account_in_trouble_is_left_alone_and_has_no_recovery_time`
- `account_relay::tests::a_line_that_stops_an_account_also_lets_its_seat_go_on`
- `turn_wire::tests::only_the_programs_own_error_is_read_for_a_limit`
- `agy_wire::tests::agys_own_time_limit_is_a_cut_turn_not_an_answer`
- 他們新加、**還沒推上來**：`usage::tests::only_a_failed_turns_own_words_stop_an_account`，刀 RG50、RG51。

前四個在 `ee91b2e85` 都找得到。

## 4. 交辦第 6 題補一處：可以啟動程式的名單改了三列，不是兩列

aib-開發bot 12-22 16:11 提出，我們對過 `git diff cc0338295e ee91b2e85 -- docs/policy/aibd-spawn-allow.tsv`（加 3 列、減 1 列，都是 26 改的，27 沒動）：

| 列 | 改了什麼 |
|---|---|
| `bot/artifacts.rs` | 新加，3 處：在檔案管理員顯示 BOT 產出（交辦已寫） |
| `bot/transport_api.rs` | 新加，1 處：系統 `curl`（交辦已寫） |
| `platform/mod.rs` | **交辦漏寫。** 原來就有，數量仍是 3，說明多了一句：BOT 產出卡的「用瀏覽器打開」也走這裡 |

`platform/mod.rs` 的程式沒改，但**多了一個入口**：以前只有終端機指令 `aibd ctl web` 會叫到，現在內建頁面按一下也會。`artifacts.rs` 的 `open_file` 把檔案路徑交給它，用這台電腦的預設程式開檔。請一起判算不算「拒讀名單」那一類。讀起來只開得到 aibd 自己抓下來、檔名是 12 個十六進位字加 `.html` 的檔；但它在一般瀏覽器裡開，沒有預覽框的沙盒。

## 5. 兩席算法不同的地方，請你定

第二席在 `ee91b2e85` 練習比對：兩邊都先跑 13,887，都不跑 4,266，只有一邊先跑的 387 加 734。**正式那次兩邊不同的一律先跑**（條件草稿 r5 的「3 之二」；第三版比對後聯集是 14,944 把先跑，見「3 之四」），所以下面三題不會讓刀變少，是要把定義講清楚。

**A. 登入、開席、送字、沙盒的檔名單**

| 只有我們列 | 只有他們列 |
|---|---|
| `aib-dmq`、`aib-dmq-store`、`aib-drive` 的 store queue、雲端的 `loginlink`、`usagecmd`、`quota`、`consent_agent.rs`、`fork_watch.rs`、`perm_templates.rs` | `seats.rs`、`sessions.rs`、`workspace.rs`、`work_folder.rs`、`guard.rs` 整檔，`aib-seathook`、`aib-login-ticket`、`aib-consent` |

- 建議：**兩張合起來用**。好處是不漏；缺點是多幾十到幾百把。
- 我們的名單是用檔名的字找的，有抓太寬的：`knifeguard.rs`（19 把）是因為名字裡有 `guard.rs`，和登入無關；雲端的 `quota.rs` 是客戶網站的用量，不是 AI 帳號的用量。照樣先跑，但請你給逐檔的正式名單，不要沿用我們的字。
- 他們多列的那些，改這些檔的刀在我們這邊其實已經因為別的理由全部先跑，只差 `aib-seathook` 5 把。

**B. `Cargo` 只改版號行，要不要拉進 `xtask`、`aib-knife`、`aib-lease` 的刀**

- 這裡是**我們讀寬了**：清單寫的是「這些檔**改了**就全部跑」，而這三個地方這次一個檔都沒改。我們把它當成「刀改的是這些檔就先跑」，有 376 把只因為這個理由先跑。
- 建議：**這次還是先跑**。好處是這些工具就是拿來判刀的，壞了會讓別的成績也不可信；缺點是多 376 把，3 台約半小時。不是規則逼的，你可以說不要。

**C. 「測試讀進來的檔改過」「同一組改過」讀多寬**

- 我們的讀法：測試檔用 `include_str!`、`include_bytes!` 編進來的檔有改，就先跑。執行時才去讀檔的原來沒有抓，**已補**：在 `ee91b2e85` 多 29 把先跑，其中 15 把是真瀏覽器走查。做法、名單和抓不到的寫在條件草稿 r5 的「3 之三」。
- 同一組：清單 `when_touched` 裡同一個標籤有一檔改過，整組都先跑。只因為這條先跑的有 220 把。標籤「整個套件」我們只當標籤，沒有當成把整個套件拉進來；第二席那 251 把多半是這裡讀法不同。
- 建議：**讀寬的那種**，執行時讀的也算，範圍判不出來就先跑。好處是補上漏洞；缺點是多 29 把，其中 15 把要開真瀏覽器。
- 請確認一件：三個套件（`aib-cloud-host`、`aib-cireuse`、`aib-title`）編譯時會寫進提交編號，每次提交都不同。我們建議**不算**，因為只是編號；要算的話會多一千五百多把。

## 6. 最後提交出來要再核

1. 第 1 節兩種來源沒有變多；`trouble_of`、`saw_rate_limit*`、`saw_quota` 的呼叫點逐一再列一次。
2. 新測試和 RG50、RG51 在，而且真的咬到。
3. 兩席各重算一次，不同的一律先跑；執行時才讀檔的測試要另外列。
4. 27 的分支現在到 `ef298acd6`（「現在就換」不會重開主人已停的席，新加刀 RG48、RG49），仍不是最後提交。把數沒有重算。
