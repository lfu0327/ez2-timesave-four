# 送檔:產品和刀單不從 GitHub 抓,用 ssh 送進測試 Mac

27 的 `aib27-knives.sh`、`aib27-rest.sh` 沒動。下面是下一版用的,程式由 `tools/new-round.sh` 產生。`NN` 是版號。目前只用假環境走過,沒上過真的 Mac。

**怎麼送:** 測試 Mac 照樣從 GitHub 拿底(68167a1f)和引擎(743dd662f2)。新的提交打成 git bundle,只裝底以外的部分,用 ssh 送進 `~/aibNN-in`,再疊上去。

## 1. 在雲端做
在另外複製的一份本倉裡,先關掉推送(產品那份倉也一樣設 `no-push`):
```
git clone https://github.com/lfu0327/ez2-timesave-four.git tsNN && cd tsNN
git checkout claude/project-thread-eqqimm && git remote set-url --push origin no-push
mkdir ../inNN
bash tools/new-round.sh <產品提交40碼> claude/relay-auto-continue-1222-final NN <ez2-aib的倉> <aib-xtask> <knife-watch> ../inNN
```
看分類、寫 `words-<前8碼>.txt`、審過,在這一份裡提交(不推)。再打包:
```
bash tools/local-carry.sh pack NN ../inNN <產品提交40碼>
```
它會照測試 Mac 的做法疊一次,對 40 碼,再印出「本倉提交」和「清單 sha256」。這兩個值寫進執行單。推得出去的倉、還沒寫的例外、GitHub 上已經拿得到的提交,都會停。

`new-round.sh` 不給送檔夾時,GitHub 拿不到的提交也會停。

## 2. 送
`inNN` 整夾拿到有 ssh 的那台,每台 Mac 一次:
```
bash inNN/local-carry.sh send <主機> <清單sha256>
```
送前送後各對一次 sha256。已經有的檔不蓋,內容不一樣就停。傳到一半斷線,重送就好。送了沒開跑、或產品提交換了要換一份:`local-carry.sh unsend <主機>`,只清送檔夾和工具包。

## 3. 開跑
```
bash ~/aibNN-in/aibNN-knives.sh start 1 <本倉提交>
```
其餘和 27 一樣,789 把用 `~/aibNN-in/aibNN-rest.sh`。開跑以前先核對:夾只有自己能看、原始碼的 sha256、兩個檔裡的 40 碼。有一個不對就停,這時還沒建任何東西。產品和刀單那兩份原始碼的推送位址都改成 `no-push`。

補跑名單是新的本倉提交:用同一個送檔夾再 `pack` 一次、再 `send`,舊檔留著。`more.sh` 檔頭寫的「推上 git」在這裡改成「只在這一份提交」。

## 4. 收回、清掉
```
bash inNN/local-carry.sh back <主機> k        # 大跑;789 把用 r,補跑 a 用 ma
bash inNN/local-carry.sh wipe <主機> k <收據包sha256>
```
- `back`:在那台打包、收回 `inNN/back/<主機>/`、對 sha256。
- 下載或編譯失敗、沒跑成的那台也是這樣收、這樣清。
- 在跑的時候不收,等跑完或先 `stop`。
- `wipe`:兩邊都有同一包,而且打包以後什麼都沒再寫過,才刪那台的整個工作夾和收據包。先清 `r`、`ma`,最後清 `k`:補跑要用大跑那份引擎,**補跑全部結束前不要清 `k`**。最後一個清完,`~/aibNN-in` 一起刪,再印那台還剩什麼。沒清完會停,可以再清一次。
- 平常的 `clean` 照舊,只清編譯和下載的,收據留著。

## 做不到的
- Mac 有開 Time Machine 或別的備份,送進去的檔可能被備份走。開跑前先只讀看一次 `tmutil destinationinfo`。
- 中途斷電,暫存夾裡可能留下刀的工作夾。`wipe` 會列出來,不自己刪。
- 測試程式當掉時,macOS 可能在 `~/Library/Logs/DiagnosticReports` 留下函式名。`wipe` 不碰,要看就只讀看一次。
- 底和引擎還是要連 GitHub,編譯要連套件站;那兩邊看不到新的提交。
