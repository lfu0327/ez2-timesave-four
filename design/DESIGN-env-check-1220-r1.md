# 開跑前環境檢查(env-check)設計 r1(第 5 件,2026-12-20 22:3x 台北)

狀態:**設計,沒有寫碼;兩審過、Andy 說可以才寫。** 排程見 `PLAN-timesave-optimize-1220-r1.md` 第 5 件。
規定:Rust,不加外部套件,Mac / Windows / Linux 都要能跑。用 `std` 與系統本來就有的指令,不另寫 shell 或 Python。
歸屬:② 快掃除雷(開跑前把環境擋下);程式放在底座 aib,四顆與整包測試都呼叫同一支(skill r32 第 8 節「共用底座是 aib」)。
要先對的:seat-00xxx 的主機環境檢查設計 r3(`cb58abdbb951c65b`,PLAN r4 波 1a)**不在本倉,我沒讀到**。本份補它沒寫的(root、檢查碼主人、各語言工具、管道自測、「環境」標記);寫碼前兩份合成一份,重疊的以兩審過的那份為準。
來源:`skill/ref/suite-env.md` 第 2c 節的表(已是規則,本份把它變成程式)、`handover/` 第 7、8 節、`retro/` 各席。

## 1. 為什麼
每一件都是「沒量就開跑」造成的,全部是程式該擋的:
| 發生的事 | 損失 | 由哪一項擋 |
|---|---|---|
| 12-18 整包三輪作廢:沒 .git、丟背景、nice 10、`GIT_CONFIG_*`、`ulimit -n` 256、`ssh -tt`、和刀同台 | 約 104 分(回顧量到) | E1–E8 |
| 雲端用 root 跑:權限測試不生效、git 對別人擁有的資料夾報「dubious ownership」 | 1 項停掉、假紅(12-20) | E9、E10 |
| 雲端沒有 ssh / ssh-keygen / git:aibd 55 項 + 3 套件 7 項固定失敗,每條線都要先跑底版逐項比 | 每線多跑一次底版(沒量總時數) | E11、第 4 節 |
| 舊 git 2.39.5 | 23 把假 SURVIVED | E11 |
| `CARGO_INCREMENTAL=0` | 每把約 7 秒變約 45 秒 | E7 |
| 寫死日期的測試 20:00 變紅;台北午夜 / 時區案例 | 約 30 分 + 整包重跑;約 90 分 | E12 |
| 磁碟:基準要約 33G、有台只剩 723Mi | 跑到一半停 | E13(量法交給磁碟設計) |
| 測試用的假 AI 程式在雲端收不到輸入 | 測試假紅 | E14 |
| 回報時間寫成未來 | 收據不可信 | 時間由程式印(第 3 節) |
「root 使用者」在 12-18/19 所有回顧裡都沒出現,是 12-20 雲端的新問題。

## 2. 量什麼
分兩級:**必要**(不符就不開,結束碼 1)與 **記錄**(不擋,但會把需要它的測試或刀標成「環境」)。量不到 = `unknown`,必要項的 `unknown` 當不符(往重走)。
| # | 項目 | 要是 | 級 | 怎麼量(Rust,不加套件) |
|---|---|---|---|---|
| E1 | 倉 | git clone 的、頭與樹對得上、工作樹乾淨 | 必要 | `git rev-parse HEAD`、`git status --porcelain` 0 行 |
| E2 | 終端機 | 沒有(標準輸入不是終端機) | 必要 | `std::io::IsTerminal` |
| E3 | 不丟背景 | 有活著的父程序;不是 nohup | 記錄 | Unix 看 `SIGHUP` 是否被忽略只能靠指令,改印父程序號與連線型態;Windows 印「不適用」 |
| E4 | 開檔上限(軟) | ≥ 4096 | 必要 | Unix:`sh -c 'ulimit -Sn; ulimit -Hn'`;Windows:不適用 |
| E5 | nice | 0 | 必要 | Linux 讀 `/proc/self/stat` 第 19 欄;Mac `ps -o ni= -p <pid>`;Windows 印優先等級(記錄) |
| E6 | `GIT_*` | 沒有任何一個 | 必要 | `std::env::vars()` 篩名字;只印名字不印值 |
| E7 | `CARGO_*` | 只印名字;`CARGO_INCREMENTAL` 另印值(不是秘密,會改每把秒數) | 記錄,值寫進帳本表頭 | 同上 |
| E8 | 獨用 | 沒有別的 cargo、不和刀或瀏覽器實走同台 | 必要 | Unix `ps -A -o comm=`;Windows `tasklist /fo csv /nh`;只比程式名 |
| E9 | **root / 系統管理員** | 不是 | 記錄(見第 4 節) | Unix:在暫存夾建一個檔,讀 `MetadataExt::uid()`,0 = root(不用 libc);Windows:`whoami /groups` 找高權限等級 `S-1-16-12288` 或系統等級 `S-1-16-16384` |
| E10 | **檢查碼主人** | 跑的人 = `.git` 的主人 | 記錄;不同時先試 `git -C <root> rev-parse`,失敗才標 | Unix `MetadataExt::uid()` 比 E9;Windows 印「沒查」 |
| E11 | 工具 | git ≥ 2.40(`/usr/bin/git` 與 PATH 上的各印);ssh、ssh-keygen;各語言的工具與版本(第 5 節) | git 必要,其他記錄 | 各自 `--version`,找不到 = `missing` |
| E12 | 時間與時區 | 印本機時間、UTC 時間、時區名、離午夜幾分鐘 | 記錄;離當地午夜 < 30 分 ⇒ 印警告 | Unix:`TZ` 變數,否則 `/etc/localtime` 指向的名字;Windows:`tzutil /g`。時間用 `SystemTime` |
| E13 | 磁碟 | 開跑前可用空間夠(數字由 `DESIGN-disk-batch-1220-r1.md` 算) | 必要 | 沿用 `aib_knife::disk` 的量法(沒讀到,寫碼前對) |
| E14 | 管道自測 | 子程序收得到標準輸入、送得回輸出 | 記錄 | 叫自己一次(`current_exe` 加一個隱藏參數),寫一行、讀回同一行,5 秒上限 |
| E15 | 版本 | rustc、cargo、作業系統 | 記錄 | `--version`;作業系統用 `std::env::consts` + `uname -sr` / `ver` |

## 3. 指令與輸出
`aib-xtask env-check [--for suite|knife|build] [--lang rust,js,...] [--root DIR] [--out ENV.json]`
- 第一行:`ENV-CHECK v1 at=<本機時間> utc=<UTC 時間> tz=<時區名> os=<os>`。**收據與回報的時間都從這一行抄**,不憑人填。
- 每項一行:`ENV <E號> ok|bad|missing|unknown <值> [<為什麼>]`。值不印秘密:環境變數只印名字;路徑只印相對於倉的部分;不印主機名、帳號名、位址。
- 最後一行:`ENV-CHECK required_bad=<n> recorded=<n> env_sha16=<ENV.json 的雜湊前 16 碼>`。
- `ENV.json` 給收據第一段和帳本表頭用;同一份內容的雜湊 = **環境指紋**。
- 結束碼:0 必要項全符;1 有必要項不符或量不到;2 呼叫錯了。沒有「先跑再說」的開關。
- `--for` 只決定哪幾項是必要:`suite` 用第 2 節全表;`knife` 不要求 E1 的「工作樹乾淨」(引擎在自己的乾淨根跑);`build` 只要 E6、E7、E11、E13。

## 4. 「環境」怎麼標,不重跑
- 一份名單 `docs/policy/test-needs.tsv`:`測試名<TAB>需要`,需要只能是固定的字:`git`、`ssh`、`ssh-keygen`、`not-root`、`desktop`、`browser`、`stdin-pipe`、`windows`、`macos`。名單由安全席審(和 suite-env「名單由安全席定」同一條規矩);沒寫在名單上的測試,當成什麼都不需要。
- **整包測試**:跑完,紅的那條如果在名單上、而它要的那一項在 ENV.json 是 `missing` 或 `bad`(或 E9 是 root 而它要 `not-root`)⇒ 標「環境」。
  - 「環境」的不重跑、不算過、不算紅;列進「要到實機測的」清單(第幾支、要什麼、在哪種機器)。
  - 名單外的紅照 suite-env 原規矩:環境合格還紅 ⇒ 不送換版單、先找原因,**不准再跑一次看會不會綠**。
- **跑刀**:那把刀指定的測試在名單上、需要的那一項缺 ⇒ 引擎不跑那把,寫一列 `NOT-RUN`,`why` 寫 `env:<缺的那一項>`。
  - NOT-RUN 照底線算「沒跑成」⇒ 那一輪不當換版憑證,要到有那一項的機器補跑。**刀一把都沒少,只是不在這台假咬或假不咬。**
- **底版比對可以少跑(要審)**:同一個底版頭、同一個環境指紋,底版的紅只跑一次,寫成 `BASE-RED-<頭前 10>-<指紋前 16>.json`,各條線讀同一份,不各自重跑。換頭或換指紋 ⇒ 重跑。這只用來比「是不是本來就紅」,**不當任何一條線的整包憑證**(整包任何換版都不能少)。
  - 優點:雲端每條線省一次底版全套。缺點:多一個要信的檔;它由誰寫、怎麼核要安全席定。我建議做,但放在 E1–E15 之後的第二步。

## 5. 給 aib 用戶的多語言(skill r32 第 8 節)
- 各語言的轉接(放在 aib)多回答一題:「這個專案要哪些工具、最低版本、怎麼印版本」。env-check 照 `--lang` 讀轉接,印 E11 的語言那幾行。
- 第一批建議(Andy 還沒定):Rust(cargo、rustc)→ JS/TS(node、npm 或專案鎖檔指定的那一個)、PHP(php、composer)→ Python(python3、pip)。
- 轉接說不出來 ⇒ 那個語言印 `unknown`,`--for suite` 時算必要項不符(往重走,不猜)。
- 用戶的程式在 aib 沙盒裡跑:env-check 只量,不安裝、不改設定、不連網路。

## 6. 安全
- 只讀:不改環境、不設 ulimit、不裝工具、不碰 git 設定(**不**為了 E10 自動加 `safe.directory`;那是 Andy 或主機主人決定的事)。
- 印出的字掃一次主機名、帳號名、位址(和 round 設計 RD11 同一支掃描);環境變數一律只印名字(E7 的 `CARGO_INCREMENTAL` 例外,值只有數字)。
- 叫的外部指令只有第 2 節表上那些,固定參數,不從環境或檔案組指令。
- 名單 `test-needs.tsv` 席寫得到,所以它擋的是忘記不是作假;換版收據仍要安全席看「環境」那一欄。

## 7. 三平台
| 項目 | Mac | Linux | Windows |
|---|---|---|---|
| E1、E2、E6、E7、E11、E12、E14、E15 | 做 | 做 | 做 |
| E4 開檔上限 | 做(`sh`) | 做 | 不適用,印「不適用」 |
| E5 nice | `ps` | `/proc` | 印優先等級(記錄) |
| E8 獨用 | `ps` | `ps` | `tasklist` |
| E9 root | uid | uid | `whoami /groups`(要驗) |
| E10 主人 | uid | uid | 印「沒查」 |
| E13 磁碟 | 照磁碟設計 | 同 | 同 |
not_yet_mac_verified、not_yet_linux_verified、not_yet_windows_verified。Windows 量法是 suite-env 一直缺的那一半,本份第一次寫,要在 Windows 實機驗。

## 8. 耗電
- 閒著 0:不是常駐,量完就結束。沒有計時去問。
- 忙時:一次約 15 個短指令(各自 `--version` 等),估 1–3 秒〔估,沒量〕。同一台、同一個頭 2 分鐘內的 ENV.json 可以沿用(和 round 的點名同一個時間),不重量。
- 管道自測(E14)多起一個自己,5 秒上限。
- 瓦數沒量。

## 9. 測試與刀(兩個方向:測試證明對的時候過、錯的時候擋;刀證明測試真的會抓)
| | 測試 | 刀 |
|---|---|---|
| EC1 | 有 `GIT_DIR` ⇒ E6 bad、結束碼 1;只印名字不印值 | 把「有 GIT_* 就 bad」拿掉 / 印出值 |
| EC2 | 軟上限 256 ⇒ bad;4096 ⇒ ok;量不到 ⇒ unknown 也當 bad | 門檻改成 256 / unknown 當 ok |
| EC3 | 假的 uid 0 ⇒ E9 印 root;需要 `not-root` 的紅標「環境」,不重跑 | 把 root 判斷反過來 / 標「環境」後又重跑一次 |
| EC4 | `.git` 主人和跑的人不同、git 也讀不了 ⇒ E10 bad;讀得了 ⇒ ok | 只看主人不試 git |
| EC5 | 缺 ssh-keygen ⇒ 名單上要它的測試標「環境」;名單外的紅仍是紅 | 名單外的紅也標「環境」 |
| EC6 | 刀的測試要 `not-root`、在 root 跑 ⇒ 帳本一列 `NOT-RUN why=env:not-root`,那一輪不當憑證 | 寫成 BIT / SURVIVED / 不寫列 |
| EC7 | 第一行時間來自 `SystemTime`,和 ENV.json 同一刻;離午夜 29 分印警告、31 分不印 | 時間由參數帶入 / 界線改掉 |
| EC8 | 管道自測讀回不同的字或 5 秒沒回 ⇒ missing | 上限拿掉 / 不比內容 |
| EC9 | 輸出與 ENV.json 裡找不到主機名、帳號名、位址 | 印出 `HOSTNAME` |
| EC10 | `--lang php` 而轉接說不出 ⇒ unknown,`--for suite` 結束碼 1 | unknown 當 ok |
| EC11 | 同頭同指紋的 BASE-RED 讀同一份;換指紋 ⇒ 重跑 | 換指紋仍沿用 |
| EC12 | 必要項全符 ⇒ 0;任一 bad ⇒ 1;沒有參數可以略過 | 加一個略過的開關 |
每支測試用假的量測(把「量」做成可以替換的一層),最後在三個平台各真跑一次;雲端那次 root 的結果正好拿來對 EC3、EC6。

## 請審
- 安全席:第 4 節名單的字、刀標 `NOT-RUN env:` 的意思、BASE-RED 共用要不要做、第 6 節不自動加 `safe.directory`。
- 驗收席:第 2 節必要 / 記錄的分法有沒有比 suite-env 鬆(不准鬆)、E9 Windows 量法。
- seat-00xxx:和你的環境檢查 r3 合成一份。
實際跑過:無。只讀:本倉 `skill/ref/suite-env.md`、`handover/`、`retro/`、`engine/xtask-src/`。
