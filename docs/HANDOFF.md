# Engineering handoff / Entwicklungsübergabe

| Field | Contract |
|---|---|
| Task ID | DAG-OM-NATIVE-LIFECYCLE |
| Goal | Reconcile native scheduler process-tree lifecycle before expanding persistence and external interfaces |
| Owner | Proposed: repository maintainer; one bounded engineering owner |
| Source ref | main `7da4ee499c85efa12c4eea1bffc57c9cdf73b09e`; verified code `e6f96df5654b431db284f31fc60aac38b628b7c3` |
| Target ref | Next approved feature branch or existing matching draft PR, exact head to be recorded before edits |
| Allowed paths | Proposed: src/process_runtime.rs, src/scheduler.rs, tests/native_runtime.rs, tests/process_runtime.rs, security/, relevant CI and docs; inspect current revision first |
| Constraints | No arbitrary task-supplied commands, unsafe fallback, permission expansion, unauthorized costs, private-content publication or automatic merge |
| Budget | One bounded slice; no concurrent DAG edits; stop on unresolved security/CI failures |
| Observed evidence | [CI 49442507247](https://github.com/Pierreg99/DAG-OM/actions/runs/49442507247), [Progress](PROGRESS.md), [Process Runtime](PROCESS-RUNTIME.md) |
| Status | READY for scoped review, not production-ready |
| Next owner | Proposed: runtime engineer, then independent reviewer; not an assigned background worker |
| Rollback | Revert only reviewed feature-branch patch or close unmerged PR; never force-push main |

## Acceptance / Abnahme

- Preserve 125 Linux test executions, 63 Windows Rust tests and existing platform checks within their supported scope.
- Prove drain/reaping before lease release for the intended process-tree contract; retain lease on uncertain state. Verify cancellation, deadline, retry, failure and denial.
- Keep host registry and immutable runtime-root assumptions explicit; no weakening of namespace requirements.
- Record exact revision, commands, test logs and limitations; only mark a phase complete when its gate is actually met.

DE: Die Rolle ist eine vorgeschlagene Zuständigkeit, keine gestartete Agenteninstanz. EN: The role is a proposed responsibility, not an active autonomous worker. See [Plan](PLAN.md) and [Handover](HANDOVER.md).
