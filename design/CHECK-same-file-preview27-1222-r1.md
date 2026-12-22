# preview.27 換版：從頭到尾都是同一個檔（1222 r1）

目標（DEV-RULES R35 第 2 項）：**只在測試機編一次**，預覽的、收據上的、測試機打開的、換上去的，sha256 和 CDHash 都一樣。有一個不同，換版單就不送。
指紋由 Andy 本人按。這份只寫步驟，沒有編、沒有換、沒有碰任何機器。**Mac 的指令是照倉庫裡的發版流程和程式寫的，還沒在真的 Mac 上跑過。**

## 1. 上次（12-20 r47a）為什麼對不上

紀錄（`HANDOVER-r47a-8h.md` 23:16–23:22）：單子上的新程式不在要換上的位置 → 在他的 Mac 重編三支 → 三支雜湊全部不同 → 停住，沒有硬換。停得對。

| 原因 | 根據 | 怎麼擋 |
|---|---|---|
| 編好的檔沒有收好，要用時找不到 | 交接 23:16「bin 無 aibd.new-…」 | 編完當場存兩份、寫 `SHA256SUMS`，**找不到就整套重來，不補編**（步驟 3、9） |
| 在他的 Mac 重編 | 交接 23:17「本機編譯三支」 | R35、R36：只在測試機編 |
| 少了版號後綴 | 後綴是編的時候由環境變數 `AIBD_LOCAL_LABEL` 寫進去的（`crates/aibd/src/selfcheck.rs` 第 83 行）；沒設就沒有 | 編譯設定寫成一個檔，編完先看 `--version`（步驟 1、2） |
| 路徑和旗標不同 | 發版流程用 `--remap-path-prefix` 把家目錄、cargo 夾、原始碼夾換成固定字（`aibd-release.yml` 第 120 行）；沒設就會把那台機器的路徑編進去 | 同上，旗標照抄；編完查檔裡沒有機器路徑（步驟 2） |
| 截圖小程式跟著不同 | `aib-capture` 編的時候寫入 aibd 的 CDHash（`AIB_CAPTURE_PARENT_CDHASH`），aibd 一變它就變 | 先簽 aibd，再編它，兩支一起換（步驟 2） |
| `aib-signlint` 也不同 | 它不讀版號後綴，所以不只是少後綴，旗標、路徑或工具至少還有一樣不同（**推論**；當時的旗標沒有留下紀錄，沒查） | 環境整份記進收據（步驟 1） |

重點：**不要靠「重編會一樣」**。就算設定全對，也沒有人量過這三支重編會不會一字不差。要靠的是同一個檔一路傳過去。

## 2. 步驟

每一步寫「過 / 不過 / 沒查」。不過或沒查就停在那一步。

### 編之前

**步驟 1：定住來源和環境**（測試機）
- 提交是最後的、兩席審完；工作樹乾淨（`git status --porcelain` 沒有輸出）。`apps/web/dist` 裡多一個檔也會被編進去。
- 沒有設 `AIBD_WEB_DIST`（設了會換掉頁面）。
- 把下面全部寫進 `BUILD-ENV-<版號>.txt`：提交 40 碼、樹、`rustc -vV`、`cargo -V`、`xcodebuild -version` 或 `clang --version`、`xcrun --show-sdk-version`、`sw_vers`、`RUSTFLAGS`、`AIBD_LOCAL_LABEL`、`--target`、`cargo` 整行指令。
- 不寫機器名、帳號、路徑（公開倉也會看到）。

### 編一次

**步驟 2：編、簽、量**（測試機，順序不能換）

```bash
export RUSTFLAGS="-D warnings --remap-path-prefix=$HOME=/home --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$PWD=/src"
export AIBD_LOCAL_LABEL="pv27-r1-<提交前 10 碼>"
T=aarch64-apple-darwin          # 照要換上的那台 Mac
mkdir OUT                       # 已經有就停，不覆寫
cargo build --release --locked -p aibd -p aib-signlint --target "$T"
cp "target/$T/release/aibd" OUT/aibd
cp "target/$T/release/aib-signlint" OUT/aib-signlint
codesign -s - -f --options runtime --identifier app.Ez2.AIB.aibd OUT/aibd
AIB_CAPTURE_TARGET="$T" bash scripts/release/aib-capture-mac.sh OUT/aibd OUT/aib-capture
```

- 簽名會改檔案內容，所以**雜湊一律在簽完之後量**；簽完不准再簽、不准 `strip`。
- `aib-signlint` 上次怎麼簽：倉庫裡沒寫，**沒查**。照上一版換版單的做法，寫進步驟檔。
- 編完馬上看四件事：
  - `OUT/aibd --version` 要一字不差等於 `aibd 0.2.0-preview.27 macos-aarch64 pv27-r1-<10 碼>`。
  - `OUT/aib-capture expect` 印的 40 碼等於 aibd 的 CDHash。
  - `codesign -v --strict` 三支都過。
  - 檔裡沒有編譯機的路徑：`grep -a -c -F "$HOME" OUT/aibd` 是 0。

**步驟 3：寫收據、收好**（測試機）

```bash
cd OUT
shasum -a 256 aibd aib-capture aib-signlint > SHA256SUMS
for f in aibd aib-capture aib-signlint; do
  printf '%s %s\n' "$(codesign -dvvv "$f" 2>&1 | sed -n 's/^CDHash=//p')" "$f"
done > CDHASHES
chmod 555 aibd aib-capture aib-signlint
```

- 這兩個檔就是**收據值**。之後每一步都跟它比，不跟人抄的字比。
- 存兩份：測試機一份、他的 Mac 一份（放在換版要用的資料夾旁，不放進正在用的位置）。每份存完用 `shasum -a 256 -c SHA256SUMS` 重量一次。
- 收據的 sha256 寫進換版單的固定值，三支都要。

### 用同一個檔走完

**步驟 4：測試機打開的那一顆**（R35 第 3、4 項）
- 用步驟 3 的檔換上，不是 `target/` 裡的檔。
- 程式跑著的時候量：先從程序找到它真正的路徑，再量那個檔。

```bash
P=$(lsof -a -p <aibd 的程序號> -d txt -Fn | sed -n 's/^n//p' | head -1)
shasum -a 256 "$P"; codesign -dvvv "$P" 2>&1 | sed -n 's/^CDHash=//p'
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
- 要看 GitHub 的結果時，打開那一格看它在哪種機器跑、有沒有印「沒有跑」。顏色不算。
- 沒有真 Mac 就沒證據的刀，看刀單第 7 欄（試列是 4,197 把）。
- Windows 和 Linux 的結果也看那一步有沒有真的跑：`3373c76` 上 Windows 的測試紅了，後面的刀全被跳過。

### 換版單送出前

**步驟 7：四個值並排**

| | 收據（步驟 3） | 測試機打開（步驟 4） | 預覽（步驟 5） | 要換上的檔（現在量） |
|---|---|---|---|---|
| aibd sha256 | | | | |
| aibd CDHash | | | | |
| aib-capture sha256 | | | 預覽沒跑到就寫「沒查」 | |
| aib-capture CDHash | | | 同上 | |
| aib-signlint sha256 | | | 同上 | |
| aib-signlint CDHash | | | 同上 | |

- 要換上的檔：在他的 Mac 上，對**換版單真的會搬的那個路徑**現場量，不是量備份。
- 任何一格不同，或 aibd 那兩列有一格空著 ⇒ 不送。
- 每一格附量的指令和時間；不准從前一格抄。

**步驟 8：換版單自己核對**
- 換版單裡的固定值和 `SHA256SUMS`、`CDHASHES` 比，三支都比。
- 上次先後缺了保命清單檔和程式檔。所以單子一開始就把要用到的檔全部檢查一次：在不在、雜湊對不對，**一次印出全部缺的**，不要停在第一個。
- 要檢查的檔：三支新程式、退版腳本、三支舊程式的備份、資料庫備份夾的雜湊檔、保命清單檔、收據。
- 先試跑（dry），結束碼 0 才出正式檔。
- `aib-signlint check <換版單>` 剩 0；安全席看過；之後一個字都不改。

### 按指紋的那一刻

**步驟 9：指紋**
- 先把指紋視窗會出現的前 16 碼給 Andy 對，**他本人按**。
- 找不到檔、雜湊不同、少一格，都回步驟 1 重來，用新的版次（`pv27-r2`）。**不在他的 Mac 補編，不把單子的雜湊改成新編的那支。** 要改，預覽、測試機、收據都要用新檔重走一次。

### 換上之後

**步驟 10：讀回來**
- 對正在跑的程序再量一次（步驟 4 的指令），sha256、CDHash 等於收據值。
- `--version` 有後綴；`aib-capture expect` 等於 aibd 的 CDHash。
- 貼換版單印的 `SWAP-OK`、`SEATS n/n`、`MUST-DO` 原文，和退版檔的雜湊。
- 用真帳號各開一個 Claude 和 Codex 新席送一句；做之前收據寫「沒驗」。

## 3. 三個平台

| 平台 | 同一個檔怎麼比 | 狀態 |
|---|---|---|
| Mac | sha256 加 CDHash | 指令沒在真的 Mac 上跑過 |
| Windows | `Get-FileHash -Algorithm SHA256`；沒有 CDHash。要先編 `aib-start.exe`，再用 `AIB_START_EXE` 編進 aibd，所以兩支都要記 | 沒驗；這次換版不裝在 Windows |
| Linux | `sha256sum`；沒有 CDHash，也沒有 `aib-capture` 的權限問題 | 沒驗；這次換版不裝在 Linux |

這些步驟做穩 3 輪之後，照 R45 寫成 Rust，三個平台都能跑。

## 4. 要先補的

| 缺什麼 | 誰 | 建議 |
|---|---|---|
| 上次原本那三支的旗標紀錄 | 有那台機器的人 | 不找也可以：27 全部重編，舊檔不用 |
| `aib-signlint` 的簽法 | 換版單的席 | 開編前寫進步驟檔 |
| 現在裝的版本 | 在那台 Mac 上看 `--version` | 開編前看，它決定資料表算不算有改 |
| 資料表 | 換版單的席 | `aib-store` 從 preview.24 到這裡有改（6 個檔，多 647 行），從 `902a4b03` 到 `3373c76` 沒改。現在裝的若是 24，要照 R35 第 4、5 項走「只有新增」那條路 |

- 真的跑過：沒有。這份是照程式和發版流程寫的步驟。
- 只讀過：`selfcheck.rs`、`preview.rs`、`aibd/build.rs`、`aib-capture`、`aib-capture-mac.sh`、`aibd-release.yml`、`aibd.yml`、`HANDOVER-r47a-8h.md`。
- 三平台：Mac 的指令沒在 Mac 上試過；Windows、Linux 沒驗。
