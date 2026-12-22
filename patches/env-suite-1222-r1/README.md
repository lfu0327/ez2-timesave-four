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
| `xtask/knives/knives-env-suite.sh` | 73 把刀 + 1 把對照 |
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
