# 交接:環境檢查與磁碟自動分批(公開版,2026-12-22 台北,18:10 再核對)

這是公開版,完整版在專案資料夾。標「推測」的是我推的;沒標的是跑過或讀過原始碼的。

## 接手的人先做這幾步
1. **在 Linux 上,沒套舊測試修正之前,不要跑 `aib-lease` 的 `run` 測試**(`cargo test --workspace`、`cargo test -p aib-lease`、suite-run 都會跑到它)。原因:它在某些 Linux 上會停錯程式。修正在 ez2-aib 分支 `claude/project-thread-6dphrc-lease`,草稿 #1038 也已收進同一行;#1036 和工具分支還沒有。
2. 對提交,有不同就以遠端為準:
   ```
   git ls-remote https://github.com/ez2app/ez2-aib refs/pull/1036/head refs/heads/claude/project-thread-6dphrc-lease
   ```
3. 拿一份能安全跑的樹(只在本機,不要推):
   ```
   git clone https://github.com/ez2app/ez2-aib aib && cd aib
   git fetch origin refs/pull/1036/head claude/project-thread-6dphrc-lease
   git checkout --detach f0da299ef91324199118652aa0b2ca55db2652b7
   git cherry-pick 54e869af70d8685e717f878fdc0fa0177ca3ca14
   ```
4. 看這台合不合格(只量,不改東西):
   ```
   cargo build --locked -p aib-xtask && cp target/debug/aib-xtask ../xt
   ../xt env-check --for suite --commit $(git rev-parse HEAD) </dev/null
   ```
5. 改工具後只跑相關的:
   ```
   cargo test --locked -p aib-xtask -p aib-knife
   cargo run -q --locked -p aib-xtask -- knife-anchors
   ```
6. 讀 `design/DESIGN-env-check-1222-r2.md`、`design/DESIGN-disk-batch-1222-r2.md` 和三份 `design/REVIEW-env-disk-*-1222-r1.md`。

## 1. 現在到哪
兩個 Rust 工具寫完、推了:開跑前環境檢查(`aib-xtask env-check`)、磁碟不夠就分組跑整包測試(`aib-xtask suite-run`)。另修一支舊測試(一行)。後續以 ez2-aib 草稿 **#1036** 為準。

目標:不因環境不合或磁碟爆掉而重來,而且**一把刀、一支測試都不少跑**。
規矩:只用 Rust、Mac / Windows / Linux 都要能跑、不加外部套件、只開草稿 PR、不合併。

## 2. 提交(2026-12-22 18:10 用 ls-remote 對過)
基底:ez2-aib `base/r40-ui-same` `902a4b0322d2a2d55efef4e4f63c5b4a033dd9d6`。

| 哪裡 | 提交 | 是什麼 |
|---|---|---|
| ez2-aib #1036(`claude/project-thread-6dphrc`) | `f0da299ef91324199118652aa0b2ca55db2652b7` | 兩個工具的正本 |
| ez2-aib `claude/project-thread-6dphrc-lease` | `54e869af70d8685e717f878fdc0fa0177ca3ca14` | 舊測試那一行。不另開草稿,分支留著備用;#1038 已收同一行 |
| 本倉 `claude/project-thread-2cso38` | 到 `0a0470f26a87a7314b7dd0924cfbb6f218953707` 是工作本身;之後只加這份交接 | 設計、審查、補丁 |

本倉 `patches/env-suite-1222-r1/` 少了 #1036 的兩個 Windows 修正(`d678e6c94`、`f0da299ef`),**不要再拿它去套**。

## 3. 裡面有什麼
| 檔 | 做什麼 |
|---|---|
| `xtask/src/env_check.rs` | 19 項環境檢查,約 4 秒 |
| `xtask/src/suite_run.rs` | 可用 60G 以上一次跑完,不到(要加 `--early`)就分組,跑完一組刪那組的執行檔 |
| `xtask/src/date_scan.rs` | 找測試碼裡寫死的近期日期 |
| `crates/aib-knife/src/room.rs`、`needs.rs` | 磁碟夠不夠、測試缺不缺東西;給跑刀引擎用,還沒接上 |
| `docs/policy/test-needs.tsv` | 名單,0 行,每行要安全席點頭 |
| `xtask/knives/knives-env-suite.sh` | 刀(#1036 是 77 把)和 1 把對照 |

suite-run 結束碼:0 全過且可當憑證;1 有紅、沒跑到或對不起來;2 叫錯;3 沒有紅但不是憑證;4 環境不合格沒跑;5 磁碟不夠停下。

## 4. 驗過什麼(一台雲端 Linux,本倉補丁那一版)
| 驗什麼 | 結果 |
|---|---|
| 兩個套件的全部測試 | 全過 |
| 刀 | 74 把都咬到,對照 1 把全綠(57 把在較早一版跑過) |
| knife-anchors、clippy、格式 | 0 問題 |
| Windows、Mac | 只過編譯檢查 |
| 整包 506 個目標 | 跑 505 個、9,760 支:9,711 過、24 紅、23 本來就略過、2 自己說沒查 |
| 舊測試修正 | 隔離環境驗過只停自己那組;aib-lease 103 項全過 |

24 紅看過都是環境或平台造成。整包分五段接起來,**不能當憑證**。
審查都是 AI:設計兩席、程式一席、舊測試一席;**不是專案自己的安全席與驗收席**。

磁碟(除錯版):測試執行檔合計 142.9G,增量快取 19G。推測:可用 60G 在 Linux 一次跑整包會中途爆掉。

## 5. 還沒驗
Mac 真機;一般帳號的 Linux;真的 60G 以上磁碟一次跑完整包;額度真的用完;耗電。#1036 的兩個 Windows 修正我只讀過差異。

## 6. 審查找到什麼
修在本倉的提交;在 ez2-aib 併成 `0520d3a37`。

- **設計兩席(48 條)**,修在 `6bf4f25`:缺工具自己略過卻回綠也要標;不沿用幾分鐘前的量測;名單只能把紅變成「不是證據」;刀跑到一半磁碟滿會假 BIT;一個套件一個套件跑不是同一份程式;不要自己寫第二套清理;說明文件測試不能漏;對帳要目標、測試名兩層。
- **程式一席(20 條,6 條必改)**,修在 `e1b1d74`:環境中途變壞、別種「沒跑」的說法、會改編法的變數、一支紅蓋掉另一個死掉的程式、把「磁碟滿」的字當真、不認得額度用完的說法。
- **真跑後補的 6 項**(沒再請人審),T1–T5 在 `e1b1d74`、T6 在 `85c8a38`:行中間的假結果、子程式被當成跑兩次、`not running` 被當成 `not run`、git 前面擋著腳本要先講、兩行擠成一行、說明文件測試的空間估太大。都是多報,沒有把紅說成綠。

沒修的:
- 寫死日期只認兩種寫法。
- 引擎每把刀前後的磁碟檢查、停了接著跑:等接工具分支。
- Windows 有兩項量不到,目前一定判不合格(故意往嚴走)。
- 第一個執行檔很小時,下一組會一次跳到 40 個,空間會突然掉很多;「作廢再拆半重跑」那條路真跑時沒觸發過。要改:每次最多長兩倍。
- `room::before` 剛好等於下限也放行,工具分支的 `disk::decide` 要大於才放。合併時用嚴的。

## 7. 為什麼這樣設計
| 規則 | 理由 |
|---|---|
| 一律 `--workspace`,只切目標 | 用 `-p` 跑,套件的開關會不同,不是同一份程式 |
| 依目標名分組 | cargo 用名字選,會選到全倉同名的 |
| 目標從 `cargo metadata` 來 | 少一支才看得出來 |
| 沒量過就一次 1 個 | 沒量到不能當「夠」 |
| 只用下限以上的一半,每支當成看過最大的 1.5 倍,最多 40 個 | 連結有暫存檔、快取也在長;1.5 和 40 是抓的,沒有量測依據 |
| 只刪這組的測試執行檔 | 清理越窄越不會刪錯 |
| 分組永遠不回 0 | 「分開才過」的測試存在,沒對照過不能當整包 |

試過又放棄:一個套件一個套件跑;先列全部測試名再分批(要先全部連結完);自己寫清理指令(倉裡有更嚴的 `aib-slice gc`);沿用兩分鐘內的量測;看到「磁碟滿」的字就重跑;用最低優先權在旁邊跑(有時限的測試會假紅)。

## 8. 和工具分支(`feat/knife-fleet-743dd662f2`)重疊
它的 `aib_knife::disk` 只在開跑前看一次;這裡的 `room` 能看每把前後。名字不撞,合併時先兩個都留,之後只剩一套判斷。量可用空間建議改用它的 `aib_sys::diskfree`。
停了接著跑:`knife_fleet.rs:1050`、`:1063` 會拒絕有 meta 或沒有 `knife_uid` 的帳本,要一起改。

## 9. 下一步
1. 等 #1036 的刀跑完。不要重推、不要取消。
2. 舊測試修正不用另開草稿:#1038 已收。它最後定案時再看一次那一行還在。
3. Mac 真機跑:`cargo test -p aib-lease --locked`(那條修正分支)、`cargo test -p aib-xtask -p aib-knife --locked`(#1036)。
4. 專案自己的席審;安全席逐行看 `design/PROPOSAL-test-needs-1222-r1.md`。
5. 可以接工具分支時,才做引擎接線。

## 10. 等負責人決定的
全表在 `design/DECISIONS-env-disk-1222-r1.md`。第 1 到 3 件已處理;第 4 到 8 件還沒回答:

| 問什麼 | 建議 | 優點 | 缺點 |
|---|---|---|---|
| 分批算不算整包憑證 | 先不算 | 不會把「分開才過」當成過 | 磁碟小的電腦拿不到憑證 |
| 60G 門檻 | 不降;Linux 提高到 180G,不到就分批 | 143G 放不進 60G | 180G 用一台推的,Mac 要另外量 |
| 雲端整包能不能當換版憑證 | 不能 | 環境的紅不會蓋住真的紅 | 要在合格的電腦跑 |
| 名單誰點頭 | 安全席逐行 | 不會把真的紅藏進去 | 慢一點 |
| 共用底版的紅 | 先不要 | 不會拿別台的紅當自己的 | 每條線自己跑基準,慢 |
