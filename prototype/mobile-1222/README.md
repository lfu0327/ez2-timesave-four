# 手機 App 量測試做(2026-12-22,雲端 Linux)—— 還沒量完

**用完就丟的量測程式,不是產品碼。** 產品只用 Rust。樣本是自己寫的購物小 App,不是用戶的專案。
結果文件(量完才有):`design/MEASURE-mobile-1222-r1.md`。

| 檔 | 是什麼 |
|---|---|
| `fl/`、`kt/` | 樣本產生器:`node gen.mjs` 做出 Flutter 的 `small`、`big`;Kotlin 的 `small`(一個模組)、`big1`(十倍、一個模組)、`big10`(十倍、11 個模組) |
| `flsel.mjs`、`ktsel.mjs` | 挑出「這次修改碰得到的測試」。Flutter 看原始檔的引用;Kotlin 看編好的類別檔 |
| `aib.init.gradle` | 不改用戶專案,另外加一個 `aibTest` 工作 |
| `flcomb.mjs`、`ktcomb.mjs` | 平常檢查:一般做法 / 工具自己最快的做法 / 外掛 |
| `flknife.mjs`、`ktknife.mjs` | 跑刀 |
| `flholes.mjs`、`ktholes.mjs` | 刁難題:會不會把該紅的沿用成綠 |
| `results/` | 原始輸出 |

`/WORK` 是當時的工作夾。Flutter 3.50.4、Gradle 8.14.3、Kotlin 2.2.21、Java 21。**下載 Flutter 等於同意 Google 服務條款**,重跑前先問 Andy。
Android 的工具(SDK、Android Gradle 外掛、Robolectric 的一部分)這台拿不到,iPhone 要有 Mac:都沒量。
