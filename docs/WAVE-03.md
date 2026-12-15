# Wave 03 — bounded scheduler

Baseline: db7c4fcd53eaee8590dc0abd919d421e813f1155. Wave 02 30 tests verified.
New source: src/scheduler.rs; 13 new tests in tests/scheduler.rs. CI pending.

021 state machine; 022 ready queue; 023 priority; 024 bounded parallel callbacks; 025 cancellation request/acknowledgement; 026 elapsed deadline classification; 027 dependency failure propagation; 028 capped attempts and fixed retry delay; 029 trusted typed in-process adapter; 030 runtime integration tests.

Limits: 1–64 simultaneous leases, 1–16 attempts, positive timeout. Running slots remain held until completion; no hard kill. A callback that never returns blocks run_batch. Cancellation is a control-plane request, not preemptive interruption. No shell, network or untrusted code adapter is provided. OS sandbox and hard process limits remain open. Times are caller-controlled monotonic logical milliseconds; run_batch adds observed elapsed time. No production service claim.

Reproduce: cargo test --locked --offline --all-targets. Gate: CI on exact head.
