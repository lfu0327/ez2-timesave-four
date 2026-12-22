# 發現:一支舊測試在 Linux 上會停掉全部程式(2026-12-22 台北)

**Andy 12-22 14:19 決定改**,補丁在 `patches/lease-kill-1222-r1/`(獨立一份)。下面是發現當時寫的。

## 發生什麼
- 在雲端 Linux(root)跑整包測試時,電腦重開了 3 次。後兩次都停在 `aib-lease` 的 `tests/run.rs`;第一次時,旁邊另一個縮小的專案正在跑的那一組裡也有這支測試。
- `crates/aib-lease/tests/run.rs:140` 用 `kill -KILL -<組號>` 停自己開的那一組程式。這台的 `kill`(procps-ng 4.0.4,Ubuntu 24.04)**只讀組號的第一個數字**:`-1234` 變成 `-1`,意思是「我能停的全部程式」。
- 組號 1 開頭才會這樣(這台組號上限 32768,算起來約三分之一的機會);2 到 9 開頭會變成 -2…-9,通常沒有那一組,等於沒停到。所以時好時壞。

## 證據
| 說法 | 怎麼知道的 |
|---|---|
| 這台的 `kill` 把 `-1234` 讀成 `-1`;前面加 `--` 就讀對 | **確認過**:換掉送信號那一步、只印出它要停誰,信號用 0,沒有真的停任何程式 |
| 官方也有人回報同一件事 | **讀過**:procps-ng 議題 354(https://gitlab.com/procps-ng/procps/-/issues/354)。寫說 3.3.17 沒這問題;別的版本我沒驗 |
| 重開就是它造成的 | **推論,證據很強**:隔離空間裡重現了它停掉全部程式;但重開當下沒有留下紀錄 |
| Mac 不會 | **讀原始碼推論,沒在 Mac 上驗**:Mac 的 `kill` 出自 BSD 那一支,FreeBSD 的原始碼會把整個數字讀完。Mac 上只會停到自己那一組 |
| Windows | 這支測試只在 Unix 編 |

不是 root 時:停掉的是**那個帳號的全部程式**,包括同一個帳號正在跑的刀。

## 還有哪裡這樣寫(902a4b03 全倉找過)
| 位置 | 是產品還是測試 | 平台 | 有沒有問題 |
|---|---|---|---|
| `crates/aib-lease/tests/run.rs:140` | 測試 | Linux、Mac | **有**(Linux) |
| `crates/aib-drive/src/main.rs:1126` | 產品 | Linux、Mac | 沒有,有寫 `--` |
| `crates/aib-receipt-gate/src/serve.rs` `run_inside` | 產品 | Linux、Mac | 沒有,有寫 `--` |
| `install.sh:22、256、258、263` | 產品(安裝) | Linux、Mac | 沒有,有寫 `--`,用的是 shell 自己的 kill |
| `crates/aib-forkcount/src/bin/aib-goal2-fixture.rs:844` | 測試用程式 | Linux、Mac | 沒有,有寫 `--` |
| `crates/aib-plan/tests/cockpit_plan.rs:433` | 測試 | Linux、Mac | 沒有,有寫 `--` |
| `crates/aib-knife/run-knives.sh:262、264` | 跑刀 | Linux、Mac | 沒有,有寫 `--` |
| aibd、aib-sys、aib-consent、aib-cloud-host 停一組程式 | 產品 | Linux、Mac | 沒有,直接叫系統,不經過 `kill` 程式 |

工具分支 743dd662f2 還沒推上來,**沒查**。`aib/`(舊 Python 版)只看了搜尋結果。

## 改法(一行)
```
-            .args(["-KILL", &format!("-{group}")])
+            .args(["-KILL", "--", &format!("-{group}")])
```
後來在隔離的程序空間裡重現了改前的問題,改後只停自己那一組;結果在補丁夾的 README。

**建議:改。** 優點:Linux 上跑整包不會停掉電腦或正在跑的刀。缺點:動到 aib-lease,要走它自己的審查;那支測試的收據要重跑。
**改好之前:不要在 Linux 上跑 `aib-lease` 的 `run` 這支測試。**
