# 剩下三堆怎麼跑:Windows 80、Linux 26、要人在場 18(12-23 14:25)

**三堆都還沒跑過。我的建議:18 把排在第一台 Mac 的大跑後面,不用 Andy 按任何東西;Windows 用 Win-1 一台跑完,他新的順序裡它排第二,可以和 Mac 同時跑;Linux 用 GitHub 的電腦,先等安全席點頭。**

順序照 Andy 12-23 13:54:Mac-1 → Win-1 → Mac-2 → Mac-3 → Win-2 → GitHub → Mac-4。只能在某個系統跑的刀,在那個系統裡照同樣的先後挑。

時間都是估的,標「實測」的才是量過的。這 124 把沒有結果以前,27 或 28 都不能說「全跑過」。

## 要人在場的 18 把:讀完程式,跑的時候不用人按
名單照刀檔的標記叫「要人在場」。標記的意思其實是「GitHub 上沒有這個環境,要在真的 Mac 上跑」。
- **哪台:** Mac-1,接在大跑和 789 把後面。要 Apple 晶片、有 Google Chrome。
- **要多久:** 估 1 到 1.5 小時,大多花在重編 aibd。

| 刀檔 | 把 | 需要什麼 | 會不會跳出要按的 |
|---|---|---|---|
| `knives-by-hand-devflow-walk.sh` | 15 | Chrome;機器上不能有人用、不能有 claude 或 codex 在跑(它會看整台的程式) | 不會,畫面在背景開,自己點 |
| `knives-by-hand-presence-se.sh` | 2 | 安全晶片;Mac 登入著、螢幕沒鎖 | 不會,用的是不需要指紋的測試鑰匙 |
| `knives-by-hand-foreground-child.sh` | 1 | 從終端機或連線中的 ssh 跑,不能由系統背景排程開 | 不會 |

- **怎麼跑:** 在一份乾淨的原始碼裡,同一個連線依序跑三份,用 `aib-knife --in-place 刀檔`。它會先跑一次沒改的,綠了才下刀。走查那份先設 `WALK_BROWSER`、`WALK_OUT`。中途不要按 Ctrl-C:會留下有憑證的瀏覽器夾。
- **Andy 要做的,併成一次:** 開跑前把 Mac-1 登入、螢幕不要鎖。沒有別的。
- **還不確定:** 螢幕鎖著時那 2 把會不會紅,沒試過,所以要求不鎖。這條路也還沒在 Mac 上試過。

## Windows 80 把
**可以準備開,還不能直接跑:怎麼連到 Win-1 沒有人查過。先做「第 0 步」,全部對了再往下。**

66 把有編號,14 把在 `scripts/check-win-job-knives.sh` 裡,沒有編號。
- **哪台:** Win-1;它不能用才換 Win-2;兩台都不能用才用 GitHub 的 Windows。
- **要多久:** 第 1 段以前在 Win-1 實測 6,531 秒(1.8 小時,原始碼裡的紀錄,不是這個提交)。整段抓 3 小時,加第一次編譯。
- **不會跳出要按的:** 讀程式沒看到會叫出 Windows Hello 的。沒在真機看過。
- **沒試過:** 下面的指令只在 Linux 讀過、對過語法,沒有在 Windows 跑過。第一次請一段一段來,不要串成一行。

### 第 0 步:先確認這些(只看不改,有一樣不對就停下回報)
| 要確認 | 怎麼看 | 要是什麼 |
|---|---|---|
| 怎麼連、用哪個使用者 | 問 Andy,或看他那台的連線設定裡有沒有 Win-1。內部檔有寫 | 能連,而且是 Andy 自己的使用者 |
| 連進去是哪種命令列 | `echo $0; uname -s` | 要進 Git Bash(`MINGW64…`)。是 cmd 或 PowerShell 就先開 `"C:\Program Files\Git\bin\bash.exe" -l` |
| 有沒有人登入著桌面 | `query user` | Andy 登入著。ssh 進去的不在桌面上,開視窗的刀可能會在沒改程式時就紅;紅了改從桌面上的 Git Bash 開 |
| 有沒有人在用 | `tasklist | grep -iE "cargo|rustc|link.exe|aib"` | 什麼都沒有。有就等,不要關它 |
| 有沒有人拿租約 | `cat ~/.ez2-aib/state/host-lease.json` | 沒有這個檔,或已過期 |
| 空間 | `df -h /c` | 剩 40 GB 以上 |
| 工具 | `rustc +1.99.1 --version; git --version; python3 --version` | 三個都有。`python3` 在 Windows 常是商店的空殼,要真的印出版本 |
| 連結程式 | 第一次編譯過就有 | 沒有就停,不要自己裝 |
| 睡眠、更新 | 問 Andy | 3 小時內不睡、不自動重開 |

### 第 0.5 步:清沒用但安全的
只列,不刪:`du -sh ~/aib*/target ~/*/target "$TEMP"/run-knives* 2>/dev/null`。
確定是編譯產物、沒有程式在用、重編就有,才清;清完記下空出多少。收據、備份、別人的檔、分不清楚的,一律留著問。

### 第 1 步:放程式
```
mkdir /c/aib27w && cd /c/aib27w && mkdir tmp out
git clone --filter=blob:none --no-checkout https://github.com/ez2app/ez2-aib.git src && cd src
git fetch origin claude/relay-auto-continue-1222-final
git checkout --detach 68167a1f2823292ea7acaaa8d7278bca0df49e15 && git status --short
curl -fsSLo ../win15.json https://raw.githubusercontent.com/lfu0327/ez2-timesave-four/289172135904acf5d3e5b509e5719218cb7ffb78/lists/after-swap/win15-68167a1f.json
sha256sum ../win15.json
```
`git status` 要什麼都沒印;雜湊要是 `5c849c93d49ff989db7f0cca83cbbb6760e66f2f8897d7667b7e7d5a01e6b9f6`。

### 第 2 步:環境和引擎(每開一個新視窗都要重貼)
```
cd /c/aib27w/src; umask 022; export TMPDIR=/c/aib27w/tmp RUSTFLAGS="-D warnings" CARGO_INCREMENTAL=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\aib27w\target'
cargo build -q --locked -p aib-knife && cp /c/aib27w/target/debug/aib-knife.exe /c/aib27w/aib-knife.exe
sha256sum /c/aib27w/aib-knife.exe
```
引擎用這個提交自己的 `aib-knife`,和 GitHub 的 Windows 同一個做法,不是 Mac 大跑的 743dd662f2。收據要寫明。

### 第 3 步:分三段跑,一段完再下一段
```
AIB_KNIVES_RUNNER=/c/aib27w/aib-knife.exe bash crates/aib-knife/run-knives.sh rust-windows > ../out/1.txt 2>&1; echo $?
bash scripts/check-win-job-knives.sh > ../out/2.txt 2>&1; echo $?
/c/aib27w/aib-knife.exe --in-place --workers 1 --count-file /c/aib27w/out/3.count --spec /c/aib27w/win15.json > ../out/3.txt 2>&1; echo $?
```
每段跑完看 `git status --short`,要是空的。算數的條件,少一個就不算:
| 段 | 把 | 要看到 |
|---|---|---|
| 1 | 51 | 代碼 0、`KNIVES-OK job=rust-windows scripts=20`,20 行 `KNIVES-COUNT` 的 bit 加起來 51,沒有 `KNIVES-COUNT-BAD` |
| 2 | 14 | 代碼 0、`bit 14 / not fallen 0 / undecided 0 / survived 0`。它自己只要求大於 0,14 要人看 |
| 3 | 15 | 代碼 0,`3.count` 寫 15 把全咬到 |

- **沒咬到:** 不重跑、不改,貼回那一段最後 40 行。
- **環境問題**(缺工具、開不了視窗、沒改程式就紅):記下來,不重跑。
- **中途斷線:** 先 `/c/aib27w/aib-knife.exe --repo /c/aib27w/src --restore`,再看 `git status --short`;第 2 段不歸它管,有改到就貼回來。整段重來,不接續。

### 第 4 步:收和清
`cd /c/aib27w && git -C src rev-parse HEAD > out/head.txt && tar czf aib27w-out.tgz out && sha256sum aib27w-out.tgz`,抓回來、對過雜湊,才清自己的:確認沒有自己開的 `cargo`、`aib-knife` 在跑,再刪 `/c/aib27w/src`、`target`、`tmp`。`out` 和壓縮檔留著。

- **要誰按:** Andy 說 Win-1 可以用、告訴我們怎麼連;由他 Mac 上那一席開跑。
- **好處:** 不佔 Mac,也不佔 GitHub 名額,能和大跑同時跑。
- **缺點:** 那台要空出 3 小時。改在 GitHub 的 Windows 跑可以省這 3 小時,但佔名額、排在他順序的後面,也不是真的使用者電腦。

## Linux 26 把:照新順序用 GitHub 的 Linux
`knives-linux-reaper` 17、`sitecode-linux` 5、`orphans` 2、`any-file` 1、寫在 `cloud-host.yml` 的 1。
- **哪台:** 他的順序裡,跑得了 Linux 的只有 GitHub 的電腦;我們的雲端不在順序裡,要用得先問他。我建議 GitHub:剛好不是 root,不用另外處理;代價是佔一格,而且要先推一支跑它的設定檔,要他點頭。雲端是備用,不佔名額,但預設是 root。這些測試只看 Linux 核心和 GNU 的 find、tar,不看是哪家的機器。
- **條件,少一個就不算:**
  1. 安全席點頭。他 00:54 的條件是全部在 Mac 跑,這 26 把在 Mac 上是空的,要他明說 Linux 的收據算數。
  2. **不能用 root 跑。** `cloud-host.yml` 那把要一個讀不到的夾,root 什麼都讀得到,會量錯;雲端預設就是 root。
  3. 機器上沒有別的編譯在跑:reaper 有幾支要在 1 秒內收掉,忙的時候會自己紅。
  4. 提交、引擎、Rust 版本和大跑同一份;空間留 40 GB;跑完清掉。
- **怎麼跑:** 用有編號的 26 把列單子,`aib-knife --spec`,規矩和 789 把那支一樣(先綠、10 分鐘內、沒咬到就停)。
- **要多久:** 四核的機器估 1 到 1.5 小時。
- **要誰按:** 安全席先點頭;用 GitHub 要 Andy 同意推設定檔,用雲端要 Andy 同意改順序。收據寫明在哪裡跑。

## 順序
| 先後 | 哪一堆 | 等什麼 |
|---|---|---|
| 1 | Windows 80 | Win-1 怎麼連、第 0 步全對;不用等 Mac |
| 2 | Linux 26 | 安全席點頭,Andy 選 GitHub 或雲端 |
| 3 | 要人在場 18 | Mac-1 大跑和 789 把跑完,Andy 讓它登入著不鎖 |

每一堆跑前都先查那台的狀態、先列再清沒用但安全的;跑完清自己的。

27 跑過的不能算到 28;28 定稿以後,三堆都要在 28 上再跑一次。所以如果很快要換手,Windows 和 Linux 可以直接等 28 再跑,省掉一次。代價是 27 這三堆一直沒有證據,要 Andy 和安全席點頭。
