#!/usr/bin/env bash
# aib-knife: os=any
# 對照:單子上的一把(k2729bae62260d04e,把一個字母拿掉),一定要印 BIT。
python3 -I scripts/knife.py crates/aib-seathook/src/keyguard.rs $'const SSH_KEEP: &str = "FiJlopS";' $'const SSH_KEEP: &str = "FiJlop"; // knife' --expect-fail a_control_socket_to_a_test_machine_is_refused -- cargo test -p aib-seathook --locked --lib keyguard::tests::a_control_socket_to_a_test_machine_is_refused
