#!/usr/bin/env bash
# aib-knife: os=any
# 對照:頁面刀那條路。只改 ws.js 一行註解的一個字,一定要印 SURVIVED。
python3 -I scripts/knife.py apps/web/dist/ws.js $'(aibd 那邊也只收一張,回 capture_busy)' $'(aibd 那邊也只收 1 張,回 capture_busy)' --expect-fail the_page_is_checked_without_a_browser -- cargo test -p aibd --locked --test page_static the_page_is_checked_without_a_browser
