# 接手總覽:AGY 席修復 + seat-9axxx 發版線 + 省時四外掛(2026-12-19 23:45,r1)

> 給下一個 AI。唯讀整理,寫這份的席沒有改任何產品檔、DB、VIEW 檔。
> 數字都是我當場讀檔/查到的;「沒驗」「沒讀」處照實寫。快速路徑:先讀 §0,再照 §7 的順序讀檔。

## 0. 三分鐘版
1. **seat-11xxx(AGY work 席)停著**:Andy 三次對 agy 切 dgrs,後端先停席再發現 agy 接不回,席被留在停止。agy 只支援 safe/work。恢復法 = 在視窗按「開啟本席」(不要再切完全權限),重開是新對話,要叫它重讀 `_handover/00-START-HERE.md` 並看 `git log`。
2. **模型下拉顯示「找不到」**:`r40-model.js` 的 `mRows()` 在 `models_of` 回 `account` 非空但 `models: []` 時丟掉 base 的 23 筆。修補已寫好(diff + 測試),未進正式畫面。
3. **算力來源「—」/卡住**:seat-11xxx 沒吃到新登入——`agy_work.rs` 只複製 `antigravity-oauth-token` 檔,不認 `-unified` 檔名和 macOS Keychain;沙盒裡還是 Ez2LIFE 舊帳號(額度已滿)。第二組帳號(agy:d5bbd6a85393 / LFU0327-月)其實已登入。已在獨立分支修好,commit `a15452503171bfffb125a5f8232e258f753b2cad`(基底 `cc0338295e`,6 files +228/-55),**尚未 push、尚未 CI、尚未換版**。
4. **seat-9axxx 發版線**:preview.25(r47a,頭 `cc0338295`)背景跑刀中。Claude 席多半撞週上限(12/25 20:00 重置),seat-9axxx 已停席。**進度頁停在 23:11,沒人更新。**
5. **macbook-a seg-22-page 有 2 把沒咬到**(不是頁面寫的 1 把),要報真人、這一輪不能當換版憑證。
6. **省時四外掛**:四個外掛的規則、Rust 排程、設計稿都已讀(整體了解度約 90%);引擎 `knife-fleet` 只在工具分支 `743dd662f2`,本機沒有原始碼。

## 1. 紅線(接手前必守;摘自 GUIDE 與 skill)
- 不自動開付費加購額度;撞上限一律停下回報。
- 不用「轉述」代替真人同意(刪除、花錢、對外、指紋、換版、push 都要真人本人)。
- R28:程式/commit/公開文件不寫真實主機名、IP、人名、帳號。
- 本機(Andy 的 Mac)不跑 cargo、不開 headless Chrome;編譯與測試在測試機/CI。兩審(安全席 seat-afxxx + 驗收席 seat-aexxx)未過不寫正式碼、不合併。
- 不假報驗證;沒跑就寫「未跑」。不改 `aibd.sqlite` / `messages.sqlite` / `book.json`,不動他席程序。
- 新檔名帶日期與 `-rN`,不覆寫舊版。
- 不碰 macOS Keychain 的 secret 內容;比對帳號只用 hash。
- 不要重啟本機或換版:本機有 3 條背景 SSH 跑刀(mac-mini-a、mac-mini-b、macbook-a)正在跑 r47a,會被中斷。

## 2. AGY 席 seat-11xxx / 帳號 / 模型 — 事實與修補

### 事實(唯讀查得)
| 項目 | 內容 |
|---|---|
| 席 | `seat_11af2a994e38e74e`;agy、work、pinned 模型 `gemini-4-neon-high`(`model_pinned:1`);工作夾分支 `bot/page-seat-11xxx-1219` |
| 停席原因 | 22:43:53 / 22:44:06 / 22:44:14 三次 `seat.perm.switch` work→dgrs:`restarting → failed`,`why: provider_cannot_resume`,`rolled_back:true`,席留在停止 |
| 模型清單 | aibd 20:27:12 曾從 `agy models` 取得 23 個;`models-seen.json` 無 agy 欄位 → 後端回 `not_listed`(account 非 null、models 空)→ 前端丟掉 base → 「找不到」 |
| 算力來源「—」 | `r40-src.js` 只認 `acct_list.seat_running`;席停了 → `info()` 為 null → 停用的「—」 |
| 憑證 | 終端機 agy 1.5.30 把登入存在 Keychain(service=gemini, acct=antigravity-unified);AIB 內 agy 1.5.29 沙盒跑 `--gemini-dir .../agy-accounts/seat_11af...`,舊 `agy_work.rs:163-180` 只複製 `~/.gemini/antigravity-cli/antigravity-oauth-token` |
| 帳號 hash | seat 的 token = `agy-accounts/Ez2LIFE/` 舊帳號(865726cb4d,額度已滿 ~22h34m 後重置);新帳號 LFU0327-月 hash 64a68d81e0 |
| 假綠燈 | agy 把額度警告當一般回覆回 `is_error:false, subtype:"success"`,AIB 標「這一回合做完」 |

### 修補(分支 `fix/agy-relay-quota-and-models-1219`,commit `a15452503171bfffb125a5f8232e258f753b2cad`)
1. 認得 `antigravity-oauth-token-unified`:`account_relay.rs`(`AGY_LOGIN_FILES`、`agy_login_file_in()`、`usable()`)、`workspace.rs`(`agy_logged_in()` + Keychain 只查屬性不讀 secret)、`account_usage.rs`(`read_agy_profile()`)、`agy_acp.rs`(`secure_oauth_token_file()` 拒 symlink/空檔、chmod 0600)、`agy_work.rs`(`copy_oauth_if_present()`,並清掉沙盒內另一種舊檔名)。
2. 認得 ACP 額度錯誤以觸發多帳號續接:`account_relay.rs`(`is_rate_limit_line` 補 "quota reached"、`reset_from_text` 接 `agy_wire::resets_in`);`agy_work.rs` 新增 `is_acp_quota_reply()`(≤512 bytes 且開頭錨定),撞額度時 `saw_rate_limit()`、發 `rate_limit_event`、result 標 `is_error:true, why:"provider_quota"`。
3. `apps/web/dist/r40/r40-model.js`:`mRows()` 在 rows 為空時退回 `MODELS[b]`。
- 已跑:rustfmt(5 支 Rust)、`node --check`、`ws-static.test.cjs`(10,136 項全過)、`TEST-r40-model-mrows`(修前 2 FAIL、修後 5/5 PASS)、R28 新增行掃描 0。
- **未跑**:cargo build/test(要在測試機/CI)、瀏覽器實拍、換版。Windows:Keychain 部分 `not_yet_windows_verified`。
- **還沒做**:`ORDER-perm-switch-brands-seat-9axxx-1219-r1.md`(`perm_switch.rs` + `r40-perm.js`:在要指紋/停席**之前**就擋 agy/codex/grok/copilot 切 dgrs;rolled_back 時用四語白話說明「沒換成、請按開啟本席」)——計畫是第 2 顆 commit,尚未寫。
- 下一步順序(已提給 Andy,**未獲選擇**):①寫第 2 顆 commit → ②**未經 Andy 明確同意不 push**,同意後開 Draft PR 跑 CI(macOS+Windows)→ ③兩審 + 簽核換版單(碰登入/憑證 = R17)→ ④換版後驗收三件事(seat-11xxx 下拉出現 23 模型;撞額度不再亮假綠燈且自動續接 LFU0327-月;權限頁不再讓 agy 按指紋切 dgrs)→ ⑤叫 seat-11xxx 重讀 `_handover` 繼續 BOT 外掛頁面。
- 臨時辦法(不用換版):在 AIB 按「開啟本席」;帳號在「AI 登入」確認用 LFU0327-月。

## 3. seat-9axxx 發版線現況(截至 23:44)
- 目標:preview.25 / r47a,頭 `cc0338295e877f7b02f47a3968b719018da5bc80`。進度卡:前 4 步完成(合成、兩席看差異、整包 568 組全過 22:17、頁面測試 10,136 全過);進行中 3 步(內建預覽已上待 Andy 看、跑刀、退回演練/換版單兩審);未到 2 步(Andy 按指紋換版、換版後驗證)。
- 席(查自 `aibd.sqlite`,23:2x):seat-9axxx 統籌已停席+撞週上限;seat-00xxx、seat-18xxx、seat-b5xxx、seat-39xxx、seat-aexxx 在線但撞週上限(Dec 25 8pm 重置);seat-afxxx、seat-a7xxx 未見上限。其他:b3b05(AGY safe,22:48 被 tool_not_allowed 擋)、seat-11xxx(停)。
- **跑刀(23:44 親查 `RCPT-r47a-knives-cc0338295-seat-00xxx-1219/`)**
  | 主機 | 狀態 |
  |---|---|
  | mac-mini-a | seg-01-first 全咬 223/223(43 分);seg-03-first 23:05 起跑中 |
  | mac-mini-b | seg-02-first 22:19 起,ssh 還在,尚無 MERGE(~85 分,正常與否未判) |
  | macbook-a | seg-22-page:976 把,BIT=974,**SURVIVED=1(`k68ed35bfee6b1b44`,`knives-dev-flow-tree-seat-9axxx.sh:396`)+ NOT-FALLEN=1(`ke51eaf7d469ec9a9`,同檔 :413)**;seg-23-page:976/976 全咬;seg-24/25 於 23:37 開跑 |
  | windows-a | 待命(**更正**:94 把頁面刀「結束碼都紅了,原因還沒核」,不能說全咬,見 LESSON-windows-host-knives r2;Rust 刀 57 把裡 50 咬、6 把在 Windows 是 0 支測試、1 把編不過) |
  | windows / ben | 離線 |
  另:`HELD-linux-only-13.txt` 扣留 13 把(進度檔備註共 17 把只能 Linux)。總進度約 1,551/8,551(23:11 值,現在更多)。
- **待辦(需人決定)**:①那 2 把沒咬到的刀要「當天報真人」並請 seat-afxxx/seat-aexxx 判,有非 BIT 的一輪不當換版憑證;②`VIEW-release-progress-seat-9axxx.js`、`VIEW-hosts-live-seat-9axxx.js` 停在 23:11(seat-9axxx 停席),要不要更新由 Andy/統籌決定;③各席要用 `pending/TSEV-<席>-<月日>-<時分秒>.json` 事件檔回報(skill 2d)。

## 4. 省時四外掛 — 我讀懂的核心
固定順序:**步0 主機點名 → ①預檢分級 → ②快掃除雷 → ③影子續跑 + ④多機智配 → 收據/結果頁**。
- **①預檢分級**:輸入五樣(base/head、diff 名單、兩頭刀計畫、各台帳本、永遠重清單),缺一樣全跑。N1–N7 第一個「是」定案(新/字改→先跑;產品檔改;測試原始檔改;沒咬過或上次非 BIT;永遠重清單;`knife-affected` 非跑不可;上次被擱置又碰到)。核對:先跑+不跑+早先跑過=全部;另一席重算;從「不跑」堆抽 30 把真跑,1 把沒咬到整堆改先跑。目前 AI 照技能手做,無 Rust;換版憑證輪「因分級不用跑」預設 0(要 Andy 該次明確話 + 安全席該次條件)。
- **②快掃除雷**:`knife-anchors` → `knife-precheck --base --head`(用完即丟工作樹+獨立編譯夾)→ `knife-names`,加手做補洞(磁碟、git≥2.40、時區矩陣、寫死日期、頁面刀抽樣、整合頭祖先核對)。
- **③影子續跑**:`knife-fleet run ... --continue <帳本 sha256>`;只認同樹、同台、14 天內(跨頭沿用預設不算憑證);停止時間落在某把刀開始/結束之間 = 待重跑。
- **④多機智配**:租約(`aib-lease`)、點名(`aib-lease-hosts hosts`)、依帳本實測秒數分台(印象估時曾差一個數量級:估 20–30 分、實際 152 秒)。`knife-fleet queue` 與 `--reuse-page` 先禁用。
- **五條鐵律**:範圍從 git 算;「沒跑成」嚴格定義(帳本非 BIT 全算);判不了往重走;公開版一把不能少、改到引擎/規則/收據/換版腳本/沙盒/送字路徑=完整輪;成效四分類不相加(省下/擋下/早知道/省下未量)。
- **Rust 門檻**:同一種連續 3 次、與另一席重算一致、0 出錯;會讓刀少跑的另要兩審+Andy 點頭+回放≥10 個真沒咬到案例。
- **現況缺口**:③④引擎只在工具分支 `743dd662f2`(r46 頭 `04311eb392` 沒有);①無程式;結果頁資料靠統籌暫時腳本。
- **快速放行(fastlane)**:還沒生效,本機換版保命清單未過安全席前照舊全做;輕/中/重三級;`.js` 准入清單目前為空(所有 .js 照重)。
- **成績單重用(DESIGN-knife-record-reuse r7)**:先擱著,不寫 Rust(r45→r46 試算只淨省約 5%/3.4 台小時);重開條件=連兩版淨省 ≥10 台小時。
- **空檔補跑(DESIGN-rollcall-idlefill r8)**:timers 定時問(30 分、連 3 次忙→2 小時);關閉/無刀=0 連線;電池/低耗電/過熱不跑;對外主機不在範圍;Windows 先證六件事。
- **下一輪五件(PLAN-next5 r2)**:①慢刀縮範圍(seat-39xxx)→②跑刀由主機自己顧(seat-18xxx)→③抽查刀穩不穩(seat-aexxx)→④沒改動先集中跑(seat-00xxx)→⑤同檔多刀編成一支用開關(seat-00xxx,Andy 決定是否採用)。
- **遇事不決(COUNCIL-timesave-retro)**:S1 審查有未結意見不開整輪刀;R3 只有種子列不算咬;R2 缺工具回綠;R4 記紅在哪條;R5 刀號只抓漏不准用來少跑;R16 開跑前放已知該咬/該綠各 1 把;R17 已否決。
- 永遠重清單(LIST-always-heavy r2,草稿):core 63 檔/915 把(每次都跑)+ when_touched 265 檔/5,274 把。

## 5. 還沒讀 / 沒驗(誠實清單)
- `knife-fleet` 引擎原始碼(不在本機)、`resume.rs`;`aib-knife` 的 `names.rs`/`anchor.rs` 只讀開頭;`aib-lease` 只讀函式表。
- `release.md`、`suite-env.md`、`page-events.md` 後半、DESIGN-timesave-page / pv22 中段、OPT r1~r9 都沒逐字讀。
- 沒實際跑過任何 `aib-xtask`/`knife-*` 指令;所有數字來自檔案與帳本。
- Windows 全部 `not_yet_windows_verified`。
- `~/.agents/skills`、`~/.claude/skills` **沒有**安裝 timesave/knife skill,正本都在 `~/.ez2-aib/pending/`。
- mac-mini-b seg-02 跑 85+ 分是否正常:未判。

## 6. 相關檔案(絕對路徑;`P=~/.ez2-aib/pending`)

### 接手/交接 SOP
- `$P/GUIDE-seat-takeover-agy-1219-r1.md`(冷/熱接手、_handover 7 區塊、AGY 品牌限制、紅線;小錯:L58「第五節」應為「第四節」;含真實席位 ID 與 R28 不一致)
- `$P/ORDER-bot-page-seat-11xxx-seat-9axxx-1219-r1.md`、`$P/ORDER-perm-switch-brands-seat-9axxx-1219-r1.md`

### AGY 修復
- `$P/PATCH-agy-relay-quota-and-models-1219-r1.patch`、`$P/BUNDLE-agy-relay-quota-and-models-1219-r1.bundle`
- `$P/HANDOFF-agy-relay-quota-and-models-1219-r1.md`
- `$P/SUMMARY-agy-seat-11xxx-fix-progress-1219-r1.md`
- `$P/PATCH-r40-model-empty-account-list-1219-r1.diff`、`$P/NOTE-r40-model-empty-account-list-1219-r1.md`、`$P/TEST-r40-model-mrows-1219-r1.cjs`
- 程式(seat-11xxx 工作夾):`~/Library/Application Support/app.Ez2.AIB/seat-work/seat_11af2a994e38e74e/` 下 `crates/aibd/src/{agy_work,account_relay,workspace,account_usage,agy_acp,agy_models,model_seen}.rs`、`apps/web/dist/r40/{r40-model,r40-src,shell}.js`
- 狀態 DB(唯讀):`~/Library/Application Support/app.Ez2.AIB/aibd.sqlite`、`models-seen.json`

### 發版/進度
- `$P/VIEW-timesave-gems4-seat-9axxx-1219-r31.html`(外殼)、`$P/VIEW-release-progress-seat-9axxx.js`、`$P/VIEW-hosts-live-seat-9axxx.js`(兩支停在 23:11)
- `$P/TODO-r47-seat-9axxx-1219.md`
- 跑刀收據夾:`$P/RCPT-r47a-knives-cc0338295-seat-00xxx-1219/`(`seg-NN-*/MERGE.md`、`HELD-linux-only-13.txt`、`PRECHECK-macbook-a.txt`)

### 省時四外掛(正本)
- `$P/SKILL-timesave-four-r31-seat-9axxx-1219.md`(總綱,剛過 seat-afxxx 審)
- `$P/SKILL-ez2-timesave-four-seat-9axxx-1219-r30/ref/`:`details.md`、`fastlane.md`、`commands.md`、`release.md`、`suite-env.md`、`page-events.md`、`records.md`、`cases.md`
- `$P/COUNCIL-timesave-retro-seat-9axxx-1219-r1.md`(19 條遇事不決)
- 計畫:`$P/PLAN-rust-timesave-four-seat-9axxx-1219-r4-draft.md`、`$P/PLAN-timesave-next5-seat-9axxx-1219-r2.md`(及無版號版)
- 優化稿:`$P/OPT-timesave-four-seat-9axxx-1219-r10.md`(r1~r9 同目錄)
- 設計:`$P/DESIGN-knife-record-reuse-seat-9axxx-1219-r7.md`、`$P/DESIGN-rollcall-idlefill-seat-9axxx-1219-r8.md`、`$P/DESIGN-timesave-page-seat-18xxx-1218.md`、`$P/DESIGN-pv22-timesave-takeover-seat-00xxx-1215.md`
- 清單/工具:`$P/LIST-always-heavy-seat-afxxx-1219-r2.json`、`$P/TOOL-knife-estimate-seat-9axxx-1219-r2.cjs`、`$P/LIST-r46-slow-unscoped-seat-9axxx-1219.json`、`$P/LIST-idle-catchup-seat-18xxx-1219-r2/`
- Rust 程式(seat-11xxx 工作夾內):`crates/aib-knife/src/`(spec/names/anchor/outcome/runner/read_sh…)、`crates/aib-lease/src/`(hosts/run/classify/sampler…)、`xtask/src/knife_affected.rs`

## 7. 建議讀檔順序(新 AI)
1. 本檔 §0–§3 →
2. 要接 AGY 修復:`HANDOFF-agy-relay-quota-and-models-1219-r1.md` → `SUMMARY-agy-seat-11xxx-fix-progress-1219-r1.md` → `ORDER-perm-switch-brands-seat-9axxx-1219-r1.md` →
3. 要接發版跑刀:`TODO-r47-seat-9axxx-1219.md` → `RCPT-.../seg-*/MERGE.md` → `SKILL-timesave-four-r31-seat-9axxx-1219.md` →
4. 要做省時外掛開發:`PLAN-rust-timesave-four-...r4-draft.md` → `PLAN-timesave-next5-...r2.md` → `OPT-...r10.md` → ref/details.md。
- 開工先用 `aib` 唯讀確認:`date`、各席是否在線、有沒有撞上限;先回 5 行覆誦再動手。

## 8. 開放決定(Andy 尚未回答)
1. 先寫第 2 顆 commit(perm-switch)還是直接 push 開 Draft PR 跑 CI?(**push 必須 Andy 明確同意**)
2. 那 2 把沒咬到的刀要不要寫回報單送 seat-afxxx/seat-aexxx/seat-a7xxx?
3. 要不要更新 VIEW-release-progress / hosts-live 頁面?
4. mac-mini-b seg-02 是否要唯讀深查?


---

# 補遺 A(23:55 補讀後):每項附「我的了解度 %」
> % = 我對該項「內容正確且夠接手」的把握,不是工作完成度。依據欄寫我真的讀/查到什麼;沒讀的直接扣分。
> 本輪新驗證:bundle `list-heads` 的 HEAD = `a15452503171bfffb125a5f8232e258f753b2cad`(與文件所寫相同);所有 pending 檔案確實存在。**但我沒在本輪重跑任何測試或 cargo。**

## A1. AGY / seat-11xxx 修復
| 項目 | 了解度 | 依據與缺口 |
|---|---|---|
| seat-11xxx 停席原因(agy 不支援 dgrs,先停席再回滾) | **95%** | `ORDER-perm-switch-brands` 讀全文:pipe.rs `pipe_modes`、`perm_switch.rs act` 沒先查品牌、`revive::restart_held` 回 `provider_cannot_resume`、`r40-perm.js swRes` 不看 `rolled_back` 一律寫「已改成新的權限」。**推論未實測**:agy safe→work 也會同樣失敗;grok、copilot 同類請一併查 |
| 模型下拉「找不到」成因與修補 | **90%** | 前次對話與 diff/測試皆在;本輪沒重跑測試 |
| 憑證/帳號不同步(`-unified`、Keychain) | **85%** | 來自對話中的查證與 HANDOFF;本輪沒重比 hash,也沒重讀 `agy_work.rs` 修後版 |
| 額度訊息被標成功(假綠燈)修法 | **85%** | HANDOFF 內容完整;`is_acp_quota_reply()` 的邊界(≤512 bytes、開頭錨定)沒自己讀程式 |
| 修補 commit 狀態(未 push / 未 CI / 未換版) | **90%** | bundle 與 patch 存在、HEAD 正確;「未 push」依對話,本輪未查遠端 |
| seat-11xxx BOT 外掛頁面開工單 | **90%** | 本輪讀全文:分支 `bot/page-seat-11xxx-1219`、起點 `984cbbbe6f`;**只准改** `r40-bot.js`/`r40-bot.css`/`shell.html` 兩行/`apps/web/test/` 一支新測試;`crates/` 是 seat-39xxx 的;草圖第二步(選舊對話)這版不做;精靈=選哪一家→說明→開;每次 `save` 前跑 `node apps/web/test/ws-static.test.cjs` 全綠 |
| `_handover/` 目前是否真的在 seat-11xxx 夾裡 | **40%** | 開工單說有,我沒進 seat-11xxx 工作夾查(紅線:不動它) |
| 帳號誤判「到上限」舊 bug(BUG-relay-false-full) | **70%** | 本輪讀了大半:seat-aexxx 16:32 起每 30 秒 `the seat waits … all_full`;外掛關著時真人 pin 也不生效;全滿時要有「照你選的試一次」鈕;「繼續」重複 31 次要上限;`ez2-aibd.log` 已 1.37 GB 無輪替。中段被截斷沒讀到 |

## A2. seat-9axxx 發版線
| 項目 | 了解度 | 依據與缺口 |
|---|---|---|
| r47a / r47b 拆版 | **90%** | `TODO-r47` 讀全文:**r47a = preview.25** = 全不設限、提權、問題按鈕、完全權限開席、權限頁、資料夾補核、睡醒先鎖、省電、慢刀縮範圍、文件;**r47b = preview.26** = 帳號件(seat-afxxx 4M7L、seat-aexxx 2M5L)、選瀏覽器打開 r4、全不設限「永久」選項。r48 = 主機卡三頁、「本人卡」改名「主機授權卡」、可點清單 |
| 跑刀現況(各主機、2 把沒咬到) | **85%** | 23:44 親查 MERGE.md/ledger;mac-mini-b seg-02 是否卡住 **未判(30%)**;windows-a/windows/ben 狀態來自 23:11 舊檔 |
| 各席在線/撞上限 | **70%** | 來自 23:2x 的 `aibd.sqlite` 查詢(前次對話);現在可能已變,需重查 |
| 兩把沒咬到的刀原因 | **25%** | 只知道刀 id 與位置(`knives-dev-flow-tree-seat-9axxx.sh:396/413`),沒讀刀檔也沒看紅在哪一條 |
| 換版步驟(指紋、換版後驗證) | **65%** | 知道:換版前要叫各席停好才請真人按指紋(skill r31 第 10 點);Andy 按指紋、統籌親口說「可以」才算;進度卡不是「可以按了」的訊號。**換版腳本與簽核單本身沒讀** |
| 簽核與兩審規則(seat-afxxx 安全席 + seat-aexxx 驗收席) | **85%** | 多處交叉出現,一致 |
| 席之間私訊額滿(429)不代轉 | **90%** | TODO 反覆寫明:撞 `talk_round_limit` 時由真人在該席對話打「繼續」 |

## A3. 省時四外掛(逐項)
| 項目 | 了解度 | 依據與缺口 |
|---|---|---|
| 總綱 skill r31 與 r30 差異 | **85%** | 本輪 diff:r31 新增 R46–R51 ——「沒跑成」加入「只有種子列/缺工具跳過卻回綠」、紅錯條另記、例外名單一列一把且安全類不准列(R48)、刀號對總數只查漏**不准決定不跑誰**(R47)、整輪前審查意見要全結清(12-19 有 30 把因此作廢)、每台先放一把已知會咬+一把已知該綠、派出事 5 分鐘沒回由派工席唯讀查看(R51)、換版前先停各席再按指紋 |
| ① 預檢分級 | **85%** | 規則、五輸入、N1–N7、核對、紀錄欄位、永遠重清單全讀;`knife-affected` 原始碼讀了說明與 FIXED/EXTRA_INPUTS,`skip_units` 沒細讀;**從沒在測試機實跑過(skill 自己寫的)** |
| ② 快掃除雷 | **75%** | 指令與補洞清單讀完;`names.rs`、`anchor.rs` 只讀開頭 |
| ③ 影子續跑 | **70%** | 規則與 DESIGN-reuse r7 讀完;引擎在工具分支 `743dd662f2`,**本機無原始碼**;`resume.rs` 沒讀 |
| ④ 多機智配 | **80%** | 點名 → 租約 → 分台 → 空檔補跑設計 r8、`aib-lease` 函式表;沒逐行讀 `run.rs`/`sampler.rs` |
| 結果頁與資料源(`timesave_view`、`result.json`) | **70%** | DESIGN-page 前半+r1/r2 讀了;中段被截斷。重點:目前 `state/knife-ledger/` 與 `state/aib-skipstop/` 在各主機**都不存在**,頁面在 seat-00xxx 引擎改動(d)落地前顯示「還沒有紀錄」,屬正常狀態 |
| 事件回報(TSEV)規則 | **90%** | `page-events.md` 讀全:`TSEV-<席>-<月日>-<時分秒>.json`;step 集合 preview/build/testfix/suite/review/sheet/wrapup/fingerprint/verify;**只有負責席與統籌的事件生效**;`fingerprint`、`verify` 不收事件檔;事件檔不是收據、不能當換版條件 |
| 整包測試環境表(suite-env) | **90%** | 讀全:非 tty、`ulimit -n` 4096、nice 0、無 `GIT_*`、獨用、約 60G;環境不合格整輪作廢;合格還紅不准再跑一次;`/usr/bin/git` 與 PATH 上的各印版本 |
| 換版單/審查/收據做法(release.md) | **85%** | 讀全:一文件一次只審一版;答應簿(E);收據固定一節「這個頭上沒真跑的」(F);走格殼(G);SKILL-/公告-/DISPATCH- 開頭的檔工作席與安全席讀不到(I) |
| Rust 排程 PLAN r4-draft 與 next5 r2 | **90%** | 全讀;波 0a(cireuse build.rs 重編,19 秒裡 17.9 秒在編譯)、0b(引擎併回主線)、1a–1j、2a–2c、3;next5:慢刀縮範圍→主機自己顧→抽查穩不穩→集中先跑→開關刀 |
| OPT r10 | **80%** | 讀全;各席分鐘數「多半不是量的」,只有標「量」的可信 |
| COUNCIL-timesave-retro 19 條 | **60%** | 前次對話讀過摘要;本輪未重讀全文 |
| DESIGN-pv22 takeover(seat-00xxx,12-15) | **45%** | 只讀開頭與 ①②③:Slice 1 兩處紅線(path 相依 crate 未進雜湊、SIGTERM 記 TIMEOUT 找不到);**後半(磁碟/租約合併 #10)讀到一半** |
| `LIST-always-heavy` r2 | **70%** | 讀結構與前段;核對把數 r46 需重算(TODO 已派 seat-aexxx) |
| 對外主機/Windows 驗證 | **30%** | 全部 `not_yet_windows_verified`;Windows 十把刀 46 分、固定等約 1 小時 25 分(OPT §九,seat-39xxx 轉述) |

## A4. 檔案與環境
| 項目 | 了解度 | 依據與缺口 |
|---|---|---|
| `pending/` 檔名與路徑 | **95%** | 逐一 `ls` 確認存在 |
| seat-11xxx 工作夾內的 Rust/JS 路徑 | **85%** | 逐檔 grep/讀過;是 seat-11xxx 的工作副本,不是主倉 |
| 主倉位置與 git 遠端、CI 設定 | **20%** | 沒查(只知基底 `cc0338295e`) |
| 測試機 SSH 別名與主機清單 | **50%** | 見 `~/.ez2-aib/hosts.json` 與點名輸出;別名(`mac-mini-a`、`mac-mini-b`)在 `ps` 看到,**R28:不寫進公開文件/commit** |
| 本機有哪些背景程序不可打斷 | **85%** | 3 條 ssh 跑刀(PID 70530、83756、10790 於 23:44),換版/重開會中斷 |

## A5. 補充事實(上輪沒寫進 §0–§8)
1. **TODO-r47 第一優先兩項**:①帳號誤判到上限(BUG-relay-false-full);②「交接單檔名比對用錯席碼」——`seat_clear.rs:100/478`、`account_relay.rs:3918`、`seat_brand.rs:496` 用 16 碼比對,規矩與各席實寫是前 5 碼 ⇒ /clear 被擋、換帳號讀不到交接單、換品牌被拒;**必須與 seat-afxxx 的 L6(有的路沒有倒數)同一版修**,否則 30 分鐘內寫過交接單的席會沒倒數就被開新對話。這與本次 AGY 修補(`account_relay.rs`)**同檔相鄰**,兩邊合併前要先對。
2. **新畫面新開「完全權限」其實是壞的**(r41 起):aibd 回 202 等指紋,`r40-data.js act()` 把 202 當成功 ⇒ 假「開好了」。修法在 `DESIGN-r47-open-202-seat-b5xxx-1219.md`(兩審中)。**換版說明 r3 要加第 7 條**。
3. **內建預覽不能按指紋**:預覽資料夾沒有自己的指紋鑰匙(`pair_key_missing` 每次起來都記),不是 r46 壞的。
4. **Andy 已准寫 Rust 的只有三件**:全不設限、暫時提權、待決留住多題(12-19 12:4x–12:48)。其他 Rust 仍凍結,要 Andy 說「可以寫」。
5. **權限四種定案**:討論/開發/管理(網站+主機)/全開;提權時間選項 30 分鐘/1 小時/今天(=23:59)/永久/不用;全不設限採乙案(7 天、重開還在、一次指紋)。
6. **Andy 定名**:「本人卡」→「主機授權卡」(排 r48,四語同批)。
7. **待問 Andy**:AI 自動換帳號時能否換到付費 API key(照建議=不可以;換版後問)。
8. **本機免審**:Andy 19:21 說要做(畫面、語系、控制項都要能跳過);seat-39xxx 出 r4,兩審過寫 Rust。
9. **ez2-aibd.log 1.37 GB 無輪替**;`/api/v1/usage` 每分鐘被問 29–74 次(省電待查)。
10. 席因額度停住時頁面像「還在忙」(seat-39xxx 自報 02:08–18:59 沒做事)。要做:席名旁寫「額度用完,停在幾點」並通知。這與本次 AGY「假綠燈」同類。

## A6. 我不確定、下一個 AI 要先驗的(依風險排序)
1. **`a15452503…` 與 TODO-r47 的帳號/接力改動是否衝突**(同檔 `account_relay.rs`)——合併前必須 `git diff` 比對。(把握 40%)
2. 那 2 把沒咬到的刀,紅在哪一條、是不是同一原因。(25%)
3. mac-mini-b seg-02-first 是否正常。(30%)
4. 各席此刻是否仍撞上限(重查 `aibd.sqlite`,唯讀 `?mode=ro`)。(50%)
5. `perm-switch` 修補的設計選擇:(a)要指紋前先擋,還是(b)照 `seat_restart` 開新一段並先告知——ORDER 要求「選哪個寫進小設計」,**尚未選**。(0%)
6. Windows 上 agy/grok/copilot 只有 safe,畫面也要對(ORDER 提到;沒驗)。(20%)

## A7. 整體了解度(加權自評)
| 範圍 | 了解度 |
|---|---|
| AGY / seat-11xxx 修復 | **85%** |
| seat-9axxx 發版現況 | **75%** |
| 省時四外掛(規則+計畫) | **85%** |
| 省時四外掛(引擎/原始碼實作) | **55%** |
| 檔案與環境定位 | **80%** |
| **合計(粗估)** | **約 80%** |

> 要達 90%:需(1)讀 `knife-fleet` 引擎(工具分支 `743dd662f2`,先 `git` 取得)、(2)讀兩把沒咬到的刀與 `ke51eaf7d469ec9a9` 的 NOT-FALLEN 原因、(3)讀 `DESIGN-r47-open-202`、`DESIGN-relay-wait-and-carry r3`、`STEPS-two-accounts-seat-18xxx-1219.md`、(4)重查各席/主機即時狀態。
