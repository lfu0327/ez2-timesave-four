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

## 4. 最後提交出來要再核

1. 第 1 節兩種來源沒有變多；`trouble_of`、`saw_rate_limit*`、`saw_quota` 的呼叫點逐一再列一次。
2. 新測試和 RG50、RG51 在，而且真的咬到。
3. 27 的分支現在到 `ef298acd6`（「現在就換」不會重開主人已停的席，新加刀 RG48、RG49），仍不是最後提交。把數沒有重算。
