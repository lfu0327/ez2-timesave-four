# 指令

(從 r19 搬來,字沒改,只拿掉版本記號。和 SKILL.md 不一樣時,照比較嚴的那一句,並告訴統籌。)

更正(seat-00xxx 讀碼,12-19):`knife-fleet run` 不看 AIB_KNIFE_BASELINE_ONCE、AIB_KNIFE_FAIL_FIRST,已刪。`knife-affected` 12-18 跑過一次,aibd 的刀全部列「要跑」。

## 2b. 實際指令(引擎席 12-18 給的;都在測試機、被測樹的根目錄跑;`$X` = 工具樹的 aib-xtask)

實跑過的:
- 對錨:`(cd $REPO && $X knife-anchors)`
- 編得過:`$X knife-precheck --base $BASE --head $UNDER .` —— 它會把刀打進給它的那棵樹,**要給一棵用完就丟的工作樹**;編譯夾另給(`CARGO_TARGET_DIR`),跑完刪(這個夾放過刀,**永遠不留給別段用**),不然後面的磁碟門檻會量錯。
- 分派:`$X knife-fleet plan --commit $UNDER --hosts <台:os>,<台:os> --os macos --source <刀檔>… [--secs <舊帳本>…] --out PLAN.json`
- 跑(每台各一次、各拿自己的租約):`env RUSTFLAGS=-Dwarnings $X knife-fleet run --plan PLAN.json --host <這台> --repo $REPO --ledger ledger-<這台>.jsonl --run-id <名> --root-gb 17 --floor-gb 15`(17 只適用小刀;帶整包基準的刀要照步 2 的磁碟估法另給,而且引擎開跑後不再看磁碟)
- 續跑:同一行加 `--continue <那份帳本的 sha256 全 64 碼>`
- 合併:`$X knife-fleet merge --plan PLAN.json --out RECEIPT.md --sums SHA256SUMS <各台帳本>…`;沿用列抽查:`$X knife-fleet audit --ledger L --spot S`

還沒在測試機跑過的(只讀過碼,第一次跑要照實回報):
- `$X knife-affected --event pull_request --base $BASE --head $UNDER [--source <刀檔>]… [ROOT]`。三個坑:`--event` 不是 pull_request 就全部算「非跑不可」;改到 Cargo.toml、Cargo.lock、scripts/、.cargo/ 等固定清單也全部算;它要 `cargo metadata --offline` 讀得到。
- `knife-baseline`、`knife-shards`:輪次裡沒用到(基準用引擎的 BASELINE_ONCE),沒有驗過的指令。


**B. 估時間只用帳本的秒數 〔歸 ④ 多機智配〕**
- 任何「等哪一台、誰先誰後、要不要多開一台」的決定,先算再定,不用印象。12-18:抽核 20 把估 20–30 分,實際 152 秒;統籌照錯的估計把它排在第二台後面。
- 指令(只讀檔,這台 Mac 可跑):`node ~/.ez2-aib/pending/TOOL-knife-estimate-seat-9axxx-1219-r2.cjs <PLAN.json 或刀清單檔 或 -> <舊帳本.jsonl>…`。它印把數、帳本裡有列的幾把、沒有列的幾把(用平均補,平均與中位數都印)、最長一把、一台跑完的總秒數。現行檔是 `TOOL-knife-estimate-seat-9axxx-1219-r2.cjs`(沒有列的改用平均補、印沒有列的各在哪一類、超過一成印 UNRELIABLE)。對過的只有:一份 20 把的清單一次(估 160 秒、實際 152 秒);驗收席另對兩份帳本估自己(10867 對 10908、10075 對 10046)。**沒驗:拿舊帳本估另一台或另一個頭準不準。**
- 估的數**只用來排順序**,不能當「可以少跑 / 可以不等」的依據。同一把在多份帳本有列時取最後讀到的那一列。**它在 UNRELIABLE 或 unreadable 不是 0 時結束碼仍是 0:要看字,不能只看結束碼;印了 UNRELIABLE 或 unreadable 不是 0 就不採用。** 編號帶尾巴的刀(例 …-2)它會少數一把。
- **用帳本估的時候不要再另外加冷編**:帳本那一把的秒數已含當時的編譯(抽核第一把 71.43 秒在帳本裡;20 把加起來 151、牆上 152)。帳本裡沒有列、又要重編 Rust 的刀才另外估(第一台從空編譯夾到跑完第一支 aibd 測試量到 47 秒、71.4 秒;別台寫「沒量」)。
- 估的數寫進開跑前的預期;跑完記實際。差超過兩成記進第 4 節指的清單。
- 畢業:`knife-fleet plan` 自己印每台預估秒數(not_yet_windows_verified)。

**C. 開跑前核開關真的生效 〔歸 ② 快掃除雷〕**
- 開跑的第一行貼引擎印的 `RESUME-CONFIG …` 原文,**逐項對這一輪要的值**;有一項不是要的值就停,不跑完再說。
- 〔r11 更正,引擎席、安全席、驗收席三席都讀過碼〕**fail_first 只管刀的先後順序**(743dd662f2 的 runner.rs:918,order_knives;knife_fleet.rs:603 把它寫死成開,但開或關都不影響一把刀報幾個紅名)。頁面刀只報一個紅名,是因為頁面測試第一個不成立就結束(ws-static.test.cjs 的 ok / die)。12-19 為了要「每把所有紅的名字」排了 246 把:**前提就錯了**,不只是開關關不掉;跑完沒有新資訊(結果與最終輪逐把相同,只證明同頭同樹重跑可重現)。r9 / r10 這裡原寫「寫死、關不掉所以白跑」,以這一條為準。**要全部紅名得改頁面測試,另卡,r46 不排。**
- 排一輪之前,這一輪要靠的每個開關寫一行「它在哪一行碼生效 / 引擎哪一行會印出來」;寫不出來就先問引擎席。**開條件的人(審查、統籌)也要先查那個開關存在**,不開做不到的條件。
- 畢業:引擎收 `--expect <鍵=值>`,不符以非 0 結束。做好之後:當憑證的輪一律帶 `--expect`(commit、計畫 sha256、開關值,完整值),沒帶不當憑證。
