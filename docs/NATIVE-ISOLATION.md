# Native isolation candidate — bounded follow-up 056–058

Baseline main f8810d02b0870c7515b0e2ff709bbec113c8016e; PR #5 CI run 49435497751 completed successfully (four jobs). Scope: opt-in Bubblewrap namespace adapter for a dedicated host-provisioned runtime root. Default Executor retains fail-closed behavior.

The new adapter shares the existing host policy, budget, audit, process timeout and cancellation path. It does not expose a CLI or a task-controlled launcher, executable, arguments, root or mounts. No unprivileged namespace restrictions are bypassed and no automatic installation or privileged setup occurs. Required isolation never falls back to trusted bare execution.

Runtime root must be a dedicated host-controlled immutable minimal directory, no secrets, device nodes, nested host mounts or concurrent mutation. Required real subdirectories: proc, dev, tmp, work. Approved executable must resolve inside root. Launcher must be trusted by host. Read-only root, private proc/dev and ephemeral tmp/work, explicit user/PID/network/IPC/UTS namespaces, dropped capabilities, no inherited environment, no further user namespaces. No cgroup/CPU/RAM quota, independent security audit or general hostile-code guarantee. Root provenance and process-tree cleanup under failure remain additional acceptance gates.

## Evidence contract

`python3 -m unittest discover -s tests_py -v` runs six contract tests plus a native test. The native test compiles a benign static fixture and probes a host-only marker, read-only root, writable isolated workdir, distinct network namespace and blocked host-loopback connection. Missing launcher/compiler, unsupported namespaces or failed setup are NOT_RUN, never PASS. A dedicated authorized Linux runner can set CRYODAG_REQUIRE_NATIVE=1 to require the native test to pass; do not weaken runner restrictions. Ordinary CI may explicitly skip. No local Bubblewrap, Rust, PostgreSQL or Android device available in the authoring environment.

Phases 056–058 stay partial/open until actual native evidence is observed; 025/026/029 Rust scheduler integration remains open. Next: verify native runner evidence and integrate process lifecycle only after acceptance. No paid calls, merge or release.

## Actual CI acceptance — 2026-12-15

PR #6 head `03bcab5bb25920700f46dcfd1d0faf9e6ea92ea5`, [run 49436006789](../../actions/runs/49436006789), regression job 152173019687: all seven new tests passed, including the real static native fixture; 31 Python tests, no failures or skips, and marker `NATIVE_ISOLATION_PASS: dedicated root, tmpfs, network namespace`. All four CI jobs succeeded. Main `cb49b8793ad7a238bec023228e920727bf585bbf` has the identical tested tree. 057 and 058 accepted for the dedicated immutable-root and separate-network-namespace fixture only. 056 remains partial: PID/process-tree failure cleanup and root provenance not independently verified. Not a general hostile-code guarantee.
