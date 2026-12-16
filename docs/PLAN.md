# Delivery plan / Entwicklungsplan

This plan orders the 20 remaining phase IDs in [ROADMAP.md](ROADMAP.md). / Dieser Plan priorisiert die 20 verbleibenden Phasen. No deadlines or completion estimates are asserted. One bounded engineering slice per iteration, at most two active development tasks globally where observable, no duplicate work.

| Order | Phase IDs | Work package / Arbeitspaket | Gate / Abnahme |
|---|---|---|---|
| A | 025, 026, 029, 056 | Native lifecycle / Prozessbaumkontrolle | Observed drain before lease reuse; fail closed on unknown state; trusted root provenance and negative tests |
| B | 048, 050 | PostgreSQL + durable scheduler / Persistenz | Real local database, migration, transaction/concurrency, idempotency and crash replay; no external service without authorization |
| C | 033, 039, 078, 089 | Agent/proof/MCP/Federation | Versioned contracts, independent conformance and real authorized consumer integration; negative cases; no paid provider calls |
| D | 070, 079, 083, 084, 090 | UX, packages and native platforms | Accessibility audit, installed SDK tests, actual Android device run, expanded WASM scope, platform evidence |
| E | 094, 095, 096, 097, 100 | Release engineering | Coverage-guided fuzzing, full dependency inventory and rights review, binary reproducibility, candidate approval, independent review |

Dependency: A → B → C → D → E. Unavailable device, database or runner capability is BLOCKED, never simulated as a pass. A blocked item can be deferred only if the next bounded task does not depend on it; record the reason.

## Execution / Ausführung

1. Read current main, open PRs, CI jobs and [Progress](PROGRESS.md). Check for duplicate or active work.
2. Select one smallest testable slice, record exact source SHA and allowed paths in [Handoff](HANDOFF.md).
3. Use feature branch and draft PR; preserve regression, commit new tests and actual evidence.
4. Update phase checkboxes only when the corresponding gate is met. Reconcile documentation and handover.
5. Stop on unknown authorization, unverified isolation, failed CI, exhausted budget or missing environment. Do not merge or deploy automatically.

DE: Keine Berechtigungsausweitung, keine privaten Inhalte, keine unautorisierten API-Kosten, keine ungeprüften Merges. EN: No privilege expansion, private-content publication, unauthorized API cost or unchecked merges.
