# preview.27 刀單用的一次性小程式（進度版，1222）

**進度版，不是最後刀單。** 這些是在雲端排刀單時用的草稿程式，不是產品，也不會放進 aib。
有 Python、jq、awk 和 shell；之後要留用的部分照規定改寫成 Rust。

- `NOTES.md`、`src/`、`*.jq`：第一次列刀時的第二份清單怎麼做的。
- `all.sh`：從頭重算一次，53 秒左右；`bash all.sh <要判的提交> <現在裝的提交> <27 的起點>`。只列、只排，不跑刀。
- `grade.py`、`route.py`：分「先跑」和「這次不跑」、分怎麼跑（`all.sh` 會叫）。
- `route.py` 有兩個開關，在 `all.sh` 跑完後單獨再跑一次：`UNION=<第二席說先跑的檔> python3 -I route.py`（每行第一欄是編號，多個檔用 `:` 隔開）；`ALL=1 python3 -I route.py`（少一樣條件時全跑）。兩個都會重寫 `subset.sh`、`secs.jsonl`、`grade27.tsv`。
- `rt3.py`、`out.py`：找執行時才讀專案檔的測試。
- `c.py`、`d.py`、`e.py`、`f.py`：查和第二席不同在哪。

路徑寫死在雲端暫存夾，換地方要改。只在 Linux 雲端跑過，沒有在 Mac 或 Windows 跑過。
第二席自己算完、存檔以前，請不要看這個資料夾。

引擎排出來的計畫（約 9 MB）沒放：它跟著提交變，最後提交時要重排，指令在 `RUNPLAN-preview27-1222-draft-r2.md`。
