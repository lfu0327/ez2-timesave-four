# 開跑前環境檢查(env-check)設計 r2(第 5 件,2026-12-22 台北)

取代 `DESIGN-env-check-1220-r1.md`。r1 經兩席 **AI** 審(`REVIEW-env-disk-safety-ai-1222-r1.md`、`REVIEW-env-disk-acceptance-ai-1222-r1.md`),兩席都判「要改」;**不是 Andy 自己 aib 裡的安全席與驗收席**,換版要用時可能還要他們審。
Andy 12-22 12:18:「先做環境和磁碟」。本版已寫成程式;程式又經一席 AI 審(`REVIEW-env-disk-code-ai-1222-r1.md`),審出的已改進本文。底版:ez2-aib `base/r40-ui-same` 902a4b03。
規定:Rust、不加外部套件、Mac / Windows / Linux。只量,不改任何設定。

## 0. r2 和 r1 差在哪(一眼看完)
1. **suite-env 那張表沒有一項降成「記錄」**:不丟背景、60G、租約、控制終端機、對的頭,全部是必要。
2. **缺工具而自己略過、卻回綠的測試也標「環境」**,不只標紅的。
3. 只要有一支「環境」,整包就**不是憑證**,結束碼不是 0。
4. **不沿用**兩分鐘前量的:由起 cargo 的同一個程序量,跑完再量一次。
5. 指紋分兩個:整檔雜湊給收據,`env_key` 給比對。
6. **BASE-RED 共用不做**(會少跑底版,留給 Andy 決定)。

## 1. 指令
`aib-xtask env-check --for suite|knife|build [--commit <40 碼>] [--root DIR] [--lease RUN_ID] [--budget-gb N] [--out ENV.json]`
- 用在兩種地方:(a)人或席先問「這台能不能開」;(b)`suite-run`(磁碟設計)在起 cargo 之前,**在自己的程序裡**叫同一個函式。收據只認 (b)。
- 結束碼:`0` 必要項全符;`1` 有必要項不符或量不到;`2` 叫錯了。**沒有略過的開關。**
- `--for suite`、`knife` 沒給 `--commit` ⇒ 2。

## 2. 量什麼
狀態:`ok` / `bad` / `missing` / `unknown` / `n/a`。**必要項的 bad、missing、unknown 都是不符。** S = suite 必要,K = knife 必要,B = build 必要;沒寫 = 只記錄。
| # | 項目 | 要是 | 必要 | 怎麼量 |
|---|---|---|---|---|
| E1 | 倉 | `--show-toplevel` = `--root`;HEAD = `--commit`;印樹;沒有改動 | S;K 不看改動 | `git status --porcelain --untracked-files=all` 0 行,且沒有 assume-unchanged / skip-worktree 的檔。`git worktree` 建的算合格(也是同一份 git) |
| E2 | 終端機 | 三個標準流的輸入不是終端機,**而且** `/dev/tty` 打不開 | S | `IsTerminal`;Unix 開 `/dev/tty`;Windows 看三個標準流 |
| E3 | 不丟背景 | HUP、INT 沒被忽略;父程序不是 1 號 | S、K | Linux 讀 `/proc/self/status` 的 SigIgn;Mac 用倉裡現成的 `sh -c 'kill -HUP $$; exit 7'`;Windows `unknown`(必要 ⇒ 不符,要實機定量法) |
| E4 | 開檔上限(軟) | ≥ 4096 | S | `sh -c 'ulimit -Sn; ulimit -Hn'`;Windows `n/a` |
| E5 | 優先權 | nice 0 | S、K | Linux 從 `/proc/self/stat` 最後一個 `)` 之後數;Mac `aib_sys::prio`;Windows `unknown` |
| E6 | `GIT_*` | 一個都沒有 | S、K、B | `vars_os()`,只印名字 |
| E7 | `CARGO_*` | 印名字;`CARGO_INCREMENTAL` 印 0 / 1 / other | 記錄 | 同上 |
| E8 | 獨用 | 沒有別的 cargo、rustc、rustdoc、clippy-driver、aib-knife、aib-xtask、Chrome / Chromium;**這台的租約是這一輪的** | S、K | `ps -A -o pid=,ppid=,comm=`(取檔名;自己的上層不算)、`tasklist`;租約用 `aib_lease::read_lease`。沒有租約檔、讀不到 ⇒ `unknown`(R37:先拿租約) |
| E9 | root / 系統管理員 | 不是;`chmod 000` 的檔讀不到 | **S**(先照嚴的) | Unix 建暫存檔看 uid 再試讀;Windows `aib_sys::winrun::elevated` |
| E10 | git 讀得了這個倉 | 平常與「關掉全域設定」兩種都讀得了 | 記錄(讀不了 E1 必紅,這項說原因) | 只印代號:`dubious-ownership` / `not-a-repo` / `other` |
| E11 | 工具 | PATH 上和 `/usr/bin/git` 兩支都 ≥ 2.40;PATH 上第一支 git 要是程式本身,不能是擋在前面的腳本(看檔頭 `#!`);ssh、ssh-keygen、node、python3、php 在不在 | git:S、K | git、node、python3、php 用 `--version`;**ssh、ssh-keygen 只查檔案在不在,不執行** |
| E12 | 時間 | 印本機時間、時差、時區名、離午夜幾分 | 記錄;< 30 分 ⇒ `bad`(提醒) | Unix `date '+%s %z'`;Windows `aib_sys::localclock`;`TZ` 對不到 zoneinfo ⇒ `unknown` |
| E13 | 磁碟 | 可用 ≥ 60G(S);≥ 32G(K);≥ 15G(B) | S、K、B | `aib_slice::gc::free_bytes`;見磁碟設計第 2 節 |
| E14 | 管道 | 子程序收得到輸入、送得回輸出 | 記錄 | 叫自己一次,5 秒上限(具名例外,R2) |
| E15 | 版本 | rustc = `rust-toolchain.toml` | S、K | `rustc --version`、`cargo --version` |
| E16 | 會改結果的環境變數 | 沒有 `RUSTFLAGS`、`RUSTC_WRAPPER`、`RUSTDOCFLAGS`、`RUST_TEST_*`、`AIB_PAGE_TESTS_NO_NODE`、`CARGO_PROFILE_*`、`CARGO_BUILD_*`、`CARGO_TARGET_*` 等(只改「同時幾個、放哪裡」的四個除外) | S、K | 固定名單;其他 `AIB_*` / `AIBD_*` / `EZ2_*` / `RUST*` 只列名字 |
| E17 | 登入階段(R47) | Mac 是 Aqua | K(Mac) | `launchctl managername`;其他平台 `unknown`、記錄 |
| E18 | 負載 | 印,不設門檻 | 記錄 | `/proc/loadavg`、`uptime` 的數字 |
| E19 | 寫死的日期 | 測試碼裡落在前 7 天到後 60 天的日期,列檔與行 | 記錄(判不了用的是真時鐘還是假時鐘 ⇒ 寫「沒查」) | 掃 `*.rs` 測試碼,去掉註解;年月日與英文月份 |

- **E9 列必要**:r1 是記錄。兩席都說 root 上的綠不可信,R46 也說沒真的跑到不算綠。先照嚴的;要放寬由 Andy 定。
- **E3 和 `aib-lease run`**:它起的步驟本來就忽略 HUP,`stop.rs` 會少測一段。照規矩算不符 ⇒ 整包要自己拿租約再跑,不經 `aib-lease run`。

## 3. 輸出
- 第一行 `ENV-CHECK v2 for=<哪種> at=<本機時間 含時差> utc=<…> os=<…>`。**回報的時間抄這一行。**
- 每項一行 `ENV <號> <狀態> <必要|記錄> <名稱> <值>`;最後 `ENV-CHECK required_bad=<n> recorded_bad=<n> env_key=<16 碼|none> env_file_sha16=<…>`。
- `env_key` 只含:作業系統與架構、rustc、cargo、兩支 git 版本、是不是 root、工具有無、E16 的名字、`CARGO_*` 名字、上層有沒有 `.cargo/config.toml`。任一是 unknown ⇒ `none`。本版只印,**沒有任何東西拿它來少跑**。
- **不外洩**:值只能是數字、版本、固定的字、環境變數名字(大寫英數底線);git / ssh 的錯誤原文不印;路徑只印類別(`system`、`home`、`other`)。第二層:寫檔前看有沒有家目錄、帳號名、主機名(4 字以上、整個字才比;我們自己會印的字不算),有 ⇒ 不印也不寫檔、結束碼 1,也不說中了什麼。

## 4. 「環境」怎麼標
- 名單 `docs/policy/test-needs.tsv`,從**被測那個提交的 git 內容**讀,印行數與雜湊。一行:`套件::種類::目標::測試名<TAB>需要(逗號隔開)<TAB>理由<TAB>誰同意`。
  - 不准萬用字元、不准重複、需要只能是:`git plain-git ssh ssh-keygen not-root desktop browser stdin-pipe windows macos php python3 node not-nohup`。有一行不對 ⇒ 整份不用、整包不開。名單上的測試在這次的清單裡找不到 ⇒ 列出來,不是憑證。
  - **本版檔裡 0 行**:每一行都要安全席點頭,我只另附建議名單。
- 標法(整包):名單上、需要的東西不是 ok ⇒ `ENV`,**不論紅綠**,原本的結果與原文留著。名單外、綠、但輸出裡有一行以 `skip` 開頭,或有 skipped、not installed、not run、did not run、UNVERIFIED ⇒ `SAID-SKIP`(沒查)。
- `ENV` 或 `SAID-SKIP` > 0 ⇒ `NOT-EVIDENCE`,結束碼 3。名單外的紅仍是紅(1)。**名單只能把紅變成「不是憑證」,永遠變不成過。**
- 環境的紅**不在這台重跑**;要到合格的機器、同一個頭、跑整包,才補得了(不准只單跑那幾支)。
- 跑刀:`aib_knife::needs::before_knife` 回「可以跑」或 `NOT-RUN env:<哪項>`。那一輪不當憑證;到別台補 = **重做一份計畫另跑一輪**,不准用 left_out 拿掉。**接進 `knife_fleet.rs` 等工具分支。**

## 5. 多語言(skill r32 第 8 節)
本版只量 Rust 與上表的 node、python3、php。`--lang` 與各語言轉接等 Andy 定第一批語言再做。

## 6. 三平台
Linux 量法在雲端實跑過才標過。Mac、Windows:`not_yet_mac_verified`、`not_yet_windows_verified`。Windows 上 E3、E5 量不到 ⇒ 必要項不符 ⇒ **Windows 目前一定不合格**(往嚴走),要實機定量法。

## 7. 耗電
閒著 0:不常駐、不計時去問。一次約 15 個短指令。實測秒數寫在交件。瓦數沒量。

## 8. 測試與刀
每項都有「不符擋得下」與「符合放得過」兩邊(判斷是純函式,餵假的量測值)。刀放 `xtask/knives/knives-env-suite.sh`,變鬆、變嚴各有,加一把只改註解的對照刀。
| 舊號 | 現在 |
|---|---|
| EC1–EC5、EC7–EC9、EC12 | 做 |
| EC6 | 純函式做;接進引擎等工具分支 |
| EC10 | 等語言轉接 |
| EC11 | 拿掉(BASE-RED 不做) |
| 新 | E1、E2、E3、E5、E8、E13、E15、E16、E19 各有測試 |

## 9. 留給 Andy
BASE-RED 共用、root / 缺 ssh 的雲端整包算不算憑證、名單每一行誰簽。優缺點在交件。
沒讀到:seat-00xxx 的主機環境檢查 r3。有衝突照嚴的。
