# Bounded Rust process runtime — follow-up 025/026/029

Base cb49b8793ad7a238bec023228e920727bf585bbf; native Bubblewrap evidence verified in PR #6. This separate Linux-only adapter owns the scheduler and starts only host-registered trusted leaf executables with fixed arguments and trusted working directory. Unknown tasks are denied; required isolation is rejected, never downgraded. No graph-supplied commands, shell, inherited environment or output capture. Limits: 16 active direct children, 10,000 tasks, 30s per attempt; existing attempt and dependency limits apply.

The trusted host must ensure executable and cwd provenance, no descendants/daemonization, no secrets and no hostile code. Explicit tick() polls real child exits, requests kill on cancellation/deadline and retains slots until try_wait confirms reaping. On process I/O errors the lease stays active and no new work is admitted that tick. Retry and propagation reuse scheduler semantics; deadline classification is based on observed completion, so late polling can classify a finished child as timeout. No background watchdog; caller must drive tick regularly. Drop only attempts bounded cleanup, not guaranteed crash recovery.

Eight new Linux integration tests use actual benign true/false/sleep binaries, verify dependencies, failure, cancellation, timeout/retry, capacity and denial. Run: cargo test --locked --offline --test process_runtime. CI pending. The separate Python Bubblewrap adapter is not yet wired to Rust, and no process tree/cgroup isolation is claimed. Phases 025/026/029 remain partial, 056 partial. No PostgreSQL, MCP or external federation change this stage.

## Direct-child CI acceptance
Run [49437302689](../../actions/runs/49437302689), head b41b243c9476efd60fd44486fa66e6a0e31eb55c, job 152177499518: all eight direct-child tests passed; 121 Linux test executions, four successful jobs, native Python fixture passed again. 025/026/029 remain partial pending integrated namespace lifecycle.

## Rust native follow-up
An explicit host-registered isolated action now builds a direct Bubblewrap invocation using the same namespace/mount options as the tested Python adapter. The Rust scheduler owns its launcher child and uses existing cancellation/deadline/reap logic. No fallback to a bare command. Runtime root and executable provenance remain trusted host obligations. Native tests compile a benign static probe, verify actual filesystem/network isolation and observe two fixture processes via /proc before cancellation or timeout, then require their eventual disappearance. Direct-child reaping does not establish synchronous descendant drainage; no cgroup or general hostile-code guarantee. CI uses CRYODAG_REQUIRE_NATIVE=1 for Linux tests, without privilege elevation or runner policy changes. Native CI evidence recorded below.

## Native Rust CI acceptance

[Run 49442507247](https://github.com/Pierreg99/DAG-OM/actions/runs/49442507247), tested head `e6f96df5654b431db284f31fc60aac38b628b7c3`, regression job 152195238580: four native tests passed; RUST_NATIVE_FS_NET_PASS and both RUST_NATIVE_TREE_PASS markers observed, with 125 total Linux test executions. All four jobs passed. Main `7da4ee499c85efa12c4eea1bffc57c9cdf73b09e` matches tested tree. No synchronous drainage, cgroup or general hostile-code guarantee. [Progress](PROGRESS.md).
