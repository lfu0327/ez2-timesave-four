# 交接(公開版):早期排程與 skill(12-20 到 12-22)

> 這是公開版。完整版在專案資料夾,不放進 git。

## 接手的人先做這幾步
1. 讀本檔第 2 段的表,知道哪些文件已被取代。
2. 現在的計畫看分支 `claude/project-thread-mkaw51` 的 `design/PLAN-users-order-1222-r4.md`:
   ```
   git clone -b claude/project-thread-mkaw51 https://github.com/lfu0327/ez2-timesave-four ts4 && cat ts4/design/PLAN-users-order-1222-r4.md
   ```
   同一分支另讀 `design/DESIGN-auto-off-1222-r2.md`(每顆外掛記淨省時間,沒淨省就自動關)。
3. 環境檢查與磁碟分批看分支 `claude/project-thread-2cso38` 的 `design/DESIGN-env-check-1222-r2.md`、`design/DESIGN-disk-batch-1222-r2.md`(取代本線的 r1)。
4. 本線還有效的只有 `design/SPEC-engine-small-fixes-1220-r1.md`(在 main)。寫碼前要等工具分支可以接,並照第 3 段對行號。
5. 不要重新開工、不要跑刀或測試。

## 1. 一句話
這條線把 Linux 交接後的七項優化排成一頁表,寫了環境檢查、磁碟分批的設計和引擎小修規格。全是文件,沒有寫碼。大部分已被 12-22 的新設計取代。

## 2. 文件與提交(都在 main,16:45 用 git ls-remote 對過)
本線分支 `claude/project-thread-8uroao` 在本檔推上去之前 = main = `19bb13864f2c8a5a740eb3e0f610f824d6e8b2c9`。

| 文件 | 提交 | 現在 |
|---|---|---|
| `design/PLAN-timesave-optimize-1220-r1.md` 七項排程 | `c72c298abc32b7a3bc96a48c2ff0efc608aa723f` | 先後已被 `PLAN-users-order-1222-r4.md` 取代;表裡的檔名與行號仍可參考 |
| `design/DESIGN-env-check-1220-r1.md` | `31b4338418c7c300b11d2776e49bd54de04b48e4` | **作廢**,看 r2 |
| `design/DESIGN-disk-batch-1220-r1.md` | `145e2a331bb5497f12a6db54fb511af7b1e78d8d` | **作廢**,看 r2 |
| `design/SPEC-engine-small-fixes-1220-r1.md` | `2544d01a2f5c91f434d62e6b4236d96cfa0c84b7` | **有效**(第 2、4、7 件) |
| `skill/SKILL-timesave-four-r32-draft-1220.md` | `7cd92fcebdbfa79df6324361287c8f0a11056b6a` | 被 r33 草稿取代(分支 mkaw51);正式的仍是 r31 |
| `design/PROPOSAL-DEV-RULES-R56-R59-timesave-users-1220-draft.md` | 同上 | 草稿,從沒送審;改 DEV-RULES 時要重寫,不要直接用 |

## 3. 七項各到哪
| # | 項目 | 現在 |
|---|---|---|
| 1 | 本倉改私人 | 倉主決定先維持公開,結案 |
| 2 | 合併收據 left_out > 0 不回綠 | 沒寫碼。工具分支 `feat/knife-fleet-743dd662f2` 的 `xtask/src/knife_fleet.rs:884` 和規格寫的一樣 |
| 3 | 波 0a:aib-cireuse 沒改也重編 | 沒做 |
| 4 | Linux precheck 編不到別平台碼標「沒查」 | 沒寫碼 |
| 5 | 開跑前環境檢查 | 已寫成程式(另一條線,ez2-aib 草稿 PR);本線 r1 作廢 |
| 6 | 磁碟分批 | 整包分批已寫成程式(同上);每把刀前的磁碟檢查還沒接上引擎;本線 r1 作廢 |
| 7 | 五個小 bug | 7a `--os`(`:324`)、7b `--sums`(`:703`、`:712`)、7c 進度檔(`:605`)、7d git 設定,都沒寫碼、行號對上。**7e 不用修**:工具分支那一行是本機迴路位址,快照裡的 `<ip>` 只是掃除留下的 |

## 4. 審查找到的(兩席 AI 審本線 r1,不是正式席位)
- r1 把「不丟背景」降成只記錄,比規則鬆:錯,r2 改回必要。
- r1 一個套件一個套件分批不是同一份程式:r2 改成 `--workspace` 只切目標。
- r1 的 `clean-after`:r2 改用倉裡更嚴的 `aib-slice gc`。
- r1 沿用兩分鐘內量的環境:r2 改成同一個程序量、不沿用。
- 本線 r1 提議的「底版紅共用」:r2 改成先不做(會少跑底版)。

## 5. 試過又放棄的
- 第 4 件用「插一行一定編不過的字」測有沒有編到:cfg 關掉的碼仍要能解析、整檔被 cfg 擋掉的根本不讀,不可靠;改讀 cfg,讀不懂往重走。
- 7d 加 `safe.directory`:等於關掉 git 的安全檢查,不做。
- 7e 改 `timeout /t`:標準輸入不是終端機時會立刻失敗,不做。

## 6. 沒驗過的
七項都沒寫碼;三平台都沒跑過;第 4 件影響多少把刀沒量;第 3 件一輪總省多少沒量。

## 7. 待決定(各附建議)
- 只在 CI 跑的刀算不算綠:建議算不綠。優點:收據一把不漏;缺點:每張收據要附 CI 結果。
- precheck 結束碼:建議留 0、只多印「沒查」。優點:現有閘門不變;缺點:只看結束碼看不到數目。
