# 進度：第 3 步到第 6 步的程式這一半（一個補丁全包）

- 底：ez2app/ez2-aib `02f9ad8cf34299b8324dd6b840e29a9f64b45629`（草稿 #1039 的最上面）
- 套：`git apply --index step3-to-6.patch`；套完等於本機提交 `944d56a3f47c452504c03e06ed51dd4c1e058f36`（驗過，一模一樣，12-23 03:02 台北）
- sha256：`ed3edfd5545fefdd72a80d44101f9616af4d0c35655e26b1506f76883bcd3a31`
- 有了這個，`../timesave-step3`、`../timesave-step4` 的補丁不用再套（留著當紀錄）。

**還沒好，先不要合併，也不要開給人用。** 第 5 步的「沒省到就自動關」沒有生效，開關關著，每一項照樣真跑。第 6 步：`aib-timesave page` 給結果頁一份 JSON；畫面還沒放進 aib。最後一次改完還沒再審；aib 的安全席還沒審。交接看 `handover/HANDOVER-寫四外掛-1223-public.md`。
