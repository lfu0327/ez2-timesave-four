# 把穩定的程式寫成 Rust,放回省時四外掛(排程草稿 r4,seat-9axxx,12-19 17:2x)

Andy 12-19 16:3x:「一定要注意用rust開發…安排開始把所有穩定的程式開發成rust 回到對應的四外掛中」。
**這句 = 四外掛的 Rust 可以開始寫**(取代 12-19「rust 不要馬上寫」)。照樣成立:做法先過兩審才寫碼;會讓刀少跑的還要 Andy 點頭;本機不編譯;不推、不合併。
草稿 r4:加了「計畫對原始碼」「少做白工」兩件(NOTE-timesave-more-savings-seat-9axxx-1219.md)、成績單先擱著;規定寫在 DEV-RULES r36–r45 草稿。已併 seat-00xxx、seat-18xxx、seat-b5xxx、seat-aexxx 四份回顧;只差 seat-39xxx(目標 17:15)。到了就定稿送兩審。

## 現在的實況(讀碼,12-19)
- ③ ④ 的引擎已經是 Rust(knife-fleet plan / run / merge / audit、續跑、基準共用),**但只在工具分支 743dd662f2,r46 的頭 04311eb392 裡沒有**。產品裡等於沒有這兩顆。
- ② 對錨、編得過、刀名在主線;外掛 aib-skipstop 0.4.6 裝著。
- ① 沒有程式。結果頁的資料靠統籌的暫時腳本(hosts.py、env.py、mkin8.py、gen2.cjs、rel.py、sync8.sh):這些不准進產品,要由 timesave_view 取代。
- 已有設計可以直接接:DESIGN-timesave-page-seat-18xxx-1218(結果頁資料)、DESIGN-rollcall-idlefill r6(④)、DESIGN-knife-record-reuse r5(③)、OPT r10 第三節的排序。

## 什麼叫「穩定」
做過 3 輪以上、結果一致、最近一輪沒改規則。不到的先寫「只記錄」版,和手做的對照 3 輪才接上。

## 順序(r3,併入 seat-00xxx 54167b9703b10606、seat-18xxx 88f97a912b6427f1、seat-b5xxx 0d745542e7f84a52、seat-aexxx e09686a6be34ce01)
| 波 | 做什麼 | 哪顆 | 放哪 | 誰寫設計 | 會不會讓刀少跑 |
|---|---|---|---|---|---|
| 0a | **沒改東西也重編主程式**:aib-cireuse/build.rs 盯著不存在的 `.cargo`,每次 cargo 都重編 aibd。第三台量到 19 秒裡 17.9 秒在編譯(seat-18xxx 量;我對過碼) | 共同 | crates/aib-cireuse | seat-18xxx(58a01b95ed56ff64,兩審都可以) | 不會 |
| 0b | 工具分支(③④ 引擎)併回主線;試併 0 衝突、沒編沒測;動到 aib-sys,要整包 | ③④ | xtask、aib-knife、aib-sys | seat-00xxx | 不會 |
| 1a | 開跑前主機環境檢查,小主機「環境」頁讀同一份 | ②④ | aib-lease hosts | seat-00xxx | 不會 |
| 1b | 一個指令開一輪:先測完沒改過的樹、出錯就停、停了也印合計、每把前查空間(佇列要先修好:有一把跑不成就不結束、協調停了還會開跑;在那之前用 plan 分台)。取代約 60 支腳本 | ②③④ | knife-fleet round | seat-18xxx | 不會 |
| 1h | **計畫對原始碼**:run 與 merge 自己從那個頭重列、整筆比(含指令);印全庫幾把、排了幾把、少了哪些;指令黏字、只給別的平台的先挑出來。seat-afxxx 說這件該第一個做;12-19 手做抓到 19 把 | ②④ | knife-fleet run / merge | seat-00xxx(跟引擎 5 個 M 同一輪) | 不會(只會多擋) |
| 1i | **少做白工**:編譯夾在同頭同席的下一段留著(條件照 seat-aexxx、seat-afxxx 技能 r22 審稿:檔案時間更新、自家成品清掉、基準重跑、上限與到期);同頭的開跑前檢查只做一次;頁面刀走輕租約,不等整台 | ②③④ | 引擎、aib-lease | seat-18xxx | 不會 |
| 1j | 刀檔整理:41 把跑整個模組的縮到一支測試、43 把補 `--lib` / `--test`、51 + 1 把指令黏字拆開;改過的重跑到咬 | ② | 刀檔 | 各席改自己的 | 不會 |
| 1c | 結果頁:**先把 timesave_view 與現在那一頁(r17)逐欄對出一份資料格式**,再做頁面;取代舊的 saved.html,不加第二頁;20 秒沒人動就停、打開讀一次 | 四顆 | aibd、apps/web | seat-18xxx(資料)+ seat-b5xxx(頁面) | 不會 |
| 1d | 小主機卡:對內 / 對外 / 環境(Andy 點頭) | ④ | aibd、apps/web | seat-18xxx + seat-b5xxx | 不會 |
| 1f | **收據核對**(唯讀):雜湊、頭與引擎、數字重算、計畫減帳本、各平台有沒有跑、基準綠、錨點三個 0;印 對 / 不對 / 沒驗 | 共同 | aib-xtask receipt-check | seat-aexxx 寫規則、seat-00xxx 寫設計 | 不會 |
| 1g | 頁面刀試咬 knife-try:自己鎖樹、收齊紅的那幾條、和註解比;沿用引擎的頁面刀判法 | ② | aib-xtask | seat-b5xxx | 不會 |
| 1e | 小件:覆蓋核對、帳本加引擎與工具鏈版本、signlint 加「變數接中文」、頁面字對用字表、頁面刀預設秒數、刀檔小幫手沒定義 | ③ | knife-fleet cover、aib-signlint | seat-00xxx | 不會 |
| 2a | aibd 的 build.rs 讀哪些檔,核過才讓 `knife-affected` 對主程式有用 | ①③ | xtask | seat-00xxx + 安全席 | 會,要安全席 |
| 2b | 分級只出紀錄,和 AI 手做的逐把比 3 輪 | ① | aib-xtask | 等 2a | 不會(只記錄) |
| 2c | 寫死日期、旁線提交 | ② | aib-xtask | seat-39xxx | 不會 |
| 3 | 分級真的生效、空檔自動補跑(要先有 1b 的煞車)。**成績單沿用先擱著**:照 r46 實算只省約 5%(seat-aexxx 24cd0341b4e08f0c),連兩版淨省 10 台小時以上才再談 | ①③④ | 以上各處 | 安全席 + Andy 點頭才做 | **會** |

## 每一件都要有
Rust(R1)· Mac 和 Windows 都能用、Linux 相容(R16,交件分三個平台寫狀態)· 每道擋一條測試一把刀、兩個方向(R18、R26)· 四語(R22)· 不輪詢(R2、R13)+「耗電」一節(NOTE-energy-rule)· 主機名不進程式庫(R28)· 外掛關掉就回到完整輪。
做好一件,技能對應那一步改成一行指令、原文刪掉:技能只能變短。

## 還沒定
- 12-19 17:02 起八席都在,審查兩位齊。引擎 42 顆:seat-aexxx 全部讀完,共 5 個 M 要改(2fecb6c23ab949c0、9c8a34a865151c34、39e1fdb22555f450);seat-afxxx 還要審丙 6 顆改後的版本。**0a(沒改也重編)和 0b(引擎併主線)排同一輪**:重編有一部分是引擎 12-17 加 .git 才開始的(seat-aexxx 讀碼推的)。
- 改一行頁面樣式就讓 aibd 的刀全部列「要跑」(knife_affected.rs:105):和 2a 一起解,要安全席。
- 波 0 併進哪一版(r47?),等 seat-00xxx 回答。seat-00xxx 的兩份設計(環境檢查 r2、出錯就停 r2)seat-aexxx 12-19 都判要改,等 r3。
