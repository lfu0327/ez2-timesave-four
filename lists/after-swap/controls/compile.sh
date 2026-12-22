#!/usr/bin/env bash
# aib-knife: os=any
# 對照:只改一行註解,測試不可能紅。引擎一定要印 SURVIVED,結束碼不是 0。印成 BIT 就是引擎壞了。
python3 -I scripts/knife.py crates/aib-seathook/src/lib.rs $'//! aib-seathook — the seat-side checks in one place' $'//! aib-seathook — the seat-side checks in one place.' --expect-fail tests::block_only_from_an_explicit_key -- cargo test -p aib-seathook --locked --lib tests::block_only_from_an_explicit_key
