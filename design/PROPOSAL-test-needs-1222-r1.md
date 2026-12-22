# 「哪些測試要這台沒有的東西」名單草稿 r1(2026-12-22 台北)

**這是草稿,沒有生效。** 程式裡的名單(`docs/policy/test-needs.tsv`)是 0 行;每一行要安全席點頭才放進去。
列在名單上、這台又沒有那樣東西 ⇒ 不管紅綠都算**沒跑到**,整包也不算憑證。它**不會**讓紅的變成過。

出處:12-22 在雲端(root、沒有 ssh、git 前面有一支腳本)真跑時紅的測試。原因是我看錯誤訊息和測試碼判的;標「推論」的沒有在合格的電腦上對照過。依 Andy「環境問題不用再跑一次」,都沒重跑,留給真機。

| 測試 | 要 | 看到什麼 |
|---|---|---|
| `aibd::lib::aibd::ez2_host::tests::the_system_ssh_runs_in_the_childs_environment` | ssh | 沒有 ssh |
| `aibd::lib::aibd::host_sampler::tests::a_host_connection_is_opened_only_when_ssh_g_shows_the_forced_values` | ssh | 沒有 ssh |
| `aibd::lib::aibd::trusted_hosts::tests::ssh_reads_a_quoted_path_with_a_blank_as_one_path` | ssh | 沒有 ssh |
| `aibd::test::owner_batch_collect_all::collecting_all_seven_acts_asks_each_and_writes_only_what_is_named` | ssh | 回 `ssh_missing` |
| `aibd::test::repo_push::a_push_is_asked_by_the_built_in_page_only_and_never_runs_without_the_owner` | ssh | 回 `ssh_missing` |
| `aib-cloud-host::bin::aib-cloud-host::revokedkeys::tests::it_holds_exactly_the_connection_keys` | ssh-keygen | 找不到程式 |
| `aibd::test::site_revoke_page::a_site_take_back_that_cannot_happen_asks_no_one` | ssh-keygen | 找不到程式 |
| `aibd::test::site_revoke_run::an_approved_site_take_back_removes_the_row_only_when_the_key_is_seen_shut` | ssh-keygen | 找不到程式 |
| `aib-seathook::test::keyguard::default_keys_and_a_key_with_no_pub` | ssh,ssh-keygen | 找不到程式 |
| `aib-seathook::test::keyguard::fingerprints_match_ssh_keygen` | ssh-keygen | 找不到程式 |
| `aib-seathook::test::keyguard::layer_a_on_the_real_ssh_g` | ssh,ssh-keygen | 找不到程式 |
| `aib-seathook::test::keyguard::layer_b_refuses_in_a_script_and_runs_the_real_one_otherwise` | ssh,ssh-keygen | 找不到程式 |
| `aib-seathook::test::keyguard::layer_b_with_no_real_program_is_refused` | ssh,ssh-keygen | 找不到程式 |
| `aib-cloud-mail::test::rounds::records_that_cannot_be_written_send_nothing_and_alert` | not-root | 測試自己說不能用 root 跑 |
| `aibd::lib::aibd::passphrase_keep::tests::a_wrong_answer_whose_count_is_not_written_is_locked` | not-root | 唯讀擋不住 root,該寫不進去的寫進去了(推論) |
| `aibd::lib::aibd::persona_write::tests::a_card_written_with_the_list_behind_is_not_a_failed_write` | not-root | 同上(推論) |
| `aibd::test::linux_reaper::the_seat_cannot_open_its_reapers_pipe` | not-root | root 打得開別人的管子(推論) |
| `aibd::lib::aibd::seat_worktree::tests::a_program_a_submodules_settings_name_never_runs` | plain-git | 對照用的壞程式該跑卻沒跑:git 前面的腳本拿掉了 |
| `aibd::lib::aibd::seat_worktree::tests::an_fsmonitor_program_in_the_shared_config_never_runs` | plain-git | 同上 |
| `aibd::lib::aibd::seat_worktree::tests::checking_a_hand_in_runs_no_git_in_the_seats_folder` | plain-git | 同上 |
| `aibd::lib::aibd::send_back::tests::the_copys_config_and_alternates_are_not_read` | plain-git | 同上 |
| `aibd::test::work_folder_restart::a_seat_in_a_folder_the_person_named_never_starts_as_a_work_seat` | macos | 測試要 codex 能開「工作」模式;程式裡只有 Mac 有(`aib-seatopen/src/pipe.rs:408`),Linux 一定紅。也可以改測試,只在 Mac 跑 |

不放名單的:
- `aibd::test::ez2_host_page::a_test_code_becomes_a_card_only_with_the_owners_fingerprint`:雲端網路把連不到的位址拖成逾時(`ez2_timeout`,測試要 `ez2_unreachable`)。這是網路,名單沒有這個字;先記著,真機看。
- `aibd::test::tree::a_root_wait_failure_is_stopped_through_the_handle`:每次都紅。程式有被停掉(看過,狀態是已結束),是雲端的 1 號程式慢半拍才收掉它,測試當下還看得到編號。先記著,真機看。
- `aib-xtask::…::release_wf::tests::the_repo_passes_release_wf`:沒有 zsh 時自己說「沒查」,工具已經認得(SAID-SKIP),不用列。
