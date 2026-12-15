# Native isolation candidate — bounded follow-up 056–058

Baseline main f8810d02b0870c7515b0e2ff709bbec113c8016e; PR #5 CI run 49435497751 completed successfully (four jobs). Scope: opt-in Bubblewrap namespace adapter for a dedicated host-provisioned runtime root. Default Executor retains fail-closed behavior.

The new adapter shares the existing host policy, budget, audit, process timeout and cancellation path. It does not expose a CLI or a task-controlled launcher, executable, arguments, root or mounts. No unprivileged namespace restrictions are bypassed and no automatic installation or privileged setup occurs. Required isolation never falls back to trusted bare execution.

Runtime root must be a dedicated host-controlled immutable minimal directory, no secrets, device nodes, nested host mounts or concurrent mutation. Required real subdirectories: proc, dev, tmp, work. Approved executable must resolve inside root. Launcher must be trusted by host. Read-only root, private proc/dev and ephemeral tmp/work, explicit user/PID/network/IPC/UTS namespaces, dropped capabilities, no inherited environment, no further user namespaces. No cgroup/CPU/RAM quota, independent security audit or general hostile-code guarantee. Root provenance and process-tree cleanup under failure remain additional acceptance gates.

## Evidence contract

`python3 -m unittest discover -s tests_py -v` runs six contract tests plus a native test. The native test compiles a benign static fixture and probes a host-only marker, read-only root, writable isolated workdir, distinct network namespace and blocked host-loopback connection. Missing launcher/compiler, unsupported namespaces or failed setup are NOT_RUN, never PASS. A dedicated authorized Linux runner can set CRYODAG_REQUIRE_NATIVE=1 to require the native test to pass; do not weaken runner restrictions. Ordinary CI may explicitly skip. No local Bubblewrap, Rust, PostgreSQL or Android device available in the authoring environment.

Phases 056–058 stay partial/open until actual native evidence is observed; 025/026/029 Rust scheduler integration remains open. Next: verify native runner evidence and integrate process lifecycle only after acceptance. No paid calls, merge or release.
