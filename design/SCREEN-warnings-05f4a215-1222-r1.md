# 刀的文字篩選：會編不過、指定測試不在、舊的壞刀（1222 r1）

**後續（12-22 23:46）：33 把在最後提交 `68167a1f` 上都改好、都有試切咬住的紀錄，見 `KNIFELIST-final-68167a1f-1222-r1.md` 第 3 節。下面是當時的樣子。**

對象：27 的進度版 `05f4a215838f80c5c838cc28115698aca098532b`，**不是最後提交**。行號都是這個提交的。
只讀字、只讀 GitHub 紀錄，**沒有跑刀、沒有編產品**。新的 40 碼到了要重篩，並照第 6 節逐把核。

「編不過」的意思：刀把某一行改壞後，留下沒人用的變數或函式。DEV-RULES R18 要求刀在 `-D warnings` 下編得過；編不過就沒有跑到測試，不算咬到。

## 1. 27 自己動到的，懷疑編不過：7 把（沒驗）

都在 `crates/aibd/knives/knives-relay-goes-on-1222.sh`：

| 行 | 編號 | 改完沒人用的名字 |
|---|---|---|
| 89 | `k8ec59e1314b97a99` | `others` |
| 99 | `kf51eaf0446f1ffc7` | 常數 `SAME_TURN_S` |
| 141 | `kdd0117ed9b66835e` | `moving` |
| 161 | `k222a6757986e5f34` | `asked` |
| 163 | `kbd6542df28e41031` | 參數 `asked` |
| 167 | `k4f56c38821cf5874` | `waited` |
| 211 | `kff28edfc3e335730` | 參數 `goes` |

- 處理：帳號登入接力在改。建議改刀的寫法，讓名字還有用到（例如 `let _ = 名字;`），改壞的那一行不變。好處是意思一樣；缺點是編號會換，要當新刀先跑。
- **「27 動到的 122 把都咬住」已由帳號登入接力收回：未驗，等補查。**

## 2. 舊刀，有紀錄壞過、查過的幾輪裡沒有一次咬到：11 把

紀錄是 `main` 上 `62fc28aea`、`8b5afd6a1` 兩輪（12 月 15 到 16 日）。

| 刀檔（`crates/aibd/knives/`）和行 | 編號 | 紀錄 |
|---|---|---|
| `knives-dev-flow-now-9ad07.sh:276` | `k3163c75e8f63e8dc` | 編不過：`run_since` 沒人用 |
| `knives-dev-flow-rulebook-of-9ad07.sh:80` | `kd87ebe594bcff02f` | 編不過：欄位 `items_sha` 沒人讀 |
| `knives-dev-flow-rulebook-of-9ad07.sh:236` | `kcf4c65813eb0181a` | 編不過：函式 `passed_on` 沒人用 |
| `knives-dev-flow-custom-9ad07.sh:690` | `kb4a75052e27a69a3` | 編不過：`Ask` 沒人建立 |
| `knives-dev-flow-tree-9ad07.sh:413` | `ke51eaf7d469ec9a9` | 頁面測試當掉：`s1.on.focus is not a function` |
| `knives-34-work-audit.sh:235` | `k97a90832a79eaad5` | 沒咬到；之後 `seats.rs` 改過 |
| `knives-dev-flow-custom-9ad07.sh:793` | `kec9ad25c304177c4` | 沒咬到；**產品和測試都沒改過，現在多半還是不咬** |
| `knives-dev-flow-now-9ad07.sh:203` | `kde96f225b6caba88` | 沒咬到；之後 `called.rs` 改過 |
| `knives-dev-flow-now-9ad07.sh:211` | `k3883c9a3c5da2b7b` | 沒咬到；之後 `called.rs` 改過 |
| `knives-dev-flow-tree-9ad07.sh:396` | `k68ed35bfee6b1b44` | 沒咬到；之後頁面和測試改過 |
| `knives-turntools-001c4.sh:155` | `ke2b094a95fd5b1fc` | 沒咬到；之後 `turn_wire.rs` 改過 |

## 3. 已經知道的

| 刀 | 狀況 |
|---|---|
| `knives-dev-flow-checks-9ad07.sh:50` `k6e9305c6e6e0856f`、`:286` `k6bb38241267a693f`、`:345` `ka726acbbf49e0de6` | GitHub 紀錄上叫 k008、k074、k091（那是檔裡的順序，不是編號）。編不過：`total`、`ran_since`、`ran_since` 沒人用。帳號登入接力在改 |
| DNWK8 `k70af52b4a25165e3`（`knives-dev-flow-now-9ad07.sh:79`） | `3373c767`、`62fc28aea`、`8b5afd6a1` 三輪都沒咬到。說在已作廢的 `57651338` 修過，新的 40 碼要重看 |
| **AF3 `k7e7cc4f2023dd109`**（`knives-thread-after-18992.sh:26`） | **一定編不過**：改成 `Ok((v, more && v.is_empty()))`，`v` 已經交出去又拿來用（E0382）。同樣的寫法用三行小程式編過，真的報這個錯。看過的幾輪裡它那支刀檔都沒有跑到的結果。改成先算好再交：`let more = more && v.is_empty(); Ok((v, more))` 就編得過，意思不變 |
| LV14 `kd7655bc2a21f47b5`、HZ5 `k225f2b62741eefb1`、`ke68dcb702d7bf255` | 27 改了測試；咬不咬本席沒驗 |
| TB5 `k1432db2202fa1934` | 27 改了測試；以前在 `main` 咬到過 |
| TH8 新編號 `kade7c175a745baf3`、SBK3 新編號 `k92dc10bb2c1542cb` | 改過的刀，沒驗 |
| `ci.yml` 第 162–165 行 4 把 `ip_literals` | 基準現在是 0 處，刀沒驗 |
| CK607 到 CK609 | 只能在系統時區是台北的機器跑（`RUNPLAN` 第 9 節） |
| r47a 例外的 7 把 | 編號還沒拿到 |

## 4. 待確認：work-folder 10 把（草稿 PR 那條線回報，本席沒核紀錄）

`crates/aibd/knives/knives-work-folder-18992.sh`：WF1（12 行）、WF2（14）、WF3（16）、WF4（18）、WF5（20）、WF6（22）、WF7（24）、WF22（54）、WF23（56）、WF24（58）。

- 沒跑成，因為基準先紅：`a_seat_in_a_folder_the_person_named_never_starts_as_a_work_seat`（`work_folder_restart.rs:200`）只寫了 Mac 的答案，Linux 上一定紅。`3373c767` 上也紅。已交給帳號登入接力修。
- 修好後 9 把重跑。**WF23 要看平台**：在 Linux 可能本來就不會咬，要在 Mac 跑。

## 5. 每台測試機都要設 `RUSTFLAGS="-D warnings"`

GitHub 的刀格有設，刀引擎自己沒設，會用機器環境裡的。**沒設的話，編不過的刀會變成編得過，兩邊結果就不能互相比。** 引擎是用 ssh 直接在每台開跑，所以在下指令那台 `export` 沒有用。怎麼設、怎麼查在 `RUNPLAN` 第 9 節。

## 6. 新的 40 碼到了，逐把核這些

第 1 節 7 把、第 2 節 11 把、`k008`／`k074`／`k091`、DNWK8、AF3、第 4 節 10 把，共 33 把，每把答兩件事：

1. 改了沒：刀的字、產品檔、測試，各自和 `05f4a215` 比。改了字的，編號會換，新舊要對起來，總數不能少。
2. 有沒有真跑的紀錄：要是**那個提交**的、印出那個編號的那一行。只有說「擋得住」的寫未驗。

沒改也沒有紀錄的，出刀單時排在最前面先單獨跑。

## 7. 這份篩不到的

- 看不出來的編不過：欄位沒人讀、列舉值沒人建立、`match` 少一種、型別不合、借用後又用（AF3 是人看出來的；用同一種寫法找過一次，沒看到第二把）。引擎讀不到的 41 把沒篩。
- 指定的測試在不在：工具查了 18,325 把，0 把找不到；另外 993 把工具沒查。
- 19,318 把裡，13,411 把在看過的 7 輪 GitHub 紀錄裡至少咬到過一次。其他 5,907 把**沒有對到紀錄，不代表是壞的**：有些格只印總數、有些沒跑完、有些刀改過編號。
