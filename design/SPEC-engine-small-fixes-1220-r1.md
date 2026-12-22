# 引擎小修規格 r1(第 2、4、7 件,2026-12-22 台北)

狀態:**規格,沒有寫碼;兩審過、Andy 說可以才寫。** 排程見 `PLAN-timesave-optimize-1220-r1.md`。
行號照本倉 `engine/xtask-src/` 快照(工具分支 743dd662f2 的內容)。**工具分支不在 GitHub**,寫碼前要對真的分支;行號可能差幾行。
全部**不會讓刀少跑**:第 2、4 件只會讓原本亮綠的變成不綠;第 7 件是修錯。
每件一條測試、一把刀(刀 = 故意改回壞的樣子,測試要紅)。只編 `cargo -p aib-xtask`,開發中只跑這幾條測試;推之前全套 + xtask 錨點檢查 0 問題一次。

---

## 第 2 件:合併收據有「留下沒跑」時不回綠

**現在**
- `plan --os` 篩掉的刀記在計畫的 `left_out_by_os`(`knife_fleet.rs:321-326`、`:365-368`、`:402`)。
- `merge` 讀出總數 `left_out`(`:778-781`),只印在 COUNT 那行的尾巴(`:782`)。
- 結束碼只看 `problems` 與非 BIT 列(`:884`:`Ok(u8::from(!problems.is_empty() || others > 0))`)。⇒ 用平台篩過的計畫,全部咬到就回 0,即使有刀根本沒排。
- CI 才跑的刀(`not_covered_workflow_knives`,`:402`)`merge` 完全不讀。

**改成**
- `left_out_by_os` 每一個平台加一行 `PROBLEM LEFT-OUT os=<os> n=<數>`,進 `problems` ⇒ 結束碼 1。
- 收據加固定一節「這個頭上沒真跑的」:留下沒跑(依平台)、CI 才跑的、合計。數字從計畫重算,不抄。
- CI 才跑的刀:**我建議也算不綠**,另加 `--ci-receipt <檔>` 讓收據附上 CI 那次的結果才轉綠(那個檔要有同一個頭、同一批刀號、每把 BIT)。
  - 優點:收據一把不漏,和底線「公開版一把不能少」一致。缺點:每張收據都要多附一份 CI 結果,手續多一步。
  - 另一案:只印不擋。優點:不改現在的流程;缺點:CI 那幾把仍可能沒人看就換版。

| | 內容 |
|---|---|
| 測試 MG1 | 計畫 `left_out_by_os = {"windows": 3}`、各台帳本全 BIT ⇒ 結束碼 1,收據有 `PROBLEM LEFT-OUT os=windows n=3`;`left_out_by_os` 空 ⇒ 結束碼 0 |
| 刀 | 把加 `LEFT-OUT` 進 `problems` 的那行拿掉 ⇒ MG1 要紅 |

---

## 第 4 件:Linux 上 precheck 編不到的碼標「沒查」

**現在**
- `pick`(`knife_precheck.rs:78-91`)只看刀檔讀不讀得懂,讀得懂就交給 `knife_compile`。
- `knife_compile` 把刀寫進去跑 `cargo check --tests`(`knife_compile.rs:297`),沒錯就印 `KNIFE-COMPILE ok`(`:630`)。
- 刀改的那一行如果在 `#[cfg(windows)]`、`#[cfg(target_os = "macos")]` 底下(或整個檔由 `#[cfg(...)] mod x;` 帶進來),Linux 上根本沒編到 ⇒ 一定「ok」,其實沒查。結束碼 0。

**改成**
- `pick` 多一道:讀「被改的那一行自己」在這台會不會編到。四個地方都看:
  1. 那個檔開頭的 `#![cfg(...)]`;
  2. 上層把它帶進來的 `mod` 宣告上的 `#[cfg(...)]`(一路往上到 crate 根);
  3. 包住那一行的每一層項目(fn、impl、mod 區塊、trait)上的 `#[cfg(...)]`;
  4. `#[cfg_attr(..., ignore)]` 不影響編不編,不看。
- 只認得 `windows`、`unix`、`target_os = "…"`、`target_family = "…"`、`test`、`not / any / all`。其他(自訂 cfg、`cfg_if!`、巨集產生的)⇒ 讀不懂。
- 結果三種:
  - 這台會編 ⇒ 照舊交給 `knife_compile`。
  - 這台不會編 ⇒ 不交;印 `KNIFE-PRECHECK-NOT-CHECKED <at>: built only when <條件>; this host is <os>`。
  - 讀不懂 ⇒ 也不交(往重走),印 `... : cfg not read (<原文前 40 字>)`。
- 第一行最後加一欄 `os_skipped=<n>`(加在尾巴,不改前面欄位的位置)。
- **結束碼:我建議維持 0**,只多印沒查的那幾行。
  - 優點:現有閘門的意思不變;沒查的刀照樣由各平台的主機實跑,一把不少。缺點:只看結束碼的腳本看不到沒查的數目,要讀行。
  - 另一案:新增結束碼 4「有刀這台沒查」。優點:腳本一看就知道;缺點:要改所有叫它的地方。
- 讀 cfg 的函式和 round 設計(`DESIGN-knife-fleet-round-seat18-1219-r2.md` 第 4 節「被改的那一行自己」)**共用一支**,不寫兩份。
- 對照組:在測試資料裡放一把故意寫在 `#[cfg(windows)]` 函式裡的刀,Linux 上要被列沒查;抓不到 ⇒ 測試紅。

| | 內容 |
|---|---|
| 測試 PC1 | 三把刀:一般函式、`#[cfg(windows)]` 函式、`#[cfg(target_os = "macos")] mod m;` 帶進來的檔。在 Linux 上:第一把交給編譯,後兩把列沒查並寫出條件,`os_skipped=2`;自訂 cfg 的第四把列「cfg not read」 |
| 刀 | 讓讀 cfg 的函式永遠回「這台會編」⇒ PC1 要紅 |

---

## 第 7 件:五個小 bug

### 7a `--os` 只讀第一個值
- **現在**:`knife_fleet.rs:322-325` 用 `.and_then(|v| v.first())`。`--os macos --os linux` 只取 macos,Linux 的刀全變成 LEFT-OUT(有印,不是無聲,但錯了;第 2 件做完後會變成假紅)。`--os macos,linux` 才對。
- **改成**:所有 `--os` 值合起來,每個再用逗號切、去空白、去重;不認得的平台名 ⇒ 錯誤結束(結束碼 2),不猜。
- 測試 OS1:`--os macos --os linux` 和 `--os macos,linux` 產生的計畫一模一樣;`--os macso` ⇒ 結束碼 2。
- 刀:改回 `.first()` ⇒ OS1 紅。

### 7b `merge --sums` 只用檔名比對
- **現在**:`knife_fleet.rs:700-712` 的鍵是最後一個 `/` 後面的檔名。兩台帳本都叫 `ledger.jsonl`(不同夾)⇒ 後一個蓋掉前一個,其中一份必定對錯雜湊;路徑用 `\`(Windows)時切不開。
- **改成**:鍵用「相對於 SHA256SUMS 所在夾的路徑」,分隔一律轉成 `/`;SUMS 裡同一個路徑出現兩次 ⇒ `PROBLEM SUM-DUP`;找不到 ⇒ 照舊 `SUM-MISSING`。
- 測試 SM1:`a/ledger.jsonl`、`b/ledger.jsonl` 各自的雜湊 ⇒ 都對;把兩行的雜湊對調 ⇒ 兩個 `SUM-MISMATCH`;用 `\` 寫的路徑一樣對得上。
- 刀:改回只比檔名 ⇒ SM1 紅。

### 7c `latest-progress.json` 兩輪共用一夾互蓋
- **現在**:`knife_fleet.rs:605`,進度檔固定寫在帳本夾的 `latest-progress.json`。兩輪的帳本放同一個夾 ⇒ 互蓋,看進度的人讀到別輪的。aib-knife 自己的預設也一樣(ez2-aib `feat/knife-ci-watch-001c4-1217` 的 `resume.rs:67-76`:沒給 `AIB_KNIFE_PROGRESS_FILE` 就寫帳本夾的 `latest-progress.json`),兩處一起改。
- **改成**:寫在帳本旁邊,名字跟帳本走:`<帳本檔名>.progress.json`。本倉沒有別的程式讀 `latest-progress.json`(搜過);真倉與結果頁寫碼前再搜一次,有讀的一起改。
- 測試 PG1:同一夾兩本帳本 ⇒ 兩個進度檔,內容各是自己的 run_id。
- 刀:改回固定檔名 ⇒ PG1 紅。

### 7d root 跑別人擁有的 checkout 撞 git「dubious ownership」
- **現在**:`docs_only_ci.rs:86-95` 的 `git_env` 把 `GIT_CONFIG_GLOBAL` 指到空裝置。它同時用在測試自己建的暫存倉,和讀真的 checkout 的 `ls_files`(`:113`,叫用在 `:1427`、`:1458`、`:1775`)。用 root 讀別人擁有的 checkout 時,全域設定裡的 `safe.directory` 被關掉 ⇒ git 拒絕 ⇒ 假紅。
- **改成(我建議)**:分兩支:暫存倉照舊隔開設定;讀真的 checkout 的 `ls_files` 不改 `GIT_CONFIG_GLOBAL`,用跑的人自己的 git 設定。
  - 優點:不繞過 git 的安全檢查,行為和人手動下 git 一樣。缺點:真的 checkout 會受使用者全域設定影響(只是列檔,影響小)。
  - 另一案:加 `-c safe.directory=<根>`。優點:一行;缺點:等於替使用者關掉一道安全檢查,不建議。
  - 另配環境檢查 E10(`DESIGN-env-check-1220-r1.md`):主人不同又讀不了 ⇒ 標「環境」,不重跑。
- 測試 GE1:讀真 checkout 的那支所帶的環境變數裡沒有 `GIT_CONFIG_GLOBAL`;暫存倉那支有。
- 刀:讀真 checkout 那支也加回 `GIT_CONFIG_GLOBAL` ⇒ GE1 紅。

### 7e `knife_control.rs:778` 的 `ping -n 30 <ip>`
- **現在**:快照裡 Windows 那一支寫成 `ping -n 30 <ip>`,`<ip>` 是掃除內部資訊時換上的字。照這樣跑,ping 立刻失敗,測不到「跑超過 1 秒」,那支測試在 Windows 會紅。
- **先做**:對真倉那一行。真倉若是本機迴路位址 ⇒ 產品沒壞,只是快照的樣子,本倉加一行註記即可。
- **若要改(不放任何位址)**:Windows 改用 `powershell -NoProfile -Command Start-Sleep -Seconds 30`。不用 `timeout /t`:標準輸入不是終端機時它會立刻失敗。
- 測試:就是現有那支 `a_command_that_does_not_finish_gives_no_verdict`,要在 Windows 實機跑一次。
- 刀:沿用守逾時的那把(現有,7 11 13 那組);Windows 上要咬到。

---

## 三平台
| | Mac | Linux | Windows |
|---|---|---|---|
| 第 2 件 | 同一段碼 | 同 | 同 |
| 第 4 件 | 列出只給 Windows / Linux 的 | 列出只給 Windows / Mac 的 | 列出只給 Unix 的 |
| 7a–7d | 同一段碼 | 同 | 7b、7d 路徑分隔要驗 |
| 7e | 不適用 | 不適用 | 要實機跑 |
not_yet_mac_verified、not_yet_linux_verified、not_yet_windows_verified。

## 耗電
都是一次性的指令,不常駐、不輪詢。第 4 件多讀幾個原始檔的開頭(毫秒級)〔估,沒量〕;不多編任何東西,反而少交幾把給編譯。

## 請審
- 安全席:第 2 件 CI 才跑的刀要不要擋;7d 不加 `safe.directory`。
- 驗收席:第 4 件四個地方夠不夠、讀不懂的往重走;第 4 件結束碼留 0 還是加 4。
- 引擎作者:7c 有沒有別處讀 `latest-progress.json`。
實際跑過:無。只讀:本倉 `engine/xtask-src/knife_fleet.rs`、`knife_precheck.rs`、`knife_compile.rs`、`docs_only_ci.rs`、`knife_control.rs`。
