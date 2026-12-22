# env-check、suite-run 補丁 r1(2026-12-22 台北)

套在 **ez2-aib `base/r40-ui-same` 902a4b0322d2a2d55efef4e4f63c5b4a033dd9d6**。設計:`design/DESIGN-env-check-1222-r2.md`、`design/DESIGN-disk-batch-1222-r2.md`;審查:`design/REVIEW-env-disk-*-1222-r1.md`(都是 AI 審,不是 Andy 自己 aib 裡的席)。

## 套上去
```
git checkout -b <分支> 902a4b0322d2a2d55efef4e4f63c5b4a033dd9d6
git am <本夾>/0001-*.patch
```

## 裡面有什麼
| 檔 | 做什麼 |
|---|---|
| `crates/aib-knife/src/room.rs` | 磁碟夠不夠、是不是滿了(純函式,引擎也能用) |
| `crates/aib-knife/src/needs.rs` | 哪些測試要這台沒有的東西(純函式,引擎也能用) |
| `xtask/src/env_check.rs` | `aib-xtask env-check`:19 項 |
| `xtask/src/date_scan.rs` | 測試碼裡寫死的日期 |
| `xtask/src/suite_run.rs` | `aib-xtask suite-run`:整包測試,不夠自動分批,一支都要對得上 |
| `xtask/knives/knives-env-suite.sh` | 74 把刀 + 1 把對照 |
| `docs/policy/test-needs.tsv` | 名單,0 行(每一行要安全席點頭) |

沒加外部套件:`sha2` 與倉裡的 `aib-lease`、`aib-slice` 本來就在 Cargo.lock。

## 怎麼用
```
cargo build -p aib-xtask && cp target/debug/aib-xtask <樹外的地方>/xt
xt env-check --for suite --commit <40 碼> --lease <租約的 run id> </dev/null
xt suite-run --commit <40 碼> --out <樹外的新夾> --lease <租約的 run id> </dev/null
```
雲端(root、磁碟小)加 `--early`:照跑,但一定印 `NOT-EVIDENCE`、結束碼不會是 0。

## 等工具分支 743dd662f2 才能接的
- `knife_fleet.rs` 每把前叫 `room::before(可用, 下限, room::growth(..))`,每把後叫 `room::after(可用, 下限, 輸出)`;`Err` / `Some` ⇒ 寫 `NOT-RUN why=disk:…` 並停。
- 每把前叫 `needs::before_knife(名單, 測試全名, 這台有什麼)`;`Err("env:…")` ⇒ 寫 `NOT-RUN`,往下一把。
- 停因 `disk` 的帳本不寫 meta(或寫「未完成」)、NOT-RUN 列帶 `knife_uid`,`--continue` 才接得上(`knife_fleet.rs:1050`、`:1069`)。
- `aib_knife::disk::gate` 已在工具分支;這裡的模組叫 `room`,不撞名。合併時兩個留一個。

## 真的跑過什麼(2026-12-22,雲端 Linux、root)
| 跑什麼 | 結果 |
|---|---|
| 這兩個套件(aib-xtask、aib-knife)的全部測試 | 全過(aib-xtask 主程式 307 支) |
| 刀 | 74 把都咬到,對照 1 把維持全綠。最後一版重跑了最後改到的那 17 把;其餘 57 把在較早的一版跑過 |
| `knife-anchors`、clippy、格式 | 0 問題 |
| Windows、Mac | 只過 `cargo check --tests`,**沒在真機跑** |
| 整包 | 506 個目標跑了 505 個、9,760 支測試:9,711 過、24 紅、23 本來就標略過、2 自己說沒查 |

**整包不是一次跑完的,也不算憑證**:電腦中途重開 3 次(原因見 `design/FINDING-kill-group-linux-1222-r1.md`),分五段接起來;前 24 組用較早的一版工具跑,之後只改了 aib-xtask 和 aib-knife(這兩個的測試在最後一版重跑過),別的程式沒動。沒跑的一個是 `aib-lease` 的 `run`,會停掉電腦。
24 紅全部是環境或平台:22 支要這台沒有的東西(`design/PROPOSAL-test-needs-1222-r1.md`),1 支是雲端網路,1 支是雲端的 1 號程式慢半拍才收掉已經停掉的程式(看過它的狀態,是停了的)。沒有一支動到這次改的程式。

真跑抓到這個工具自己的 5 個誤判(T1–T3、T5、T6),都是多報、沒有漏報,已修;見 `design/REVIEW-env-disk-code-ai-1222-r1.md`。修好後在縮小的專案(8 個套件)又真跑一次:878 支、0 紅、0 對不上、結束碼 3。
