# 給第二席：自己重算「這次不跑」那一堆（1222 r1）

**已由 `RECALC-second-seat-68167a1f-1222-r2.md` 取代（最後提交）。請看那一份，不用看這份。**

R39 要另一席用自己的方法重算。先算完、交出結果，才可以看我們的答案。
現在用 `ee91b2e85` 練一次（**暫定**）；「最後提交」出來要再算一次，那次才算數。

## 可以先看

| 要什麼 | 在哪 |
|---|---|
| 要判的提交 | `ez2app/ez2-aib` 的 `ee91b2e85` |
| 比較的起點（現在裝的那一版） | `cc0338295e`（分支 `pv25-merge-main` 裡） |
| 規則 | `docs/DEV-RULES.md` R38、R39 |
| 分類的問法 N1–N7 | `lfu0327/ez2-timesave-four` 的 `skill/SKILL-timesave-four-r31-seat9a-1219.md` 第 2 節 |
| 舊的「永遠重」清單（安全席還沒給新版前先用它練） | `lists/LIST-always-heavy-seataf-1219-r2.json` |
| 刀的編號 | 只有編號可以用 `aib-xtask knife-spec --list` 印的，方便對；刀的內容請自己讀 |

## 現況（12-22 16:46）

aib-開發bot 練到第五版，中間看過和我們的差異，所以**不再算完全沒看過答案的一席**。正式那次要不要另找一席，由安全席定（補充草稿第 5 節 D）。新的一席照下面做。

## 算完以前不要看

都在 `lfu0327/ez2-timesave-four` 分支 `claude/project-thread-eqqimm` 的 `design/`：

**最簡單的記法：這個分支上只看這一份，`design/` 和 `handover/` 的其他檔、提交訊息都先不看。** 例如：

- `LIST-grade-trial-ee91b2e85-1222.tsv`、`-r2.tsv`、`-r3.tsv`（逐把答案）
- `COND-changed-first-preview27-1222-draft-*.md`（每一版都有把數和找法）
- `LIST-runtime-readers-ee91b2e85-1222-r1.tsv`、`CHECK-second-seat-r5-161-ee91b2e85-1222-r1.tsv`
- `ASK-security-seat-preview27-1222-supplement-draft-r1.md`
- 專案資料夾 `handover/` 的交接檔，和 aib-開發bot 的 `swap-preview27/recalc/`
- `RUNPLAN-preview27-1222-draft-r2.md`
- `ASK-security-seat-preview27-1222-r1.md`（裡面有總數）
- `scratch-tools-preview27-1222/`（我們的小程式）
- 專案共用資料夾 `timesave-four/` 底下 `pv27-scratch/` 和 `pv27-plan-ee91b2e85/`（我們的小程式和計畫）

## 要照同一個意思算的地方

不先講好，差的會是定義，不是錯誤：

1. 刀的範圍：`crates/*/knives/`、`xtask/knives/`、`scripts/`（含 `scripts/release/`）的刀檔，加工作流程裡直接寫的。自己改檔的刀檔和編譯刀也算，一律先跑。
2. 「改過」是指 `cc0338295e` 到 `ee91b2e85`，不是只看 27 自己的改動。
3. `Cargo.lock` 和 `Cargo.toml`：先當作「只改自家版號行，這次不算」，安全席還沒答應。另給一個「算」的結果（就是全部先跑）。
4. 主程式：測試**直接**用到改過的模組，或會啟動整支 aibd，就先跑。
5. 登入、接力、開席、送字、沙盒：**請自己列檔名**，並把名單交出來。這裡最可能不同，要逐檔談。
6. 只能在 Mac 跑的刀先跑。
7. 沒成績的另外標，不要自己放行。找不到測試檔、判不了的，算先跑。

## 要交什麼

一份 TSV：`編號、刀檔:行、先跑或這次不跑、為什麼`，每把一列，加一份方法說明（每個數字附指令、沒查的列出來）。
交出後逐把比：兩邊不同的，**一律改成先跑**，再寫原因。

## 對答案後

- 從兩邊都同意「這次不跑」的那堆抽 30 把真跑，要在測試機，要等開跑條件齊。
- 抽法先寫好再抽：照種類的比例，用最後提交的 40 碼當種子。排刀單的那一席不抽。
