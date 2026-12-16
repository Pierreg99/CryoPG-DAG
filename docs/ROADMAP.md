# OMEGA — 100 prioritized phases

20 domains, 10 sequential waves. Each phase requires artifact evidence and applicable test evidence. Wave 01 accepted on its tested tree (13 tests, release build, demo; run 49420885806). Wave 02 accepted (30 tests, release and CLI checks; run 49421726752). Wave 03 CI accepted 43 tests (run 49430987192); 7 phases accepted, 3 partial (025, 026, 029). Wave 04 CI accepted (56 tests; run 49431228273), 8 phases accepted and 2 partial (033, 039). Wave 05 CI accepted 68 cumulative tests (run 49431452285), 8 phases accepted in SQLite scope; PostgreSQL and integrated persistence remain open. Wave 06 CI accepted 80 cumulative tests (run 49431738816); 7 phases accepted, 056 partial, 057/058 open. Wave 07 accepted 88 tests + browser E2E (run 49432062766), 9 phases accepted, 070 partial. Wave 08 accepted 97 tests + browser E2E (run 49432460891), 8 phases accepted, 078/079 partial. Wave 09 platform CI passed after CRLF fix (run 49433110570); 6 phases accepted, 3 partial, remote consumer integration open. Wave 10 CI passed (run 49433457466): 106 Linux test executions + browser, 63 Windows Rust tests, WASM runtime, Android cross-build and offline release checks. 5 Wave 10 phases accepted; 4 partial and final review open. Native isolation follow-up: run 49436006789 passed all seven tests including real namespace fixture; 057/058 accepted in that scope. Overall 80/100 phases accepted; 20 not fully accepted. Rust trusted leaf process adapter passed 8 tests (run 49437302689, 121 Linux tests); direct Rust namespace adapter passed four tests (run 49442507247, 125 Linux test executions, four successful jobs). Formal 025/026/029/056 stay partial because synchronous drainage/root provenance review remains open. See [Progress](PROGRESS.md) and [Plan](PLAN.md). Each wave depends on the preceding wave's acceptance; no concurrent provider workloads by default.

## Wave 01

- [x] 001 — Repository baseline
- [x] 002 — Rust package and lockfile
- [x] 003 — Graph data model
- [x] 004 — Node identifiers
- [x] 005 — Edge validation
- [x] 006 — Node and edge ceilings
- [x] 007 — Deterministic topological order
- [x] 008 — Cycle rejection
- [x] 009 — CLI demo
- [x] 010 — Regression CI and introductory docs

## Wave 02

- [x] 011 — Versioned graph IR
- [x] 012 — Canonical serialization
- [x] 013 — Schema validation
- [x] 014 — IR roundtrip
- [x] 015 — Graph compiler diagnostics
- [x] 016 — Cycle witness
- [x] 017 — Graph import
- [x] 018 — Graph export
- [x] 019 — Critical-path analysis
- [x] 020 — Compiler regression

## Wave 03

- [x] 021 — Task state machine
- [x] 022 — Ready queue
- [x] 023 — Priority policy
- [x] 024 — Bounded concurrency
- [ ] 025 — Cancellation (partial: trusted leaf-process integration verified; native fixture verified; synchronous lifecycle drain open)
- [ ] 026 — Timeout contract (partial: trusted leaf-process integration verified; native fixture verified; synchronous lifecycle drain open)
- [x] 027 — Failure propagation
- [x] 028 — Retry policy
- [ ] 029 — Execution adapters (partial: trusted leaf-process integration verified; native fixture verified; synchronous lifecycle drain open)
- [x] 030 — Scheduler regression

## Wave 04

- [x] 031 — Agent task contract
- [x] 032 — Agent capability manifest
- [ ] 033 — Agent DAG dispatch (partial: local implementation verified)
- [x] 034 — Approval nodes
- [x] 035 — Reasoning graph contract
- [x] 036 — Proof node schema
- [x] 037 — Proof verification
- [x] 038 — Provenance records
- [ ] 039 — Symbolic adapter (partial: local implementation verified)
- [x] 040 — Agent and proof tests

## Wave 05

- [x] 041 — State schema
- [x] 042 — SQLite adapter
- [x] 043 — Transactional writes
- [x] 044 — Checkpoint format
- [x] 045 — Recovery replay
- [x] 046 — Idempotency
- [x] 047 — Crash tests
- [ ] 048 — PostgreSQL adapter
- [x] 049 — Migration tests
- [ ] 050 — Persistence acceptance

## Wave 06

- [x] 051 — Threat model
- [x] 052 — Policy engine
- [x] 053 — Capability checks
- [x] 054 — Budget reservations
- [x] 055 — Quota enforcement
- [ ] 056 — OS process isolation (partial: native fixture passed; process-tree cleanup/root provenance review open)
- [x] 057 — Filesystem isolation (dedicated immutable root fixture scope)
- [x] 058 — Network deny policy (network namespace and host-loopback fixture scope)
- [x] 059 — Audit events
- [x] 060 — Security adversarial tests

## Wave 07

- [x] 061 — Studio graph model
- [x] 062 — Interactive graph canvas
- [x] 063 — Node editor
- [x] 064 — Edge editing
- [x] 065 — Validation overlays
- [x] 066 — Timeline
- [x] 067 — Critical path view
- [x] 068 — Import/export UI
- [x] 069 — Browser E2E
- [ ] 070 — Accessibility (partial: labels/timeline, independent audit open)

## Wave 08

- [x] 071 — Rust SDK API
- [x] 072 — Python SDK
- [x] 073 — TypeScript SDK
- [x] 074 — CLI file input
- [x] 075 — CLI validation
- [x] 076 — REST schema
- [x] 077 — REST server
- [ ] 078 — MCP protocol adapter (partial: local modern stdio subset verified)
- [ ] 079 — SDK packaging (partial: npm dry run verified)
- [x] 080 — Interoperability tests

## Wave 09

- [x] 081 — Linux runtime
- [x] 082 — Windows runtime
- [ ] 083 — Android runtime (partial: aarch64 NDK cross-build verified, device execution open)
- [ ] 084 — Web/WASM runtime (partial: bounded integer ABI runtime verified)
- [x] 085 — Native build matrix
- [x] 086 — Federation manifest
- [x] 087 — Version compatibility
- [x] 088 — Public contract adapter
- [ ] 089 — Cross-repo integration tests
- [ ] 090 — Platform acceptance (partial: device and full runtime acceptance open)

## Wave 10

- [x] 091 — Benchmark fixtures
- [x] 092 — Performance baseline
- [x] 093 — Stress tests
- [ ] 094 — Fuzz tests (partial: deterministic mutation corpus verified)
- [ ] 095 — SBOM and licensing (partial: tracked-source inventory only; rights review open)
- [ ] 096 — Release reproducibility (partial: source archive verified, binary reproducibility open)
- [ ] 097 — Release candidate (partial: offline packages verified, release approval open)
- [x] 098 — Masterclass DE
- [x] 099 — Masterclass EN
- [ ] 100 — Final acceptance and release review
