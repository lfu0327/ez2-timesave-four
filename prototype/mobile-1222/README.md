# 手機 App 量測試做(2026-12-22 到 23,雲端 Linux)

**用完就丟的量測程式,不是產品碼。** 產品只用 Rust。樣本是自己寫的購物小 App,不是用戶的專案。
結果文件:`design/MEASURE-mobile-1222-r1.md`。

| 檔 | 是什麼 |
|---|---|
| `fl/`、`kt/` | 樣本產生器:`node gen.mjs` 做出 Flutter 的 `small`、`big`;Kotlin 的 `small`(一個模組)、`big1`(十倍、一個模組)、`big10`(十倍、11 個模組) |
| `flsel.mjs`、`ktsel.mjs` | 挑出「這次修改碰得到的測試」。Flutter 看原始檔的引用(`flsel-v1.mjs` 是有洞的第 1 版);Kotlin 看編好的類別檔 |
| `aib.init.gradle` | 不改用戶專案,另外加一個 `aibTest` 工作 |
| `flcomb.mjs`、`ktcomb.mjs` | 平常檢查:工具預設 / 試過最快的做法 / 外掛(Flutter 這支的外掛有合成一支) |
| `flsafe.mjs`、`flnm.mjs` | Flutter 都不合成一支:不裝外掛對外掛;不合成對合成 |
| `flfirst.mjs` | 壞的那支排最後,看到第一個紅要幾秒 |
| `flknife.mjs`、`flknbig.mjs`、`ktknife.mjs`、`ktknife2.mjs` | 跑刀 |
| `pit.sh` | Kotlin 現成的改錯工具 PIT |
| `flfuzz.mjs`、`ktfuzz.mjs`、`flholes.mjs`、`ktholes.mjs` | 逐一改錯對答案、刁難題 |
| `results/` | 原始輸出。Kotlin 刀做了 41 把,K17 沒跑成,所以是 40 把 |

`/WORK` 是當時的工作夾。Flutter 3.50.4、Gradle 8.14.3、Kotlin 2.2.21、Java 21、PIT 1.31.1。**下載 Flutter 等於同意 Google 服務條款**,重跑前先問 Andy;這次的已經刪掉。
Android 的工具這台拿不到,iPhone 要有 Mac:都沒量。
