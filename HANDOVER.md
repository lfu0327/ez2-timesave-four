# 省時四外掛 — 接手開發總覽

> 給接手開發的 AI:先讀本檔,再讀 `skill/SKILL-timesave-four-r31-1219.md`(規則正本)與 `skill/ref/` 八份細節。
> 本倉是 2026-12-20 的快照,內部資訊已掃除(主機名、席位碼換代稱)。規則文件是給 AI 的操作規範,不是產品功能;引擎程式在 `engine/xtask-src/`。

## 一句話

跑刀(變異測試:故意弄壞程式碼一處,看測試抓不抓得到)一輪上萬把、全跑要十幾台小時。
省時四外掛在不放寬「沒咬到就不算過」底線下,用四招少跑白工:
①預檢分級 ②快掃除雷 ③影子續跑 ④多機智配。固定順序:步0 主機點名 → ①→②→③+④ → 收據/結果頁。

## 底線(第0節,不能放寬)

- 沒咬、沒跑成、壞刀、被快掃標不跑,任一 >0,該輪不當換版憑證。
- 例外只有:安全席逐把列刀號、且真人看得到。判不了往重的那邊走。
- 公開版一把不能少,照全庫跑。
- 沒說話不算咬;紅錯條另記不算咬;例外名單一份、換頭失效。
- 刀號對總數只查漏,不決定不跑;錨點安全類不論新舊都擋。
- 開整輪前審查結清;換版前停好各席才按指紋。

## 四招現況與成效

成效四種分開不相加:省下/擋下/早知道/省下但沒量;只有「省下且有秒數」進總數。
計入總數約13小時;加未算的基準共用實際約46小時(估)。

### ①預檢分級(程式還沒有,AI 手做)
- 五樣輸入缺一全跑;另一席重算不跑堆;不跑堆按種類比例抽30把真跑,1把沒咬整堆改先跑。
- 30把全咬只表示95%把握壞的少於約一成,須寫給真人。
- 換版憑證輪分級跳過預設0,須真人對這一次的話+安全席條件。
- 永遠重清單 r2 不要用;安全席換版後出 r3。r3 也只准加刀;少跑須舊新各算一次逐把看差別,再過安全席與真人。見 `lists/LIST-always-heavy-1219-r2.json`(草稿未生效)。
- `knife-affected` 對主程式目前沒用:主程式 build.rs 不在核過名單,主程式的刀永遠全列要跑;版號例外須程式逐行證明,程式寫好前不用。
- 成效:計入省下0小時,延後約13.5小時(估)是晚點跑不是省;早知道價值在壞消息全在先跑堆。

### ②快掃除雷(工具在主線 xtask)
- 順序:`knife-anchors` → `knife-precheck` → `knife-names`,再手做補洞。
- `scope=0` 是沒查不是過;自寫查核須先放故意弄壞資料抓得到才算。
- 計畫須對原始碼逐把比對;頁面刀核引擎帳本 `failed` 第一個名字與指定紅條,紅錯條不算咬。
- 成效:頁面計0.06小時,擋下未量(擋1把壞刀、跨日假咬、空間不足免整輪作廢)。

### ③影子續跑(引擎只在工具分支,未併主線)
- `--continue <帳本 sha256 全64碼>`;同樹、同台、期限內才沿用(文件寫14天,另一摘要說30天,未裁)。
- 換頭0沿用;換版憑證只算無沿用列。
- 基準共用是最大一筆:第一台跑基準、其餘沿用。
- 成效:頁面計1.94小時,另基準共用約33小時(估,16輪合計)程式已做頁面沒算。

### ④多機智配(引擎同上)
- 租約 `aib-lease`、點名 `aib-lease-hosts`(子指令 hosts,輸出JSON),依帳本實測秒數分台。
- `knife-fleet queue` 與 `--reuse-page` 有 bug 禁用。
- 估時只用帳本秒數,不加冷編;估的數只排順序,不能當少跑依據。見 `skill/ref/commands.md`。
- 成效:頁面計11.0小時。

## 引擎指令(實跑過的,見 skill/ref/commands.md)

```
$X knife-anchors                                  # 對錨,在被測樹根目錄
$X knife-precheck --base $BASE --head $UNDER .    # 編得過;給用完就丟的工作樹,編譯夾另給跑完刪
$X knife-fleet plan --commit $UNDER --hosts <台:os>,... --os macos --source <刀檔>... [--secs <舊帳本>...] --out PLAN.json
env RUSTFLAGS=-Dwarnings $X knife-fleet run --plan PLAN.json --host <這台> --repo $REPO --ledger ledger-<這台>.jsonl --run-id <名> --root-gb 17 --floor-gb 15
# 續跑:同一行加 --continue <帳本sha256>
$X knife-fleet merge --plan PLAN.json --out RECEIPT.md --sums SHA256SUMS <各台帳本>...
$X knife-fleet audit --ledger L --spot S          # 沿用列抽查
```
- 開跑第一行貼引擎印的 `RESUME-CONFIG ...` 原文逐項對;有一項不是要的值就停。
- fail_first 只管先後順序,不影響一把刀報幾個紅名;頁面刀只報一個紅名是頁面測試第一個不成立就結束。
- 還沒在測試機跑過:`knife-affected`(三個坑見 commands.md)、`knife-baseline`、`knife-shards`。

## 停的條件與收據

- 停:1把沒咬;連續3支不同測試沒跑成;空間低於下限。不准再跑一次看會不會好。
- 上一份有沒咬且無人寫已判,該台不准開下一份;沒咬由安全席判。
- 收據 `knife-fleet merge --sums`,收件端自己跑 exit 0 才收;另一席另一台重跑3把,不同整份退回。數字由原始輸出重算不抄。
- 收據固定一節「這個頭上沒真跑的」:全庫幾把、計畫幾把、差額靠哪幾輪帳本、刀檔0把的有哪些、只在CI跑的幾把。見 `skill/ref/release.md`。
- 每輪紀錄格式見 `skill/ref/records.md`(TIMESAVE-round-*.json,沒量到填 null 不填0)。

## 寫成 Rust 的規矩與計畫

- 手做連3輪穩定才寫;少跑刀功能要回放+安全席+真人點頭。
- 計畫見 `design/PLAN-rust-timesave-four-1219-r4-draft.md`:
  波0a 修沒改也重編(build.rs 盯不存在的 .cargo);波0b 引擎併主線(動 aib-sys 要整包);
  波1 計畫對原始碼、收據核對、頁面刀試咬、結果頁;波2 分級只記錄對照3輪;
  波3 分級生效/空檔自動補跑要安全席+真人點頭。成績單擱著。
- 成績單重用擱置(`design/DESIGN-knife-record-reuse-1219-r7.md`):9,518把有效僅926把,淨省約3.4台小時/約5%;連兩版淨省10台小時以上才重開。

## 下一輪五件(design/PLAN-timesave-next5-1219-r2.md)

慢刀縮範圍(41把、19,665秒占36%)、主機自己顧、抽查穩不穩、基準集中、開關刀試20把、安全類永遠舊法。
另 `design/NOTE-timesave-more-savings-1219.md` 9件少做白工:基準集中最多省約2.4機器小時(估)、編譯夾留用等引擎、預檢同頭只做一次、queue自動接、補 --lib/--test、頁面刀輕租約、引擎通知不輪詢。
耗電規則見 `design/NOTE-energy-rule-1219.md`:不定時去問、一次連線拿完、沒人看20秒停動畫、每份設計耗電一節。

## 48小時教訓(各席回顧在 retro/,彙整 design/COUNCIL-*.md 19條)

共同結論:環境要程式量不能靠記憶;沒走引擎結果一律不算;憑證輪不沿用是底線;
規則寫了但沒送到工作席手上是傳播缺口(工作席/安全席讀不到 SKILL-/公告-/DISPATCH- 開頭檔,派工要點貼在信裡)。
代表性事故:磁碟不夠續跑白跑、舊git假活、CARGO_INCREMENTAL=0 每把慢六倍、等機器歸屬4小時49分、
整包作廢兩輪、錨點被別席改斷48小時14次、Windows每版固定等約1小時25分、四外掛在Windows一分鐘沒省到。

## 倉庫地圖

- `skill/` 規則正本 r31 + `ref/`(commands/release/records/cases/details/fastlane/page-events/suite-env)
- `design/` 計畫、設計、掃描、交接(PLAN-rust r4、DESIGN-knife-record-reuse r7、DESIGN-knife-fleet-round r2、DESIGN-knife-spot r2、DESIGN-slow-knife-scope、SCAN-uncounted、COUNCIL、BRIEF、NOTE×2、HANDOFF-agy)
- `engine/xtask-src/` 引擎與快掃工具原始碼快照(knife_fleet、knife_anchors、knife_precheck、knife_names、knife_affected 等26檔)
- `retro/` 各席 LESSON/RETRO/VOTE/OPINION
- `view/` 結果頁(gems4 r34 html + 數據 js;寶石省時數字停在2026-12-19,未重算)
- `lists/` 永遠重清單 r2(草稿)、慢刀清單、空檔補跑索引

## 接手第一步建議

1. 讀 skill r31 全文 + ref/commands.md、ref/release.md。
2. 引擎併主線(波0b)是最大槓桿:併了每輪不用手派;代價動 aib-sys 要整包重跑。
3. ①分級先做波2「只記錄對照」,不要直接生效。
4. 任何少跑刀的改動:回放+安全席+真人點頭,三件缺一不做。
