# 送檔:產品和刀單不從 GitHub 抓,用 ssh 送進測試 Mac

27 的 `aib27-knives.sh`、`aib27-rest.sh` 沒動。下面是下一版用的,程式由 `tools/new-round.sh` 產生。目前只用假環境走過,沒上過真的 Mac。

**怎麼送:** 測試 Mac 照樣從 GitHub 拿底(68167a1f)和引擎(743dd662f2)。新的提交打成 git bundle,只裝底以外的部分,用 ssh 送進 `~/aib28-in`,再疊上去。

## 1. 在雲端做
在另外複製的一份本倉裡,先關掉推送:
```
git clone https://github.com/lfu0327/ez2-timesave-four.git ts28 && cd ts28
git checkout claude/project-thread-eqqimm && git remote set-url --push origin no-push
mkdir ../in28
bash tools/new-round.sh <產品提交40碼> claude/relay-auto-continue-1222-final 28 <ez2-aib的倉> <aib-xtask> <knife-watch> ../in28
```
看分類、寫 `words-<前8碼>.txt`、審過,在這一份裡提交(不推)。再打包:
```
bash tools/local-carry.sh pack 28 ../in28 <ez2-aib的倉> <產品提交40碼>
```
它會照測試 Mac 的做法疊一次,對 40 碼,再印出「本倉提交」和「清單 sha256」。這兩個值寫進執行單。推得出去的倉、還沒寫的例外、GitHub 上已經拿得到的提交,都會停。

## 2. 送
`in28` 整夾拿到有 ssh 的那台,每台 Mac 一次:
```
bash in28/local-carry.sh send <主機> <清單sha256>
```
送前送後各對一次 sha256。已經有的檔不蓋,內容不一樣就停。

## 3. 開跑
```
bash ~/aib28-in/aib28-knives.sh start 1 <本倉提交>
```
其餘和 27 一樣,789 把用 `~/aib28-in/aib28-rest.sh`。開跑以前先核對:夾只有自己能看、原始碼的 sha256、兩個檔裡的 40 碼。有一個不對就停,這時還沒建任何東西。產品和刀單那兩份原始碼的推送位址都改成 `no-push`。

補跑名單是新的本倉提交:用同一個送檔夾再 `pack` 一次、再 `send`,舊檔留著。

## 4. 收回、清掉
```
bash in28/local-carry.sh back <主機> k        # 大跑;789 把用 r,補跑 a 用 ma
bash in28/local-carry.sh wipe <主機> k <收據包sha256>
```
- `back`:在那台打包、收回 `in28/back/<主機>/`、對 sha256。
- `wipe`:兩邊都有同一包,而且打包以後沒再跑過,才刪那台的整個工作夾和收據包。先清 `r`、`ma`,最後清 `k`。最後一個清完,`~/aib28-in` 一起刪,再印那台還剩什麼。
- 平常的 `clean` 照舊,只清編譯和下載的,收據留著。

## 做不到的
- Mac 有開 Time Machine 或別的備份,送進去的檔可能被備份走。開跑前先只讀看一次 `tmutil destinationinfo`。
- 中途斷電,暫存夾裡可能留下刀的工作夾。`wipe` 會列出來,不自己刪。
- 底和引擎還是要連 GitHub,編譯要連套件站;那兩邊看不到新的提交。
