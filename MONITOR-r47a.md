# r47a / preview.25 發版監測交接

> 給第二個 AI:與 musebot 一併監測發版。先讀 HANDOVER.md 與 skill 規則第0節。
> 本檔不含主機名與席位碼;實際主機別名看本機 `~/.ez2-aib/hosts.json`,協調目錄 `~/.ez2-aib/pending/`。

## 現況(2026-12-20 22:12 台北)

- 現裝 r46 / preview.24,preview.25 未換上;閘門正確擋著,不是推壞。
- 跑刀已回4段共2,319把 BIT;非BIT共5把(見下補跑)。
- 補派4段 detached 跑中:seg-04-first(116把,主機A)、seg-02-first(主機B,總數未知)、
  seg-24-page(976把,主機C)、seg-25-page(976把,本機)。
  帳本在各主機 `/tmp/musebot-r47a-<seg>/ledger.jsonl`,輸出 run.out。
- 21:42實測:seg-04 56/116、seg-24 368/976、seg-25 268/976、seg-02 48列,尾巴全BIT。
  推估完成 seg-04約22:06、seg-24約22:18、seg-25約22:26(估計)。
- 總進度約65%(估計)。HOWTO已生效;保命清單約17%(1/6)。

## 監測方法

1. 狀態:請真人在終端跑 `bash ~/.ez2-aib/pending/RUN-status-segs-musebot-1220-r1.sh`,
   讀 pending 的 STATUS-segs-*.txt 更新百分比。沒讀到新檔不得宣稱進度。
2. 回收:四段跑完跑 `bash ~/.ez2-aib/pending/RUN-collect-segs-musebot-1220-r1.sh`,
   把各主機 ledger/run.out 複製回 pending 收據資料夾;不刪原檔、不覆寫、還在跑的跳過。
3. 判讀:帳本每列一把;BIT=咬到。非BIT(SURVIVED/NOT-FALLEN/NOT-RUN)任一>0,
   該輪不當換版憑證,停下來報真人,不硬發、不重跑看會不會好。
4. 合併收據後自己重算把數,不抄別人數字;另一台重跑3把核對。

## 補跑6把(未派)

5把非BIT + 1把補刀,同批補跑、不走例外;補跑仍沒咬才交安全席判例外。
刀號清單在 pending 補派工單 ORDER-redispatch-*.md 內,照單派,不憑記憶寫刀號。

## 閘門順序(全過才推進)

收據到齊判讀 → 補跑6把 → 保命清單6項(預覽真人看過、同一顆、接得回來、
退得回去、資料表 additive、正式換版單兩審+FILL填齊) → 真人按指紋。
真人已條件式放行:沒有問題就發版;任何一關有問題停下來報。
最後指紋真人親手按,雜湊前16碼先給真人對(值在正式換版單,不寫在本檔)。

## 紅線

- 不推遠端、不動 main/tag/release;不在正本樹直接改;不替真人做決定。
- 不手寫 dm-queue;不手造席位 status;不冒充其他席位。
- 數字附來源;估計標明估計;沒讀到不得說沒有。
- 退版只用最新退回腳本(pending 內 rollback-*-r4.sh),舊退回檔全禁用。
