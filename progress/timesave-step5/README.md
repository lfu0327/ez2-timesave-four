# 進度：第 3 步到第 5 步第一塊（一個補丁全包）

- 底：ez2app/ez2-aib `02f9ad8cf34299b8324dd6b840e29a9f64b45629`（草稿 #1039 的最上面）
- 套：`git apply --index step3-to-5.patch`；套完等於本機提交 `b0e49b8d0e5668dff0fc50801187362d6c3af325`（驗過，一模一樣）
- sha256：`aeb18d5fb23214504c69a16ce7b563148de88fda8407aa20b6441479d7281a42`
- 有了這個，`../timesave-step3`、`../timesave-step4` 的補丁不用再套（留著當紀錄）。

**還沒好，先不要合併，也不要開給人用。** 第 5 步的「沒省到就自動關」沒有生效，開關關著，每一項照樣真跑；複看找到 4 處打開前要改的，寫在 `handover/HANDOVER-寫四外掛-1223-public.md` 第 4 節。aib 的安全席還沒審。
