# 審查紀錄:環境檢查 r1、磁碟分批 r1 —— 安全席角度(AI 審,2026-12-22 台北)

**這是 AI 審查**:由一個沒看過別人意見的新 AI 對著原始碼審,**不是 Andy 自己 aib 裡的安全席**。換版或發布要用時,仍可能要你那邊的安全席再審一次。
審的檔(sha256 前 16 碼):env-check `0e2b64361fc9076d`、disk-batch `7cbc4a8a5400a983`。底版:ez2-aib `base/r40-ui-same` 902a4b03。
**結論:環境檢查 r1 = 要改;磁碟分批 r1 = 要改。** M = 寫碼前必改,L = 應改,N = 註記。「處理」欄是 r2 怎麼改的(由寫設計的人填,不是審查者說的)。

| 號 | 級 | 哪裡 | 問題與證據 | r2 處理 |
|---|---|---|---|---|
| S1 | M | 環境 §4 | 只把「紅」標環境,漏掉「缺工具自己略過卻回綠」。R46:略過 = 沒跑。實例:`aib-cloud-host/src/hostneutral.rs:152、218`(沒 php)、`aibd/src/persona_write.rs:1238`(沒 python3)、`aib-knife/tests/stop.rs:84`(nohup)。root 讀得到 `chmod 000` 的檔 | 改:名單上的,紅綠都標;另抓輸出裡的 skip 字樣;需要字加 php / python3 / node / not-nohup |
| S2 | M | 環境 §4 | 沒寫「環境 > 0」時整包算什麼、結束碼多少 | 改:印 `NOT-EVIDENCE`、結束碼非 0;補跑 = 合格機器跑整包 |
| S3 | M | 環境 §8 | ENV.json 兩分鐘內沿用會假綠:終端機、開檔上限、nice、`GIT_*` 跟著程序走,不是跟著機器走(suite-env 第 52 行) | 改:刪掉沿用;由起 cargo 的同一個程序量,跑完再量一次 |
| S4 | M | 環境 §3、§4 | 指紋 = ENV.json 雜湊,裡面有時間 ⇒ 每次不同;自己挑欄位又會漏 `RUSTFLAGS`、`RUSTC_WRAPPER`、`RUSTUP_TOOLCHAIN` 等 | 改:分 `env_file_sha16` 與 `env_key`(固定欄位);有 unknown ⇒ 不產生 key |
| S5 | M | 環境 §2 | 比 suite-env 鬆:E3 降成記錄;E2 只看標準輸入(`/dev/tty` 仍開得了);E8 沒看租約;E13 沒了 60G;E1 認不出「放在別的倉底下的解開樹」;沒有登入階段(R47) | 改:全部補回必要項 |
| S6 | M | 環境 §4 | `test-needs.tsv` 加一行就能讓紅消失(R24:這種檔不是守門) | 改:只能變成「不是證據」;從被測提交的 git 內容讀;全名;印雜湊 |
| S7 | M | 磁碟 §3、DB12 | 「停了用 `--continue`」現在會被拒:`knife_fleet.rs:1050`(有 meta 就說跑完了)、`:1069`(每列要有 `knife_uid`,補的 NOT-RUN 沒有) | 改:停因 disk 的帳本寫「未完成」;列帶 uid。**等工具分支** |
| S8 | M | 磁碟 §3 | 只在每把之前量,跑到一半滿掉 ⇒ 指定測試因寫不進檔而紅 ⇒ **假 BIT**(`outcome.rs:139` 只看名字) | 改:每把跑完也量,也看輸出有沒有「磁碟滿」 |
| S9 | M | 磁碟 §4 | 一個套件一個套件跑,features 不同,不是同一份程式(`aibd/Cargo.toml:89`、`aib-cloud-host/Cargo.toml:53`) | 改:一律 `--workspace`,只切目標 |
| S10 | M | 磁碟 §4 | 「分批前列出測試名」要先全部連結完,正是空間不夠的那一步;漏整支測試檔也對得上 | 改:總表從 `cargo metadata` 的目標來,再每組對名字 |
| S11 | M | 磁碟 §5 | 刪 `target/` 會刪掉「把刀拿出來」的還原紀錄與鎖(`runner.rs:184-203`) | 改:本版不刪整個 `target/`;要刪的交給 `aib-slice gc` 並補這條 |
| S12 | M | 磁碟 §5、§6 | 「自己的」認法不夠安全;倉裡已有更嚴的 `aib-slice/src/gc.rs:11-40`,不該平行寫第二套;`CARGO_TARGET_DIR` 可能是全席共用 | 改:不另寫 `clean-after`,用 `aib-slice gc`;共用的 target 不碰 |
| S13 | L | 環境 §4 跑刀 | 缺環境的刀到別台補,合併程式會判 `WRONG-HOST` / `TWICE`(`knife_fleet.rs:102-127`),人會改用「從計畫拿掉」繞過 | 改:寫明重做計畫另跑一輪,不准用 left_out。**等工具分支** |
| S14 | L | 環境 E9 | uid 不是 0、帶 `CAP_DAC_OVERRIDE` 一樣讀得到 000 的檔 | 改:加行為探測 |
| S15 | L | 環境 E10 | 只比 `.git` 主人會漏;以 git 自己的回答為準 | 改 |
| S16 | L | 環境 §2 | `ssh-keygen` 沒有版本旗標、不帶參數會進問答;`ver` 是 cmd 內建;`SystemTime` 沒有本機時間;`ps comm` 截 15 字;stat 要從最後一個 `)` 後數 | 改:逐項換量法 |
| S17 | L | 環境 §3、§6 | git 錯誤原文帶家目錄;兩支 git 印路徑相衝;`TZ` 可以是任何字;掃短主機名會每次都中 | 改:只准固定欄位與固定字集;路徑印類別 |
| S18 | N | 環境 §3 | ENV.json 要寫 `for=`;雲端平台自己就設了 `GIT_*`,E6 必紅;5 秒上限要照 R2 | 改 |
| S19 | L | 磁碟 §6 | 「有程序開著那個夾」只看開檔會漏掉正在執行的 | 不適用:本版只刪自己剛跑完的測試執行檔 |
| S20 | L | 磁碟 §5 | `clean-after` 條件太少(遠端頭、stash、等續跑的帳本、共用工具鏈) | 改用 gc;差的條件列成待補 |
| S21 | L | 磁碟 §2 | 「這台已用」沒定義;額度只准讓可用變小;已有 `aib_slice::gc::free_bytes` | 改 |
| S22 | L | 磁碟 §3 | 根是一輪一個不是每把一個(`runner.rs:824`)⇒ 會重複扣,提早停 | 改:估「還會再長多少」 |
| S23 | N | 磁碟 §5 | 刀在跑時不清快取 | 照做 |

## 會讓刀或測試少跑、要真人決定的(審查者意見)
1. **BASE-RED 共用**:少跑底版基準。先不做;優點是每條線省一次底版全套,缺點是那一份錯了,所有線都會把真的新紅當成本來就紅。
2. **「環境」的測試只到實機單跑那幾條**:比 suite-env 鬆。建議不放寬。
3. **分批結果當整包憑證**:建議先當「早知道」。
4. **磁碟門檻從 60G 改成估計值**:建議分批另立門檻,不分批仍 60G。
5. `NOT-RUN env:` / `why=disk` 本身沒有少跑,前提是 S7、S13 修好、該輪不當憑證。

## 查過、沒問題的
`NOT-RUN` 會讓合併非 0;停在兩把之間、查到原因再續(R41);必要項 unknown 當不符;名單外的紅不重跑;不自動改 git 設定、不裝工具、不連網;Linux 的 ulimit、stat、df、localtime 量法有輸出。

實際跑過:Linux(root)上試 git 主人不符三種、外層倉誤認、status 兩種藏法、控制終端機、nohup 的 SigIgn、CAP_DAC_OVERRIDE、執行中程式的刪除、ps 截字、小 workspace 的 features 對照。
只讀過:兩份設計、suite-env、SKILL r31、DEV-RULES、knife_fleet.rs、runner.rs、outcome.rs、gc.rs、aib-lease。
沒查到的:工具分支的 `aib_knife::disk` 與 `resume`、主機環境檢查 r3;Mac / Windows 全部沒驗。
(本檔是審查全文整理成表,每條結論與證據位置照原文,字有縮短。)
