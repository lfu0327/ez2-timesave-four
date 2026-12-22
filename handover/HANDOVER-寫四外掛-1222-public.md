# 交接：寫四外掛（公開版）

這是公開版，完整版在專案資料夾。寫於 2026-12-22 16:51（台北）。

## 接手的人先做這幾步
1. 拿程式（應該是 `e2dd8f048196bb21ed370d744df4d3fa21489993` 或更新的提交）：
```
git clone https://github.com/ez2app/ez2-aib && cd ez2-aib
git checkout claude/project-thread-aelxka && git rev-parse HEAD
```
2. 編譯和測試：
```
cargo test -p aib-timesave -p aib-timesave-api -p aib-timesave-plugins -p aib-plugin --locked
cargo test -p aib-sys --lib --locked filter && cargo test -p aib-knife --lib --locked live
```
3. 讀設計（本倉同一條分支的 `design/`）：`PLAN-users-order-1222-r3.md`、`DESIGN-four-plugins-alone-together-1222-r2.md`、`DESIGN-four-plugins-delta-1222-r3.md`（和 r2 不同時以它為準）。
4. 先修第二輪審查找到的問題，再請兩個沒看過的 AI 複看，過了才開草稿 PR。清單和細節在完整版。

## 現在到哪
四支外掛（`timesave-grade`、`timesave-precheck`、`timesave-shadow`、`timesave-hosts`）和共用底座 `aib-timesave` 寫好了，全部是 Rust，沒加外部套件。基底是 `902a4b0322d2a2d55efef4e4f63c5b4a033dd9d6`。
**這是進度版，不能發佈。** 第二輪審查的結論是「先修再過」，還有些情況會把沒跑的說成全過。有待修，細節在完整版。

| | 編得過 | 測試跑過 | 真的用過 |
|---|---|---|---|
| Linux | 是 | 是 | 只用過小樣本 |
| Windows | 只有型別檢查 | 沒有 | 沒有 |
| Mac | 只有型別檢查 | 沒有 | 沒有 |

這次的刀 73 把都咬到。這是 AI 自己跑的，不能當放行證據。

## 三個提交差在哪
- `53d6ff86`：第一個進度版。
- `1b8b7d11`：只多一個考題，因為有一把刀沒咬到。
- `e2dd8f04`：`aib-sys` 讀完錯誤訊息才收工，修掉大約十次紅一次的測試。

## 為什麼這樣設計
- **四支程式加一個底座**：要能各自用，也能合用。各自一支才能各自開關；清單、執行、紀錄只放底座一份，外掛沒有機會把某一項拿掉。代價是多一點工。
- **這一版沒有任何外掛能讓東西少跑**：判錯一次，就是把壞的說成好的。先把「它會怎麼說」和真的結果並排記下來，夠準再談。
- **第四支不叫 `timesave-fleet`**：那個名字已經是別的開關，會擋到正在跑的刀。

16 種開關組合重跑一次（約 6 秒）：
```
cargo test -p aib-timesave-plugins --locked --test together every_combination
```

## 試過又放棄的
- 全程式共用一個「誰要聽」：兩輪會互相聽到。改成每一輪一個。
- 用現有的函式叫外掛：一個不能餵資料，另一個資料一大會卡死。改寫 `filter.rs`。
- 接著上次跑時比整個專案的內容：打包一跑完就變，接不起來。改成自己的檔和打包產物分開記。
- 只給 vitest 加「跑一次就停」：別的工具一樣會停不下來。改成測試一律帶 `CI=true`。

## 踩過的坑
- 不要在雲端跑 `crates/aib-lease` 的 `tests/run.rs`，它會停掉整台的程式。
- 只在丟掉也沒關係的副本上試，`check` 會真的執行專案自己的指令。
- `cargo fmt` 以後要重跑 `aib-xtask knife-anchors`，長行拆開後刀的錨點會找不到。
- 草稿 PR 的 macOS 格實際沒跑，綠燈不算證據。
- 「可以沿用」只能看，不能照著少跑。
