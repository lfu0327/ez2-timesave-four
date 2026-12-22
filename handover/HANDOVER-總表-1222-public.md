# 省時四外掛:總交接(公開版,2026-12-22 台北)

**這是公開版,完整版在專案資料夾。** 給只看得到 git 的下一個 AI 當入口。
標「轉述」的是別條線回報、沒有另外重驗的;表裡的進度都是轉述。分支和提交在寫這份時用 `git ls-remote` 對過。

## 接手的人先做這幾步
1. 拿倉,把每條線的分支都抓下來:
```
git clone https://github.com/lfu0327/ez2-timesave-four
cd ez2-timesave-four
git ls-remote --heads origin
```
2. 和下表的提交比一次;不一樣就以 GitHub 為準。
3. 讀你要接的那一份,例如:
```
git show origin/claude/project-thread-mkaw51:handover/HANDOVER-四外掛設計-1222-public.md
```
   換成下表的「分支」和「檔名」就行。每份最上面都有接手步驟。
4. 要動 ez2-aib 的程式,先讀它自己的 DEV-RULES。只開草稿 PR,不合併。

## 七條線
交接檔都在 `lfu0327/ez2-timesave-four`,各在自己的分支,**不在 main**。

| 線 | 進度 | 程式(ez2app/ez2-aib) | 交接檔的分支與提交 | 檔名(在 `handover/`) | 下一步 |
|---|---|---|---|---|---|
| 寫四外掛 | 82%,還不能用 | `claude/project-thread-aelxka` e2dd8f048196bb21ed370d744df4d3fa21489993 | `claude/project-thread-aelxka` 9613287ae40a86c78c364410e9639034403a60a3 | `HANDOVER-寫四外掛-1222-public.md` | 第二輪審查約 30 項待修,細節在完整版 → 再複看 → 接 aib-test(只顯示,照樣真跑)→ 草稿 PR |
| Python 換 Rust | 77% | `claude/python-to-rust-80heg2` 829f84cde3364f1c2998ab4acc834354cde0671d | `claude/python-to-rust-80heg2` 8a8a25a370f9eb71f521413b22f895551b7b8286 | `HANDOVER-Python換Rust-1222-public.md` | 有待修的,細節在完整版 → 量快慢 → 第 2 批接線 |
| 27 刀單 | 準備好,沒跑過任何一把 | 沒有產品程式;工具在交接檔同一分支 | `claude/project-thread-eqqimm` 76308c12b04849f60880dcbfe82dfee5cbc920bf | `HANDOVER-27刀單-1222-public.md` | 等四樣:最後提交、安全審查的條件、正式重算、測試機空出來 |
| 草稿 PR | 90% | #1036 f0da299ef91324199118652aa0b2ca55db2652b7;第二張(還沒開)`claude/project-thread-6dphrc-lease` 54e869af70d8685e717f878fdc0fa0177ca3ca14 | `claude/project-thread-6dphrc` 407ffedc8a1fcc101f4a494f89b248dc2bf4dd61 | `HANDOVER-草稿PR-1222-public.md` | 刀格跑完判讀 → 沒有別的工作排隊才開第二張 |
| 環境與磁碟 | 做完 | 以 #1036 為準 | `claude/project-thread-2cso38` 575b25af5a46913532a1ebcf48b18a8f4b54a8e4 | `HANDOVER-環境與磁碟-1222-public.md` | Mac 真機測、審查 |
| 四外掛設計 | 做完 | 只有 Linux 試做 | `claude/project-thread-mkaw51`,看分支最新的提交(這份總表也在這裡) | `HANDOVER-四外掛設計-1222-public.md` | 順序看 `design/PLAN-users-order-1222-r4.md`(17:41 加了「沒省到就自動關掉」);等 r35 畫面檔 |
| 早期排程與 skill | 多數已被新設計取代 | 無 | `claude/project-thread-8uroao` a8d73777c39b331ddb816cb54ea21947af8c2c9c | `HANDOVER-早期排程與skill-1222-public.md` | 不用接,查歷史時才看 |

`handover/HANDOVER-timesave-four-linux-1220-r1.md` 是 12-20 的舊總覽,只當背景。

## 誰等誰
- 寫四外掛 等 Python 換 Rust 把待修的補完,才准真的省;現在只能顯示「可以沿用」。
- 寫四外掛 的 aib 頁面、Python 第 2 批接線,都等 27 換完版。
- 27 刀單 等最後提交、安全審查、正式名單。
- 第二張草稿 PR 等 #1036 的刀,而且要沒有別的工作在排隊;#1038 優先。

## 先記住
- 雲端 Linux 不要跑 ez2-aib 的整包測試,也不要跑 `crates/aib-lease` 的 `tests/run.rs`:有待修,會停掉整台的程式。
- 不要推 #1036 的分支,會取消正在跑的刀。
- 草稿 PR 的 Mac 綠燈不算證據,那些格沒有真的跑。
- 27 少一樣條件就整輪全跑。
- 四外掛、aib-test、環境檢查都還沒在真的 Mac 上跑過;Windows 只有 #1036 自己的測試在 GitHub 上過。

## 等 Andy 的(照先後)
| # | 題目 | 建議 |
|---|---|---|
| 1 | 27 的安全審查交辦 | 現在就送 |
| 2 | 上一次換版的紀錄 | 給 |
| 3 | PHP 測試能不能也放一支小 PHP 檔 | **已答 17:22:可以**,排在 Node 後 |
| 4 | 瀏覽器走查要有人在場 | 排在跑刀當天 |
| 5 | r35 畫面檔 | 私下給,不要放公開倉 |
| 6 | 舊 `aib test` 先加 `--fresh` | 加 |
| 7 | 真的 Mac 跑 #1036 和舊測試,請人審 | 做,不急 |
| 8 | 刪重複的 fips204 分支 | 刪,或等整批重整時再刪 |

## 不能替 Andy 做的
指紋、付款、刪除、合併、少跑刀、送安全審查、換版。
