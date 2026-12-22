# 省時四外掛:總交接 第三版(公開版,2026-12-22 18:25 台北)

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
4. 有「最後提交」從帳號登入接力那條來 ⇒ 照 27 刀單的交接走,這件最急。
5. 要動 ez2-aib 的程式,先讀它自己的 DEV-RULES。只開草稿 PR,不合併。

## 能不能用
沒有一條可以正式上線。四外掛和 `aib-test` 只能在丟掉也沒關係的專案副本上小試;這一版不省時間,每一項照樣真跑。

## 七條線
交接檔都在 `lfu0327/ez2-timesave-four`,各在自己的分支,**不在 main**。

| 線 | 進度 | 程式(ez2app/ez2-aib) | 交接檔的分支與提交 | 檔名(在 `handover/`) | 下一步 |
|---|---|---|---|---|---|
| 寫四外掛 | 92%,115 把刀全咬到(AI 自己跑的,不是放行證據) | `claude/project-thread-aelxka` 579e59c50ef908219bead1fccc3b949e881658c1(還在推) | `claude/project-thread-aelxka` 3571ba0441bbaec25f6cc772791233f3af69b1ba | `HANDOVER-寫四外掛-1222-public.md` | 有待修的,細節在完整版 → 兩個沒看過的 AI 複看 → 試合併 → 草稿 PR |
| Python 換 Rust | 84%,第四次審查有 13 項待修,細節在完整版 | `claude/python-to-rust-80heg2` 577376bc2f3c8187a4adfe2c2f0eac2b38c2011d | `claude/python-to-rust-80heg2` f6a9e03a5922604dcbee2d10ceb7b72e4dcc9967 | `HANDOVER-Python換Rust-1222-public.md` | 修完 → 再審;審過才准寫四外掛來接,先只顯示 → 量快慢 → 第 2 批接線 → PHP 小檔(Node 穩了以後)→ 第 3 批 → 第 4 批等 27 換完 |
| 27 刀單 | 準備好,正式的一把都沒跑;3 台估約 22 小時,全跑約 31(用 GitHub 秒數換算) | 沒有產品程式 | `claude/project-thread-eqqimm` 052f7fcd557ef353d0f46920b35193f61e8a899e | `HANDOVER-27刀單-1222-public.md` | 等四樣:最後提交、安全審查的條件、正式重算、測試機 |
| 草稿 PR | 90%,#1036 的 Linux 刀 14 格跑完 1 格 | #1036 f0da299ef91324199118652aa0b2ca55db2652b7;備用 `claude/project-thread-6dphrc-lease` 54e869af70d8685e717f878fdc0fa0177ca3ca14 | `claude/project-thread-6dphrc` 729b68b1a05c71cb60d1006b11011f0ab6721313 | `HANDOVER-草稿PR-1222-public.md` | 刀格跑完判讀 → 修兩個磁碟小問題 |
| 環境與磁碟 | 做完 | 以 #1036 為準 | `claude/project-thread-2cso38` b5601a78a3b111a4bb86b407e3d871008b70fa64 | `HANDOVER-環境與磁碟-1222-public.md` | Mac 真機測、審查 |
| 四外掛設計 | 做完;順序第 4 版、自動關閉第 2 版(AI 審過一次,改完沒再審) | 只有 Linux 試做 | `claude/project-thread-mkaw51`,看分支最新的提交(這份總表也在這裡) | `HANDOVER-四外掛設計-1222-public.md` | 等 r35 畫面檔 |
| 早期排程與 skill | 已被新設計取代 | 無 | `claude/project-thread-8uroao` 69ff7ed2de41cd435b699c6e226033f2c35be3cb | `HANDOVER-早期排程與skill-1222-public.md` | 不用接,查歷史時才看 |

`handover/HANDOVER-timesave-four-linux-1220-r1.md` 是 12-20 的舊總覽,只當背景。

## 兩條姊妹線(都在 ez2app/ez2-aib)
- 帳號登入接力:27 是草稿 #1038,分支 `claude/relay-auto-continue-1222` 05f4a215838f80c5c838cc28115698aca098532b,**還不是「最後提交」**。交接在 `claude/handover-relay-preview27` 4e2655261b9c522bafab5950b7379d002cf432cb。
- BOT 串接:已併進 27。交接在 `claude/swap-preview27-docs` 4990f9cafd388413201a646127c1d0ef3b161e2b,先讀 `docs/handover/bot-connect-preview27/README.md`。

## 誰等誰
- 寫四外掛 等 Python 換 Rust 修完、審查過,才接 `aib-test`,而且先只顯示。
- 寫四外掛的 aib 頁面、Python 第 2 批接線和第 4 批,都等 27 換完版。
- 27 刀單 等最後提交、安全審查、第二席重算。
- 第二張草稿 PR 不開:27 已收進同一個修正。
- GitHub 同時只有 40 格,18:11 是滿的。建議等,不停任何一輪。

## 先記住
- 雲端 Linux 不要跑 ez2-aib 的整包測試,也不要跑 `crates/aib-lease` 的 `tests/run.rs`,會停掉整台的程式。**#1038 已經有修正;#1036、工具分支、四外掛分支還沒有。**
- 不要推 #1036 的分支,會取消正在跑的刀。
- 草稿 PR 的 Mac 綠燈不算證據,那些格沒有真的跑。
- 27 少一樣條件就整輪全跑。
- 四外掛和 `aib-test` 只在 Linux 跑過;Windows 只有 #1036 自己的測試在 GitHub 上過。
- 「過」只有四外掛的 `decide.rs` 能說。不要改回「列出哪些寫法不好」的做法。

## 等 Andy 的(照先後)
| # | 題目 | 建議 |
|---|---|---|
| 1 | 27 的安全審查交辦 | 現在就送 |
| 2 | 上一次換版的紀錄 | 給 |
| 3 | 瀏覽器走查要有人在場 | 排在跑刀當天 |
| 4 | r35 畫面檔 | 私下給,不要放公開倉 |
| 5 | 舊 `aib test` 先加 `--fresh` | 加 |
| 6 | 真的 Mac 跑 #1036 和舊測試,請人審 | 做,不急 |
| 7 | 刪重複的 fips204 分支 | 刪,或等整批重整時再刪 |
| 8 | ③ 被自動關掉滿 30 天,要不要自動再試 10 輪(第 5 步前才問) | 要 |

已決定,不用再問:這個倉維持公開;PHP 可以放一支小檔;沒省到就自動關掉,三處都改。

## 不能替 Andy 做的
指紋、付款、刪除、合併、少跑刀、送安全審查、換版。
