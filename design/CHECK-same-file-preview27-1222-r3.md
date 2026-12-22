# preview.27 換版：從頭到尾都是同一個檔（1222 r3）

目標（DEV-RULES R35 第 2 項）：**只在測試機編一次**，預覽的、收據上的、測試機打開的、換上去的，sha256 和 CDHash 都一樣。有一個不同，換版單就不送。
指紋由 Andy 本人按。這份只寫步驟，沒有編、沒有換、沒有碰任何機器。
**哪些在真 Mac 上跑過**：只有步驟 2 的主幹。`3373c76` 的發版流程在 GitHub 的真 Mac（`macos-26-arm64`）上編了 aibd、簽了名、編了 `aib-capture`，`--version` 和 `selfcheck` 都過。版號後綴、其他三支、步驟 3 到 10 都**還沒在真的 Mac 上試過**，第一次照做要逐行看輸出。

r3 改了什麼：aib-開發bot 對照原始碼複審 r2 之後的三個小改：步驟 3 失敗就停、兩個資料夾一定用絕對路徑、另外三支標明等 r47a 換版單。
r2 改了什麼：另一個獨立 AI 審過 r1，加上另外兩個頻道的意見，逐點查證後改。最重要的一點：r1 的編譯指令在編失敗時會拿到舊檔，後面每一步還是會顯示「都一樣」。

## 0. 範圍

**只認「最後提交」**：27 會先推草稿 PR 等 CI，那時的提交還不算。等帳號登入接力另外傳一則寫明「最後提交」，才開始步驟 1。

**要核對的執行檔是五支：**

| 執行檔 | 這次換不換 |
|---|---|
| `aibd` | 換 |
| `aib-capture` | 一定要跟著換（編進了 aibd 的 CDHash） |
| `aib-signlint`、`aib-drive`、`aib-slice` | 看 27 有沒有動到它們或它們用的套件。從 `902a4b03` 到 `3373c76` 只有版號變。**沿用的也要量雜湊**，記「沿用，和現在裝的一樣」 |

r47a 的換版單不在 GitHub，**沒看到**。交接紀錄裡比過雜湊的是 `aibd`、`aib-capture`、`aib-signlint` 三支，沒有提到另外兩支。實際搬哪幾支，要看那張單。

## 1. 上次（12-20 r47a）為什麼對不上

紀錄（`HANDOVER-r47a-8h.md` 23:16–23:22）：單子上的新程式不在要換上的位置 → 在他的 Mac 重編三支 → 三支雜湊全部不同 → 停住，沒有硬換。停得對。

| 原因 | 根據 | 怎麼擋 |
|---|---|---|
| 編好的檔沒有收好，要用時找不到 | 交接 23:16「bin 無 aibd.new-…」 | 編完當場收好、寫 `SHA256SUMS`，換版單開頭先查檔在不在，**找不到就整套重來，不補編**（步驟 3、9） |
| 在他的 Mac 重編 | 交接 23:17「本機編譯三支」 | R35、R36：只在測試機編 |
| 少了版號後綴 | 後綴是編的時候由環境變數 `AIBD_LOCAL_LABEL` 寫進去的（`crates/aibd/src/selfcheck.rs` 第 83 行）；沒設就沒有 | 編譯設定寫成一個檔，編完先看 `--version`（步驟 1、2） |
| 路徑和旗標不同 | 發版流程用 `--remap-path-prefix` 把家目錄、cargo 夾、原始碼夾換成固定字（`aibd-release.yml` 第 120 行）；沒設就會把那台機器的路徑編進去 | 同上，旗標照抄；編完查檔裡沒有機器路徑（步驟 2） |
| 截圖小程式跟著不同 | `aib-capture` 編的時候寫入 aibd 的 CDHash（`AIB_CAPTURE_PARENT_CDHASH`），aibd 一變它就變 | 先簽 aibd，再編它，兩支一起換（步驟 2） |
| `aib-signlint` 也不同 | 它不讀版號後綴，所以不只是少後綴，簽法、旗標、路徑或工具至少還有一樣不同（**推論**；當時的紀錄沒有留下，沒查） | 環境整份記進收據（步驟 1） |

重點：**不要靠「重編會一樣」**。就算設定全對，也沒有人量過這三支重編會不會一字不差。要靠的是同一個檔一路傳過去。

## 2. 步驟

每一步寫「過 / 不過 / 沒查」。不過或沒查就停在那一步。

### 編之前

**步驟 1：定住來源和環境**（測試機）
- 提交是最後的、兩席審完；工作樹乾淨（`git status --porcelain` 沒有輸出）。`apps/web/dist` 裡多一個檔也會被編進去。
- 沒有設 `AIBD_WEB_DIST`（設了會換掉頁面）。
- 把下面全部寫進 `BUILD-ENV-<版號>.txt`：`~/.cargo/config.toml` 的內容（沒有就寫沒有）、有沒有 `CARGO_PROFILE_*`、提交 40 碼、樹、`rustc -vV`、`cargo -V`、`xcodebuild -version` 或 `clang --version`、`xcrun --show-sdk-version`、`sw_vers`、`RUSTFLAGS`、`AIBD_LOCAL_LABEL`、`--target`、`cargo` 整行指令。
- 不寫機器名、帳號、路徑（公開倉也會看到）。

### 編一次

**步驟 2：編、簽、看**（測試機，順序不能換；存成檔用 `bash` 跑，不要逐行貼）

```bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
[ -z "$(git status --porcelain)" ]                    # 樹要乾淨
[ "$(git rev-parse HEAD)" = "<最後提交 40 碼>" ]
unset CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS RUSTC_WRAPPER AIBD_WEB_DIST
export CARGO_TARGET_DIR="<全新的資料夾，絕對路徑>"     # 不准用跑過刀或編過別的提交的
O="<放成品的新資料夾，絕對路徑，在原始碼夾外面>"
for d in "$CARGO_TARGET_DIR" "$O"; do
  case "$d" in /*) ;; *) echo "要用絕對路徑：$d"; exit 1 ;; esac
done
mkdir "$CARGO_TARGET_DIR" "$O"                        # 有一個已經在就會失敗，整個停住
export RUSTFLAGS="-D warnings --remap-path-prefix=$HOME=/home --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$PWD=/src"
export AIBD_LOCAL_LABEL="pv27-r1-$(git rev-parse HEAD | cut -c1-10)"
T=aarch64-apple-darwin                                # 照要換上的那台 Mac
cargo build --release --locked -p aibd --target "$T"  # aibd 自己編一次
cp "$CARGO_TARGET_DIR/$T/release/aibd" "$O/aibd"
codesign -s - -f --options runtime --identifier app.Ez2.AIB.aibd "$O/aibd"
AIB_CAPTURE_TARGET="$T" bash scripts/release/aib-capture-mac.sh "$O/aibd" "$O/aib-capture"
# aib-signlint、aib-drive、aib-slice：等 r47a 換版單，看到之前不編、不簽
```

- **編譯夾一定要全新的。** 放過刀的夾子，cargo 可能把被刀改過的舊成品當成最新的（R42），之後每一步的雜湊還是會「都一樣」，但換上去的是錯的程式。`mkdir` 遇到已經有的資料夾會失敗，`set -e` 就整個停住。
- **aibd 自己編，不和別支一起編。** 一起編的套件不同，編出來的 aibd 可能不同（推論，沒量過）。所以只比測試機編的這一顆，**不拿 GitHub 發版那顆的雜湊來比**，不同也不代表有錯。
- 簽名會改檔案內容，所以**雜湊一律在簽完之後量**；簽完不准再簽、不准 `strip`。複製和 `chmod` 不影響兩種雜湊。
- `aib-signlint`、`aib-drive`、`aib-slice` 的編譯指令和簽法：**等 r47a 換版單**（已請 Andy 給，倉庫裡沒有）。
  - 27 沒動到它們和它們用的套件 ⇒ 沿用現在裝的，不重編，照樣量雜湊。
  - 27 有動到 ⇒ 看到那張單、把指令寫進上面那個檔之後才編。

編完馬上看，有一項不對就停：

```bash
set -euo pipefail
"$O/aibd" --version              # 一字不差：aibd 0.2.0-preview.27 macos-aarch64 pv27-r1-<10 碼>
"$O/aibd" selfcheck --json       # 結束碼 0，web_live 要是 "false"
"$O/aib-capture" expect          # 等於 aibd 的 CDHash
for f in "$O"/*; do
  codesign -v --strict "$f"
  r=0; grep -a -q -F -e "$HOME" -e "${CARGO_HOME:-$HOME/.cargo}" -e "$PWD" "$f" || r=$?
  [ "$r" = 1 ] || { echo "有編譯機路徑，或讀不到：$f"; exit 1; }
done
```

`--version` 的平台字跟著 `T` 走。`aib-capture-mac.sh` 印的最後一行（`aib-capture <sha256> for aibd <cdhash>`）原文放進收據。
這個視窗設了 `RUSTFLAGS` 和後綴，**跑刀和測試要另開一個乾淨的視窗**（R47：多帶環境變數的機器不開跑）。

**步驟 3：寫收據、收好**（測試機）

```bash
set -euo pipefail                                     # chmod 或 shasum 失敗就停
cd "$O"
chmod 555 *
shasum -a 256 * > ../SHA256SUMS
for f in *; do
  c=$(codesign -dvvv "$f" 2>&1 | sed -n 's/^CDHash=//p')
  [ "${#c}" -eq 40 ] || { echo "讀不到 CDHash：$f"; exit 1; }
  printf '%s  %s\n' "$c" "$f"
done > ../CDHASHES
```

- 這兩個檔就是**收據值**。之後每一步都跟它比，不跟人抄的字比。
- 測試機留一份。他的 Mac 上的檔對我們只讀，所以那一份**只能由換版單放，或由 Andy 本人放**。放好後在那個資料夾裡用 `shasum -a 256 -c ../SHA256SUMS` 重量一次。
- 收據的 sha256 和 CDHash 寫進換版單的固定值，要換的每一支都要。

### 用同一個檔走完

**步驟 4：測試機打開的那一顆**（R35 第 3、4 項）
- 用步驟 3 的檔換上，不是 `target/` 裡的檔。
- 程式跑著的時候量。只量路徑上的檔不夠，因為那個檔可能在程式開了之後被換掉，所以**兩樣都量，而且要一樣**：

```bash
P=$(lsof -a -p <aibd 的程序號> -d txt -Fn | sed -n 's/^n//p' | grep '/aibd$')
echo "$P"                                             # 要剛好一行
shasum -a 256 "$P"
codesign -dvvv "$P" 2>&1 | sed -n 's/^CDHash=//p'     # 檔案的
codesign -dvvv +<程序號> 2>&1 | sed -n 's/^CDHash=//p' # 正在跑的那一個；這個寫法沒在 Mac 上試過，先試一次
```

- 舊席接得回來、話還在；退版演練走一趟；用到這一版的新功能。

**步驟 5：預覽的那一顆**（R35 第 1 項）
- 把步驟 3 的 `aibd` 放進內建預覽。aibd 會先複製一份到 `run/`，再量複製出來的那一份（`crates/aibd/src/preview.rs` 的 `stage`），所以可以直接讀它說的值。
- 從 AIB 的預覽頁讀這個預覽的 `running_sha256`（`GET /api/v1/previews`，只給配對過的頁面讀），要等於收據值；再照步驟 4 的指令量 CDHash。
- 預覽會自己換到新的一版，所以**在 Andy 說「可以」的那一刻再讀一次**，記時間、截圖檔名和那個值。之後預覽的檔有換過，就要重看。
- 這一版動到帳號和席位啟動，要在預覽用真帳號送一句（R35 第 3 項）。

**步驟 6：刀和測試的結果，只認真的 Mac**
- 草稿 PR 上的 macOS 格會改到 ubuntu 上、印「這一格沒有跑」就變綠（`aibd.yml` 第 31–35 行、第 166–204 行）。#1035 和之後 preview.27 的草稿都一樣，**那個綠燈不算**。
- Mac 的編譯、測試、刀，只收真的 Mac 印的：收據要有 `uname -s` 是 `Darwin`、`sw_vers`、提交 40 碼，和引擎自己印的行。
- **例外**：`aibd-release.yml` 的 `build (aarch64-apple-darwin…)` 那一格在草稿上也真的在 Mac 上跑，它證明「在 Mac 上編得過、開得起來」，不證明刀和測試。
- 要看 GitHub 的結果時，打開那一格看它在哪種機器跑、有沒有印「沒有跑」。顏色不算。
- 沒有真 Mac 就沒證據的刀，看刀單第 7 欄（試列是 4,172 把）；那個提交上有沒有真的跑，看第 8 欄。空白不是有證據。
- Windows 和 Linux 的結果也看那一步有沒有真的跑：`3373c76` 上 Windows 有 3 個測試紅了（`copilot_box`、`grok_box`、`work_folder`），後面 80 把刀全被跳過。27 沒修好的話，換版說明要寫「Windows 刀沒有證據」。
- **雲端因環境沒過的測試**（例如缺 ssh）：照帳號登入接力的報告逐項填進刀單第 8 節的表，在測試機跑過才算過。

### 換版單送出前

**步驟 7：四個值並排**

| | 收據（步驟 3） | 測試機打開（步驟 4） | 預覽（步驟 5） | 要換上的檔（現在量） |
|---|---|---|---|---|
| aibd sha256 | | |  | |
| aibd CDHash | | |  | |
| aib-capture sha256 | | | 可寫「沒查」 | |
| aib-capture CDHash | | | 可寫「沒查」 | |
| aib-signlint sha256 | | | 可寫「沒查」 | |
| aib-signlint CDHash | | | 可寫「沒查」 | |
| aib-drive sha256 | | | 可寫「沒查」 | |
| aib-drive CDHash | | | 可寫「沒查」 | |
| aib-slice sha256 | | | 可寫「沒查」 | |
| aib-slice CDHash | | | 可寫「沒查」 | |

- 要換上的檔：在他的 Mac 上，對**換版單真的會搬的那個路徑**現場量，不是量備份。
- 任何一格不同 ⇒ 不送。只有「預覽」欄、aibd 以外的可以寫「沒查」；其他每一格都要有值，空著或沒查 ⇒ 不送。
- 沿用不換的那幾支，四格改成「現在裝的」和「換完之後」兩格，要一樣。
- 每一格附量的指令和時間；不准從前一格抄。

**步驟 8：換版單自己核對**
- 換版單裡的固定值和 `SHA256SUMS`、`CDHASHES` 比，要換的每一支都比。
- 上次先後缺了保命清單檔和程式檔。所以單子一開始就把要用到的檔全部檢查一次：在不在、雜湊對不對，**一次印出全部缺的**，不要停在第一個。
- 要檢查的檔：要換的每一支新程式、退版腳本、每一支舊程式的備份、資料庫備份夾的雜湊檔、保命清單檔、收據。
- 先試跑（dry），結束碼 0 才出正式檔。
- `aib-signlint check <換版單>` 剩 0；安全席看過；之後一個字都不改。

### 按指紋的那一刻

**步驟 9：指紋**
- 先把指紋視窗會出現的前 16 碼給 Andy 對，**他本人按**。
- 找不到檔、雜湊不同、少一格，都回步驟 1 重來，用新的版次（`pv27-r2`）。**不在他的 Mac 補編，不把單子的雜湊改成新編的那支。** 要改，預覽、測試機、收據都要用新檔重走一次。

### 換上之後

**步驟 10：讀回來**
- 對正在跑的程序再量一次（步驟 4 的指令，檔案和程序都量），sha256、CDHash 等於收據值。
- `--version` 有後綴；`aib-capture expect` 等於 aibd 的 CDHash。
- 貼換版單印的 `SWAP-OK`、`SEATS n/n`、`MUST-DO` 原文，和退版檔的雜湊。
- 用真帳號各開一個 Claude 和 Codex 新席送一句；做之前收據寫「沒驗」。

## 3. 三個平台

| 平台 | 同一個檔怎麼比 | 狀態 |
|---|---|---|
| Mac | sha256 加 CDHash | 編 aibd、簽、編 `aib-capture` 在 GitHub 的真 Mac 上跑過；其他沒試過 |
| Windows | `Get-FileHash -Algorithm SHA256`；沒有 CDHash。要先編 `aib-start.exe`，再用 `AIB_START_EXE` 編進 aibd，所以兩支都要記 | 沒驗；這次換版不裝在 Windows |
| Linux | `sha256sum`；沒有 CDHash，也沒有 `aib-capture` 的權限問題 | 沒驗；這次換版不裝在 Linux |

這些步驟做穩 3 輪之後，照 R45 寫成 Rust，三個平台都能跑。

## 4. 要先補的

| 缺什麼 | 誰 | 建議 |
|---|---|---|
| 上次原本那三支的旗標紀錄 | 有那台機器的人 | 不找也可以：要換的都重新編，舊檔不用 |
| `aib-signlint`、`aib-drive`、`aib-slice` 的簽法，和 r47a 換版單實際搬哪幾支 | 有那張單的人 | 開編前看 r47a 換版單，寫進步驟 2 |
| 現在裝的版本 | 在那台 Mac 上看 `--version` | aib-開發bot 轉述 Andy 13:12 貼的畫面是 `r47apv1-cc0338295e`、preview.25，12-21 02:07 裝的。開編前仍再看一次，它決定資料表算不算有改 |
| 資料表 | 換版單的席 | `aib-store` 從 preview.24 到這裡有改（6 個檔，多 647 行），從 `902a4b03`（和 `cc0338295` 的 git 樹一樣）到 `3373c76` 沒改。所以現在裝的若真的是 25，到 `3373c76` 為止 `aib-store` 沒有改；**27 有沒有改要等最後提交再看**。若是 24，要照 R35 第 4、5 項走「只有新增」那條路 |

- 真的跑過：這份的步驟我們沒有跑。GitHub 的發版流程在真 Mac 上跑過步驟 2 的主幹（看過那一格的紀錄）。
- 只讀過：`selfcheck.rs`、`preview.rs`、`aibd/build.rs`、`aib-capture`、`aib-capture-mac.sh`、`aibd-release.yml`、`aibd.yml`、`HANDOVER-r47a-8h.md`。
- 三平台：Mac 的步驟 3 到 10 沒在 Mac 上試過；Windows、Linux 沒驗。
