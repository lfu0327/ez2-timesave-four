# 試做(2026-12-22,雲端 Linux)

**用完就丟的量測程式,不是產品碼。** 產品只用 Rust;這裡是 Node 和幾支 `.py`,不要搬進 ez2-aib。
數字與解讀:`design/MEASURE-smallsite-1222-r1.md`。設計:`design/DESIGN-four-plugins-alone-together-1222-r2.md`。

| 夾 | 是什麼 |
|---|---|
| `site/` | 量測用的購物小網站(17 項檢查) |
| `site10/` | 同一個網站放大十倍(142 項檢查),不是真的大專案 |
| `v1/` | 第一版,有 3 個會判錯的洞;量測檔第 1、2 節和 1.1 用它。`knives.json` = 55 把刀 |
| `v2/` | 補洞版。`ts5.mjs` 加工具自己的快取(1.3 節),`ts6.mjs` 加「只排先後、不沿用」(1.2 節 ①) |
| `results/` | 原始輸出。`comb5/comb10` = 1.3 節,`first` = 1.2 節 ①,`rm-*` = 1.1、1.2 節,`holes-*` = 10 題刁難,`out-fuzz-*` = 亂改對答案 |
| `page-r34/` | 把公版 r34 補好引號、改好缺資料的字,用假的頁面環境逐格查。`patched.html` 是改好的;`page-inventory.md` 是 156 格清單 |
| `old-aib-test-false-green/` | 1.x `aib test` 會假綠的兩個例子(`foo.js` 插隊、`node:sqlite`) |

要重跑:在 `site/` 和 `site10/` 各跑 `npm ci`,把兩個夾複製到 `v1/`、`v2/` 底下(程式找的是同一層的 `site`),再 `mkdir tmp`,例:`node comb.mjs site 5`。`page-r34/`:先 `mkdir out`,`python3 build.py && python3 data.py && node verify.mjs`(要在本倉裡跑,它讀 `view/`)。
路徑裡的 `/WORK` 是當時雲端機的工作夾,已換掉。
