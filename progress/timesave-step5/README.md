# 進度：第 3 步到第 6 步（一個補丁全包）

- 底：ez2app/ez2-aib `02f9ad8cf34299b8324dd6b840e29a9f64b45629`（草稿 #1039 的最上面）
- 套：`git apply --index step3-to-6.patch`；套完等於本機提交 `6b2013bc1db1c68c7aa5e7446dd667a7985905d4`（12-23 03:54 台北）
- sha256：`b7f010d91ea93ea65c610a99d85da4ef7f34461ebd897cce4cac5da646ce9931`
- 有了這個，`../timesave-step3`、`../timesave-step4` 的補丁不用再套（留著當紀錄）。

**還沒好，先不要合併，也不要開給人用。** 第 5 步的「沒省到就自動關」沒有生效，開關關著，每一項照樣真跑。第 6 步的結果頁已放進 aib（`/timesave.html`），沒有用真的瀏覽器看過，aib 裡還沒有連過去的按鈕。兩位 AI 審過、照意見改完；改完之後還沒再審；aib 的安全席還沒審。交接看 `handover/HANDOVER-寫四外掛-1223-public.md`。
