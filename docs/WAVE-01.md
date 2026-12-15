# Wave 01 — Evidence ledger

Baseline main: d4b4c44902fd62e815c755e06e6eb98a3def04e1.
This record identifies delivered source, not a passing build. Local rustc/cargo unavailable during authoring. CI results must be checked against the PR head.

| Phase | Artifact | Status |
|---|---|---|
| 001 | repository baseline, feature branch | baseline inspected; branch created |
| 002 | Cargo.toml, lockfile | source provided; build pending |
| 003 | Graph, Limits | source provided |
| 004 | node ID validation | source provided; tests pending |
| 005 | edge validation | source provided; tests pending |
| 006 | bounded graph | source provided; tests pending |
| 007 | deterministic topological compilation | source provided; tests pending |
| 008 | cycle rejection | source provided; tests pending |
| 009 | CLI demo | source provided; tests pending |
| 010 | regression CI, DE/EN docs, visual assets | configured; runner evidence pending |

No runtime acceptance claimed. Next gate: offline Cargo test and release build, then graph IR. No automatic merge.

## Subsequent CI acceptance
Run [49420885806](../../actions/runs/49420885806), head 6cb4130ac724c838178c3876ffecb1e53a88c3f4, job 152120678901: 13 passed, 0 failed (2 CLI + 11 graph), release build and CLI demo succeeded. Rust 1.100.1. Main merge 771c4db63e1f7eb0d1253a825f3f5768992cd776 has the same tree as the tested head. Phases 001–010 accepted for their scoped artifacts; no cross-platform or MSRV certification.
