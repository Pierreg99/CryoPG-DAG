# OMEGA — 100 prioritized phases

20 domains, 10 sequential waves. Each phase requires artifact evidence and applicable test evidence. Wave 01 accepted on its tested tree (13 tests, release build, demo; run 49420885806). Wave 02 accepted (30 tests, release and CLI checks; run 49421726752). Wave 03 scheduler source delivered for CI; full hard timeout/cancellation and process isolation remain open. Waves 04–10 remain planned. Each wave depends on the preceding wave's acceptance; no concurrent provider workloads by default.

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

- [ ] 021 — Task state machine
- [ ] 022 — Ready queue
- [ ] 023 — Priority policy
- [ ] 024 — Bounded concurrency
- [ ] 025 — Cancellation
- [ ] 026 — Timeout contract
- [ ] 027 — Failure propagation
- [ ] 028 — Retry policy
- [ ] 029 — Execution adapters
- [ ] 030 — Scheduler regression

## Wave 04

- [ ] 031 — Agent task contract
- [ ] 032 — Agent capability manifest
- [ ] 033 — Agent DAG dispatch
- [ ] 034 — Approval nodes
- [ ] 035 — Reasoning graph contract
- [ ] 036 — Proof node schema
- [ ] 037 — Proof verification
- [ ] 038 — Provenance records
- [ ] 039 — Symbolic adapter
- [ ] 040 — Agent and proof tests

## Wave 05

- [ ] 041 — State schema
- [ ] 042 — SQLite adapter
- [ ] 043 — Transactional writes
- [ ] 044 — Checkpoint format
- [ ] 045 — Recovery replay
- [ ] 046 — Idempotency
- [ ] 047 — Crash tests
- [ ] 048 — PostgreSQL adapter
- [ ] 049 — Migration tests
- [ ] 050 — Persistence acceptance

## Wave 06

- [ ] 051 — Threat model
- [ ] 052 — Policy engine
- [ ] 053 — Capability checks
- [ ] 054 — Budget reservations
- [ ] 055 — Quota enforcement
- [ ] 056 — OS process isolation
- [ ] 057 — Filesystem isolation
- [ ] 058 — Network deny policy
- [ ] 059 — Audit events
- [ ] 060 — Security adversarial tests

## Wave 07

- [ ] 061 — Studio graph model
- [ ] 062 — Interactive graph canvas
- [ ] 063 — Node editor
- [ ] 064 — Edge editing
- [ ] 065 — Validation overlays
- [ ] 066 — Timeline
- [ ] 067 — Critical path view
- [ ] 068 — Import/export UI
- [ ] 069 — Browser E2E
- [ ] 070 — Accessibility

## Wave 08

- [ ] 071 — Rust SDK API
- [ ] 072 — Python SDK
- [ ] 073 — TypeScript SDK
- [ ] 074 — CLI file input
- [ ] 075 — CLI validation
- [ ] 076 — REST schema
- [ ] 077 — REST server
- [ ] 078 — MCP protocol adapter
- [ ] 079 — SDK packaging
- [ ] 080 — Interoperability tests

## Wave 09

- [ ] 081 — Linux runtime
- [ ] 082 — Windows runtime
- [ ] 083 — Android runtime
- [ ] 084 — Web/WASM runtime
- [ ] 085 — Native build matrix
- [ ] 086 — Federation manifest
- [ ] 087 — Version compatibility
- [ ] 088 — Public contract adapter
- [ ] 089 — Cross-repo integration tests
- [ ] 090 — Platform acceptance

## Wave 10

- [ ] 091 — Benchmark fixtures
- [ ] 092 — Performance baseline
- [ ] 093 — Stress tests
- [ ] 094 — Fuzz tests
- [ ] 095 — SBOM and licensing
- [ ] 096 — Release reproducibility
- [ ] 097 — Release candidate
- [ ] 098 — Masterclass DE
- [ ] 099 — Masterclass EN
- [ ] 100 — Final acceptance and release review
