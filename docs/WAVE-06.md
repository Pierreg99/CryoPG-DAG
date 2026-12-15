# Wave 06 — policy, budget, process adapter

Parent 5365e00b01d3eb91c2b4430fea571bef9fb98929: 68 tests verified. New Python security reference implementation and 12 tests; CI pending.

## Threat model and severity register

| Threat | Control | Residual risk |
|---|---|---|
| Unapproved or arbitrary action | fixed trusted registry, explicit capability and approval, no shell or task-supplied argv | trusted host identity is not authenticated here |
| Overcommit | atomic cost/parallel/attempt reservation, conservative charge | units are modeled, not external billing or actual memory limits |
| Non-returning worker | Linux process group kill on cancellation/deadline; reap direct child | hostile worker may escape group; no cgroup or namespace boundary |
| Secret leakage | no inherited environment or output capture; minimal env | trusted worker can access host files/network |
| Missing native isolation | isolation required by default, denied rather than degraded | actual sandbox, filesystem and network isolation not implemented |
| Audit exhaustion | bounded in-memory ledger, deny on admission failure | no durable/tamper-resistant log yet |

Scope: 051 threat model, 052 policy, 053 capability checks, 054 reservations, 055 quotas, 056 limited Linux process group control, 059 audit, 060 adversarial tests. 057/058 remain open. Process group control does not constitute a native sandbox. Actions must be host-trusted and not daemonize. No external API or paid provider. Runtime is not yet wired to Rust scheduler; phases 025, 026, 029 remain partial at integrated level.
