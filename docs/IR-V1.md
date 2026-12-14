# CRYODAG 1 — interchange contract

UTF-8, max 16 MiB per import/export; header exactly CRYODAG 1.
Each record has three single-space-separated tokens: node ID DURATION or edge FROM TO.
All nodes precede edges; IDs follow the core ASCII rules; duration is a positive u64 decimal in caller-selected consistent units.
Duplicate nodes/edges, unknown endpoints, self edges, cycles, unknown versions and malformed lines fail closed.
Input accepts LF/CRLF and optional final newline. Output sorts nodes and (from,to) edges lexically, normalizes decimal values and uses LF with final newline. No JSON compatibility is claimed.
Default 10,000 nodes, 50,000 edges; limits come from trusted caller, not from IR.
Cycle diagnostic returns a closed directed path; graph validation errors report line numbers.
Critical path is a dependency-only lower bound under unlimited parallel capacity, not a scheduler estimate. Checked u64 addition; ties use lexical immediate predecessor then lexical endpoint.
Read/write APIs accept caller-owned streams; CLI reads stdin and writes stdout, never selects file paths or executes tasks.

```sh
cargo run --locked --offline -- canonical < examples/diamond.dag
cargo run --locked --offline -- critical < examples/diamond.dag
```

Wave 02 source preview: CI acceptance pending.
