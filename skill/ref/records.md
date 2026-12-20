# 紀錄格式

(從 r19 搬來,字沒改,只拿掉版本記號。和 SKILL.md 不一樣時,照比較嚴的那一句,並告訴統籌。)

## 3. 每輪紀錄(同一格式,之後 Rust 直接照這個寫)

檔名:`pending/TIMESAVE-round-<席>-<月日>-<時分>.json`。欄位是草稿,正式欄位由後端的 timesave_view 定;在那之前照這個,欄位只加不改。

```json
{
  "v": "timesave-round.draft1",
  "round": "名稱", "head": "40 碼", "tree": "16 碼", "base": "40 碼",
  "started": "2026-12-18T21:00:00+08:00", "ended": null,
  "is_swap_evidence": false,
  "expect": {"triage": "…", "sweep": "…", "shadow": "…", "fleet": "…"},
  "triage": {"on": true, "mode": "record-only",
             "files": [{"path": "…", "class": "純畫面", "proof": "程式|猜", "weight": "輕|重"}],
             "affected_must": 0, "affected_unchanged": 0, "skipped_by_triage": 0,
             "mismatch_after_run": []},
  "sweep": {"on": true, "secs": 0, "anchors": "過", "precheck": "過", "names": "過",
            "hosts": [{"host": "…", "disk_g": 0, "git": "…", "tz": "…", "probed": "時間", "ok": true}], "tz_matrix": "過|紅|沒查",
            "hard_dates": "過|紅|沒查", "page_sample": "過|紅|沒查", "side_commits": "過|紅|沒查",
            "blocked": []},
  "shadow": {"on": true, "reused": 0, "rerun": 0, "baseline_saved": 0, "saved_secs": null,
             "pending_rerun": []},
  "fleet": {"on": true, "hosts": [{"host": "…", "knives": 0, "secs": 0, "secs_per_knife": 0}],
            "wall_secs": 0, "saved_secs_est": 0},
  "scope": {"from_git": true, "knives": 0, "cover_diff": 0, "not_run_known": 0, "not_covered_workflow": 0},
  "engine_lines": {"resume_config": "…", "resume_summary": "…", "fleet": "…", "precheck": "…"},
  "accuracy": {"sweep": null, "shadow": null, "fleet": null},
  "non_bit": [{"id": "…", "kind": "MISS|刀壞未證|待重跑", "note": "…"}],
  "lessons": ["…"]
}
```

沒量到的填 `null` 或「沒查」,不要填 0 充數。

