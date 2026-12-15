# Masterclass EN — Lesson 01

A DAG is a directed graph without cycles. A → B means A must be planned before B. Kahn's algorithm counts incoming edges, selects a ready node and decrements its dependents' counts. The ordered ready set makes output reproducible.

## Practice

1. Prepare Rust and Cargo.
2. Run cargo test --locked --offline --all-targets.
3. Run cargo run --locked --offline -- demo.
4. Compare the diamond and cycle tests in tests/graph.rs.

The graph builder may contain longer cycles before compile(). A cycle never returns a partial plan. A plan is neither task execution nor security approval. Graph size limits are not an OS sandbox.

## Lesson 02 — Graph IR and critical path

CRYODAG 1 is a versioned UTF-8 line format. Nodes have positive integer durations and precede edges. Canonical export sorts IDs and edges. Errors identify lines or return a closed cycle witness. Import is capped at 16 MiB.

Exercise: `cargo run --locked --offline -- critical < examples/diamond.dag`. Expected duration 8, path a → b → d. This is a dependency-only model with unlimited resources, not measured execution time. CI evidence: run 49421726752, 30 tests passed. [Specification](../IR-V1.md).

## Lesson 03 — Scheduler

A lease retains its slot until acknowledged completion. Priority is descending; ties use ascending IDs. Failures block descendants; retries are bounded. Timeouts and cancellation do not terminate arbitrary threads. The trusted callback adapter runs real threads and joins them. No OS sandbox. Exercise: `cargo test --locked --offline --test scheduler`. CI evidence: run 49430987192, 43 tests passed; hard termination and OS isolation remain open.

## Lesson 04 — Agent and proof graphs

Every work task needs an allowed capability and a direct approval predecessor. Approval is checked again before the callback. Proofs use trusted axioms and explicit Horn rules; each derivation requires exactly its verified premises. Provenance stores the rule and parent nodes. No external agent or general theorem prover. Exercise: `cargo test --locked --offline --test agent_proof`.

## Lesson 05 — Persistent state

SQLite commits a state transition and event in one transaction. Revision checks reject stale writes; identical events are idempotent. A checkpoint includes a SHA-256 checksum. Recovery compares replay with stored state; running tasks remain unresolved and are not automatically restarted. Exercise: `python3 -m unittest discover -s tests_py -v`. Rust integration and PostgreSQL remain open.

## Lesson 06 — Security boundaries

Only fixed approved actions may start. Atomic reservations bound modeled cost and concurrency. The Linux adapter terminates trusted process groups at deadlines; it is not an OS sandbox. Required isolation is denied rather than degraded. Exercise: `python3 -m unittest discover -s tests_py -v`.

## Lesson 07 — DAG Studio

Run `python3 -m http.server 8000 --bind 127.0.0.1 --directory studio`. Edit nodes and edges, inspect the timeline and export CRYODAG 1. The editor bounds graph size and executes no tasks. Cycles or invalid imports are rejected. Browser check: `python3 scripts/browser_smoke.py`.

## Lesson 08 — SDK and interfaces

The SDKs use the actual compiled Rust core. REST is loopback-only and read-only. MCP uses per-request versioned metadata and exposes only dag_analyze. No external service or complete protocol certification. Reproduction commands are in `docs/WAVE-08.md`.

## Lesson 09 — Platforms and federation

Platform checks run sequentially. A small WASM ABI calls the Rust core; an Android cross-build does not replace device execution. The neutral federation manifest validates versions and permits only graph analysis. Commands: `docs/WAVE-09.md`.

## Lesson 10 — Benchmark and release acceptance

Measure five samples per graph size with `cargo run --locked --offline --release --example benchmark`. Run stress and mutation tests. Generate two identical source archives; the SBOM covers tracked sources only. A green test run does not replace rights review, OS isolation or production acceptance. Open gates are in `docs/RELEASE-GATE.md`.

## Verified checkpoint

Run 49433457466: 106 Linux tests, 63 Windows Rust tests, browser, WASM, Android cross-build and offline packaging passed. 78 phases accepted within documented scope. No production release approval. [Evidence](../WAVE-10.md).
