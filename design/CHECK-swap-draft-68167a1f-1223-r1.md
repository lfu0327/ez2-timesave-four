# 核 preview.27 換版單草稿（68167a1f，12-23 00:25，r1）

只讀程式和草稿，**沒有跑、沒有碰任何 Mac**。行號都是 `68167a1f2823292ea7acaaa8d7278bca0df49e15`。
核的是 aib-開發bot 的 `換版單草稿-68167a1f.md`（12-23 00:16）和它引用的步驟檔。

Andy 12-23 00:13「我想要先更新版本，之後再回頭修」；00:17「可以，換版後再跑」（頻道轉來的原話）。
**這是維護者這次的例外，安全席不同意。** 只限這個提交、只限他自己的 Mac。沒有免掉整包測試、clippy、備份、退回演練、點名、他的指紋。Windows 還沒在這個提交跑過，**還沒問他**。

## 1. 一定要改的（照重要排）

1. **跑前跑後比對看錯地方，會漏掉主要的資料夾。** Mac 上 aibd 的資料夾預設是 `~/Library/Application Support/app.Ez2.AIB`（`crates/aibd/src/platform/mod.rs:161`），不在 `~/.ez2-aib`。席位、對話、資料庫都在前者；`~/.ez2-aib/state/accounts` 只有帳號。**兩個都要比，換版前也兩個都要備份。** 我們自己的開跑計畫第 9 節也漏了，一起更正。
2. **`cargo test` 少了 `--no-fail-fast`。** 沒加的話，第一支測試程式紅了就停，後面的都沒跑，就不能說「逐項列出沒過的」。
3. **B4 演練會動到那台測試 Mac 真的 aibd。** 換版單靠 launchd，launchd 開的 aibd 不吃視窗裡設的 `HOME`，會用那個帳號真的家目錄；服務名稱也同一個。乾淨家目錄在 B4 擋不住。做法見第 4 節。
4. **真帳號那一句漏了。** R35 第 3 項：動到登入、帳號、開席或沙盒的版，要**在預覽階段**用真帳號送一句。27 四樣都動了，草稿 B3 沒寫（步驟檔 §2 第 3 點有）。
5. **換版單要給安全的人讀過。** R35 第 6 項除了 `aib-signlint` 0 left，還要一位安全審查讀過單子和退回腳本。A10 只寫前半。安全席不同意先換版，不等於不能讀單子，這件要另外請它。
6. **`aib-signlint`、`aib-drive`、`aib-slice` 都沒有 `--version`**（三支的程式裡找不到）。B2 表下面「換前各印一次 `--version`」做不到，改成只比 sha256。
7. **清環境變數不夠。** 草稿只清 `EZ2_AIB_HOME`。安全席要求還有 `EZ2_AIB_STATE_ROOT`；另外 `AIBD_DATA_DIR`、`AIBD_BIND`、`AIBD_SESSION_POLICY`、`AIBD_PREVIEW`、`CODEX_HOME`、`COPILOT_HOME`、`CLAUDE_CONFIG_DIR`、`GH_TOKEN`、`TZ` 也要是空的。
8. **換版說明檔不能為了補字去改。** 安全席要寫明的殘留（工具在錯誤輸出印 429 的兩種後果、「用瀏覽器打開」沒有沙盒）要寫在**給 Andy 的換版訊息**裡。改 `docs/` 就是新提交，這個例外和所有結果都要重來。

## 2. 整包測試在 Mac 上會碰到什麼（B0、B1）

### 鑰匙圈：只有讀，沒有寫

| 哪裡 | 做什麼 | 會不會改 |
|---|---|---|
| `crates/aib-sys/src/presence_macos.rs:1149` | 查一個不存在的項目 | 不會 |
| `crates/aibd/tests/pr_open.rs:43`、`:108` | 開 PR 前查有沒有那個倉的 GitHub 金鑰，名字是假的 | 不會 |
| `crates/aibd/src/workspace.rs:290`（同檔測試、`tests/seat_copilot_home.rs`、`tests/seat_brand_restart.rs` 會走到） | 叫 `/usr/bin/security find-generic-password` 問 `copilot-cli` 在不在，不讀內容 | 不會 |
| `crates/aibd/src/agy_box.rs:496`（測試 `the_hands_hold`，442 行起） | `security list-keychains` | 不會 |

- 真的會存、會刪鑰匙圈的程式（`account_relay.rs:6800`、`:7043`，`bot/connect.rs:519`、`:633`）**沒找到測試走到**。
- 會在安全晶片做鑰匙、或跳指紋窗的，全部標了 `#[ignore]`（`presence_macos.rs` 5 個、`aib-approve` 9 個）。**不要加 `--ignored` 或 `--include-ignored`。**
- 換了 `HOME` 以後，`security` 找不到登入鑰匙圈（`workspace.rs:284` 的註解說量過）。所以原本寫「換 `HOME` 完全擋不到鑰匙圈」太絕對；但 aibd 自己直接呼叫系統的那條沒有人量過，**收據還是照安全席說的寫「鑰匙圈擋不到」**。

### launchctl：有一支真的會放工作進去

| 哪裡 | 做什麼 | 會不會改 |
|---|---|---|
| **`crates/aibd/src/agy_box.rs:499`**（`the_hands_hold`） | 先在沙盒**外面**真的跑 `launchctl submit -l aibd.agyhands.probe -- /usr/bin/true`，再 `launchctl remove`，證明檢查有效；再確認沙盒裡做不到 | **會，短暫**：放一個跑 `true` 的小工作，馬上移除。中途被停掉可能留下 |
| `crates/aibd/tests/install_cli.rs:104`、`:116`、`:314`、`:337`、`:363`、`:371` | 真的 aibd 跑 `status`、`uninstall --yes`，服務名是 `app.ez2.aibd.test-<行程號>`（第 24 行），資料夾是暫存的 | 只查；那個名字沒載入過，不會停到真的 aibd |
| `crates/aibd/src/install.rs:2955` | 只算出使用者編號 | 不會 |

其他 `launchctl` 的測試都是假的替身（`install.rs`、`launch_agents.rs`、`ctl.rs:6181`、`wake.rs:118`）。aibd 開起來會自己整理工作的那段，只有 launchd 用 `app.ez2.aibd` 開的才會動（`platform/macos_consent.rs:15`、`:55`），測試開的不會。

### 已裝的 aib、正在跑的 aibd

- 測試開的 aibd 都用暫存資料夾、臨時連接埠（`tests/support/seat_input_harness.rs:246`，`127.0.0.1:0`），沒看到連去 47770 的。
- **`seat_input_harness.rs:39`：如果 `HOME` 裡已經有 Claude 和 Codex 的登入檔，它就直接用那個 `HOME`。** 用真的家目錄跑整包，測試的席位就會在真的家目錄底下。所以乾淨的 `HOME` 是一定要的，不是保險。
- 停程式的測試只停自己開的（`aib-lease/tests/run.rs` 這個提交已加 `--`）。
- `aib-forkcount` 的測試只看行程，不改。
- 螢幕錄影設定那支（`tests/screen_capture.rs:23`）自己設了擋，不會開系統設定。
- 查法是找字再逐處讀，**不是跑起來看**，可能漏掉間接的。

**建議：一支都不排除。** 好處是沙盒那支（`the_hands_hold`）有真 Mac 的結果；缺點是會短暫放一個 launchd 小工作，所以跑前跑後各查一次有沒有留下。真的要排除就加 `--skip the_hands_hold`，並在 D 寫「Agy 沙盒的手在這個提交上沒驗過」。不需要先備份鑰匙圈。

### 還要準備的

- **`/opt/homebrew/bin/bash` 要在**，不然 `consent_run.rs:1451` 那支一定紅（CI 也是先裝，`aibd.yml:285` 起）。沒有就先問 Andy 要不要裝，不自己裝；不裝就記環境問題。
- **在那台的「終端機」視窗裡開，不要經 ssh 或背景排程**：`drive_wake.rs:674` 在背景層級一定紅；`launchctl submit` 和螢幕權限也要桌面登入。先看 `ps -o pri= -p $$`，要大於 4。
- `forkcount` 的兩支校準（`calibrate_single_is_exact`、`calibrate_grandchild_follows_the_tree`）GitHub 的 Mac 會跳過，**自己的 Mac 要跑**，不要照抄 CI 的 `--skip`。
- `node` 要在，頁面測試用得到。

## 3. B0、B1 建議改成這樣

**實際給的是 `tools/aib27-suite.sh`（提交 `4ec65e1`）和 `tools/aib27-release.sh`（提交 `3052828`），以那兩個檔為準。** 下面是寫它們之前的草稿，只留著看為什麼。原始碼在 `~/aib27-suite-68167a1f/src`。

~~~bash
# 0. 點名剛做過(2 分鐘內)、沒有刀或測試在跑、租約用真的 HOME 拿好,才往下
F=68167a1f2823292ea7acaaa8d7278bca0df49e15
set -u; REAL=$HOME; W="$REAL/aib27-suite-68167a1f"; mkdir "$W" || exit 1          # 已存在就停
T=$(cd "$(mktemp -d)" && pwd -P); echo "乾淨家目錄 $T" | tee "$W/where.txt"
ps -o pri= -p $$                                                        # 要大於 4
[ -x /opt/homebrew/bin/bash ] || echo "少 Homebrew bash,會有一支紅在環境"
env | cut -d= -f1 | grep -E '^(EZ2_|AIBD?_|CODEX_HOME|COPILOT_HOME|CLAUDE_CONFIG_DIR|GH_TOKEN|XDG_|TZ$)' | tee "$W/env.txt"   # 要空的
iso() { env -u EZ2_AIB_HOME -u EZ2_AIB_STATE_ROOT -u AIBD_DATA_DIR -u AIBD_BIND -u AIBD_SESSION_POLICY \
  -u AIBD_PREVIEW -u CODEX_HOME -u COPILOT_HOME -u CLAUDE_CONFIG_DIR -u GH_TOKEN -u TZ \
  -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS -u RUSTC_WRAPPER \
  HOME="$T" USERPROFILE="$T" CARGO_HOME="${CARGO_HOME:-$REAL/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$REAL/.rustup}" \
  RUSTFLAGS="-D warnings" CARGO_TARGET_DIR="$W/target" "$@"; }

# 1. 原始碼放新夾,不動那台原有的倉
git clone -q --branch claude/relay-auto-continue-1222-final https://github.com/ez2app/ez2-aib.git "$W/src"
cd "$W/src" && git checkout -q --detach "$F" && [ "$(git rev-parse HEAD)" = "$F" ] && [ -z "$(git status --porcelain)" ] || exit 1

# 2. 跑前記一次(home-watch 在 ez2-timesave-four 的 design/,只讀)
look() { n=0; for d in "$REAL/.ez2-aib" "$REAL/Library/Application Support/app.Ez2.AIB" "$REAL/Library/LaunchAgents" \
  "$REAL/.claude" "$REAL/.codex" "$REAL/.copilot" "$REAL/.gemini" "$REAL/.grok"; do n=$((n+1))
  if [ -d "$d" ]; then python3 -I "$W/home-watch.py" snap "$d" "$W/$1-$n.json"; else echo "沒有 $n" > "$W/$1-$n.none"; fi; done
  launchctl list | grep -c aibd.agyhands.probe > "$W/$1-probe.txt"; }
look before

# 3. 跑
iso cargo clippy --workspace --all-targets --locked -- -D warnings            2>&1 | tee "$W/clippy.log"
iso cargo test --workspace --locked --no-fail-fast                             2>&1 | tee "$W/test.log"
iso cargo test -p aibd --locked --no-default-features --test static_files      2>&1 | tee "$W/test-noweb.log"

# 4. 跑後比,兩邊都要一樣;probe 前後都要是 0
look after
for n in 1 2 3 4 5 6 7 8; do [ -e "$W/before-$n.json" ] && python3 -I "$W/home-watch.py" diff "$W/before-$n.json" "$W/after-$n.json"; done | tee "$W/diff.txt"
cat "$W/before-probe.txt" "$W/after-probe.txt"
find "$T" -name book.json                                                      # 要什麼都不印
~~~

- `diff.txt` 會印檔名。檔名可能帶帳號代號，**留在那台和專案資料夾，不進公開倉**；收據放把數、檔名清單的雜湊和結論。
- **那台如果開著 aib，它自己會一直寫，比不出來。** 照實寫「比不出來」，不能寫「沒動到」；最好挑沒開 aib 的那台。不要替 Andy 關。
- 草稿 B1 第 3 點「有一個檔變了就停」太硬：租約檔本來就會變。改成：租約檔以外有變就停，先查是誰寫的。
- 上面這段**沒在 Mac 上跑過**，第一次要逐行看。
- 跑完清：`$W` 和 `$T` 是這輪自己建的，收據收回後才清；測試還會在暫存夾留下 `aibd-harness-home*`（`seat_input_harness.rs:44`），只清這次跑出來的。

## 4. B4 退回演練：怎麼做才不動到那台真的 aib

| 做法 | 優點 | 缺點 |
|---|---|---|
| **甲（建議）：手動開 aibd**，`HOME`、`AIBD_DATA_DIR` 指到乾淨夾，`AIBD_BIND` 用另一個埠，不經 launchd；換版單和退回單的 launchd 步驟在單殼裡走 | 不碰那台真的 aib；25 換 27、27 退 25 的資料相容性是真的試 | launchd 那段只在單殼裡走過，不是真的 |
| 乙：在一台**沒裝 aib** 的測試 Mac 上，照單子完整走 launchd | 最像真的 | 會在那台的帳號裡裝上 aib，跑完要拆；要先問 Andy |
| 丙：在有裝 aib 的測試 Mac 上，先整夾備份再走 | 最快 | 會停掉那台正在用的 aib，出錯就動到真資料。不建議 |

演練要多加這幾步（帳號登入接力 00:18 讀程式得出，沒實際試，所以要在這裡試到）：

1. 25 上放兩個假帳號，一席用第二個帳號，記下來。
2. 換 27、接力外掛關著 → 開那一席 → **看它真的被改回主帳號**，對話還在。
3. 退回 25 → 看登入還在、帳號都在、那一席**仍然是主帳號**（不會自己變回第二個）。
4. 用備份把帳號資料夾放回去 → 那一席回到第二個帳號。**這才證明備份有用。**
5. 退回前先停用 Key 或關接力外掛，看 25 沒有自己拿沒設上限的 Key。

## 5. A、C、D、E 漏了什麼

**A（換版前）**

- A1 改成已答：貼 00:13、00:17 兩句原話和時間，寫「維護者這次的例外，安全席不同意；只限 68167a1f、他自己的 Mac」。
- A2 的 Windows 還沒跑，Andy 也**還沒說可以先換**。要就等結果，要就另外問他一次。
- A7 除了 `book.json`，加「各席現在用哪個帳號」抄一份。
- A9 加：或直接關接力外掛。
- 新增：備份**兩個**資料夾（第 1 節第 1 點），附雜湊，備份完讀回比一次。
- 新增：**主帳號額度夠不夠。** 步驟檔 §10 寫主帳號 12/25 20:00 前是滿的。外掛關著換上 27，用第二個帳號的席下次開就回主帳號，會停住。換版前要讓 Andy 知道哪幾席會這樣，由他決定。
- 新增：安全審查讀過換版單和退回腳本；真帳號在預覽送一句。
- 新增：換版當下的點名，沒有刀在跑。

**C（退回 25）**

- 加：退回不掉登入；25 讀得懂帳號簿，只丟兩個新欄位（和 C3 一致，A6 可以寫「讀程式的結論一致，等 B4 試」）。
- 加：被改回主帳號的席，**退回也不會變回來**，要靠備份或自己再選。
- 第 6 點加「或關接力外掛」。

**D（沒驗過）**

- 刪「抽 30 把真跑」和「第二席獨立性」：現在是全跑，用不到。
- 改「15 把 `../` 一直 NOT-RUN」：走我們的刀引擎跑得到，已在批裡。
- 加：`work_folder.rs` 的 `apart()` 這版改了（Grok、Copilot 的沙盒靠它擋家目錄），安全席讀起來是改嚴，**但刀還沒跑**。
- 加：launchd 那段如果只走單殼（第 4 節甲）。
- 加：這版沒有刀的換版憑證，19,359 把換版後在三台 Mac 背景跑，估 35 到 51 小時。

**E（換版後實測）**：安全席要的 11 項，草稿只有第 1 項。接力外掛換版後是關著的，**第 2 到 11 項在 Andy 的 Mac 上當下做不了**。

| # | 要試的 | 草稿有嗎 | 在哪試（建議） |
|---|---|---|---|
| 1 | 開席送一句、送一個斜線指令 | 有（E3、E4） | Andy 的 Mac |
| 2 | 額滿自動換號 | 沒有 | 測試 Mac，假 AI |
| 3 | 付款被拒、登入失效自動換號 | 沒有 | 測試 Mac，假 AI |
| 4 | 按「現在就換」 | 沒有 | 測試 Mac，假 AI |
| 5 | 停用帳號後接續 | 沒有 | 測試 Mac，假 AI |
| 6 | 接力開著時，頁面自己送的自動停（帶 auto）被拒；人按的停仍然有效 | 沒有 | 測試 Mac，假 AI |
| 7 | 釘選到一半關掉頁面，仍做完 | 沒有 | 測試 Mac，假 AI |
| 8 | Codex 額滿先倒數，按「這次不換」真的不換 | 沒有 | 測試 Mac，假 AI |
| 9 | 換號途中本人停席，不會自己再開起來 | 沒有 | 測試 Mac，假 AI |
| 10 | 工具在錯誤輸出印 429 且那輪失敗：不換號，續接那句只打一次 | 沒有 | 測試 Mac，假 AI |
| 11 | 錯誤輸出印出品牌自己的額滿字且那輪失敗：先倒數，「這次不換」有效 | 沒有 | 測試 Mac，假 AI |

- 每項都看字送到對的席、只送一次。
- **建議 2 到 11 在換版前就做**，和 B4 同一台、用假 AI，不花額度。好處是他開外掛前就知道會不會送錯；缺點是換版多等這一段。真帳號再試一次，等他自己開外掛時做。

## 6. 用哪一台跑整包測試

**建議第一台（Mac-1）**，點名乾淨就用它。

- 優點：照 Andy 排的順序；整包、clippy、Release 編譯都在同一台，四處雜湊好對；第二、三台留著做退回演練和換版後的刀。
- 缺點：一台做，三件要排隊；它不乾淨就要改第二台重新點名。
- 第一台開著 aib 而第二台沒開，**改用第二台**：跑前跑後才比得出來。
- 第四台不用（安全席不准）；Andy 自己的 Mac 不能編（R36）。

誰跑、什麼時候跑，等點名結果和 Andy。

## 7. 沒查的

- 沒在 Mac 上跑過任何一行；要多久沒量過。
- 測試再去叫 `git`、`ssh`、`node` 做什麼，沒有逐支追。
- 步驟檔裡「待帳號登入接力補」的部分，等他們的實測清單。
