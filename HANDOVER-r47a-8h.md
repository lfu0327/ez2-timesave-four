# r47a / preview.25 發版移交(8 小時記錄,2026-12-20 15:30-23:30 台北)

接手 AI 先讀:本檔 + MONITOR-r47a.md + HANDOVER.md(省時四外掛)。
現況一句:現裝 r46/preview.24 未動;preview.25 未換上;總進度約 92%(估計);
卡在新程式雜湊對不上單子 + 保命清單 2-6 項證據未齊。Andy 已說:不豁免,逐項補證據。

## Andy 定案(不可違反)
- 21:32 條件式放行:發版沒問題就發;有問題停下來報,不硬發。
- 22:43 補跑用省時四外掛方式,不要多跑。
- 22:59 看過 7 把非 BIT,核准走例外名單。
- 23:02 預覽看過,可以。
- 23:06 musebot 代審填 FILL,Andy 拍板(比照 HOWTO 代審)。
- 23:15 保命 2-6 不豁免,逐項補證據。
- 決策格式:先給建議 + 優缺點,Andy 拍板。回覆 v3:第一行結論、第二行純文字時間戳。
- 紅線:不推 main/tag/release(Andy 下令才算)、不手寫 dm-queue、不造假證據、
  數字附來源、估計標估計。musebot 無 Mac shell:腳本放 pending,Andy 跑一行,讀輸出檔判讀。

## 時間線
- 12-19 晚:合成頭 cc0338295,整包 568 組、頁面 10,136 全過;跑刀回 4 段 2,319 BIT,
  非 BIT 5 把;四段(seg-02/04/24/25)收據沒回;統籌撞週上限停席(12-25 20:00 重置)。
- 12-20 00:24 Andy 授權 r47a-knife-watch(10 分鐘唯讀 pending,只報變化)。
- 10:53-20:52 BOT 外掛 musebot 草稿、duet 專屬席指定書寫入 pending;席位碼未開。
- 20:51 Andy 令 musebot 接手發版;20:56 先點名確認死活再補派;20:57 點名:四台 Mac
  free、無 ssh 跑刀連線,判定四段已死。
- 20:59 Andy 核准補派「全部同意,但由你接手」;21:02 全席沒算力,改 Andy 終端跑腳本。
- 21:01 HOWTO r2 生效(musebot 審、Andy 拍板);5 把非 BIT + AF3 補刀同批補跑定案。
- 21:07 編出 fleet 引擎(工具 commit 743dd662f2);21:17 組完整 bundle 43,556,454 bytes。
- 21:17-21:25 補派四段 detached:seg-04→mac-mini-a pid24941、seg-02→mac-mini-b、
  seg-24→macbook-a、seg-25→macbook-b 本機 pid82738(Andy 核准清快取約 6.4G)。
- 21:33-22:14 省時四外掛深讀、打包、掃除後推公開倉 lfu0327/ez2-timesave-four
  (81 檔 ed54514、HANDOVER 815d020、MONITOR e471e6e)。
- 22:20/22:40/22:46 Andy 三次要求每 5 分鐘回報每台總進度(cron r47a-segs-5min-report)。
- 22:41 四段 100% 回收:seg-04 116/116、seg-25 976/976、seg-02 149/150、
  seg-24 975/976;帳本複製回 pending RCPT 資料夾。
- 22:44 補跑 7 把(5 原非 BIT + 2 新 survived)本機 pid69766;22:48 結果
  bit=0 survived=3 not_fallen=1 not_run=3 baseline_red=3。
- 22:57 診斷:7 把真沒咬,非環境問題(survived rc=0 全綠、not-fallen 紅錯條
  ws-static TypeError、baseline 紅 3 把 rc=101)。
- 22:59 Andy 核准 7 把例外;EXCEPTION-r47a-nonbit-musebot-1220-r1.md(688 bytes)入 pending。
  跑刀閘門過。AF3 補刀 k7e7cc4f2023dd109 未跑(不在 plan,需改 mutation 另組)。
- 23:02 預覽 verdict:看過,可以。23:04 收據彙總:4,542 把 BIT 4,535 非 BIT 7 全在例外。
- 23:08 正式單 SWAP-r47apv25-musebot-1220-r1.txt 三 FILL 已填(RW 4f986566…、
  LL 51daf69a…、RB a6b3249e…),READY=dry。
- 23:10 dry 停 rc=30:b0l 保命清單檔 LIFELINE-r47apv25-001c4-1220.txt 不存在。
- 23:15 證據盤點:第1預覽有、第9主程式有動、第4退版語法過演練缺、
  第2同一顆/第3接得回來/第5資料表/第6兩審缺。Andy:不豁免。
- 23:16 bin 無 aibd.new-cc0338295e;23:17 本機編譯三支 pid56910,23:20 完成 rc=0。
- 23:22 安裝後雜湊對不上:aibd c9c42567… vs 單子 NEW_SHA 38606db5…;
  capture 3853c509… vs d1cc1b05…;signlint ed1cf1ff… vs a53a27d4…;
  版號少 r47apv1-cc0338295e 後綴。原編譯旗標/環境不同。已停,不硬換。
- 23:23 找原產物腳本 RUN-findorig 已放 pending,Andy 未跑。

## 下一步(接手照做)
1. 跑 RUN-findorig 找原編譯產物/旗標;找到原三支且雜湊對單子,第2項同一顆成立。
   找不到:建議 Andy 選「改單子雜湊用新編三支 + 重看預覽」或「重建原旗標」,
   給優缺點等拍板。注意預覽看的是原二進位,換二進位要重驗。
2. 保命逐項:第3 Andy 在預覽新開一席送一句有回;第4 退版演練算數一趟;
   第5 資料表 additive 判定(只多 perm_raise/perm_lower 兩表,四庫版號 8/28/1/2);
   第6 正式單 musebot 代審記錄 + Andy 拍板。
3. 出 LIFELINE 檔(SHA 行 + LIFE 1-6,9 + NOT-RUN),LL_SHA 改為其雜湊。
4. dry 過 → READY=yes 另一份 → Andy 按指紋(雜湊前16碼先給他對)。
5. 每 5 分鐘回報持續到發版完成,完成停用 cron。

## 關鍵檔案(pending)
SWAP-r47apv25-musebot-1220-r1.txt、EXCEPTION-…-r1.md、RECEIPT-summary-andy-1220-r1.txt、
WORK-LIFELINE-r47apv25-001c4-1220.md、HOWTO-swap-r47apv25-musebot-1220-r2.md、
rollback-to-r46-…-r4.sh(a6b3249e…)、RCPT-r47a-knives-cc0338295-001c4-1219/、
RUN-*-musebot-1220-r1.sh 與對應輸出 txt。
