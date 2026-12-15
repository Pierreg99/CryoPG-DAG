# Wave 02 evidence ledger

Base: 771c4db63e1f7eb0d1253a825f3f5768992cd776 (Wave 01 accepted; matching tested tree).
All phases below are source-delivered, not runtime-accepted. New CI must verify the exact PR head.

| Phase | Artifact |
|---|---|
| 011 | CRYODAG 1 header / Ir |
| 012 | canonical() |
| 013 | parse() and limits |
| 014 | canonical and stream roundtrip tests |
| 015 | typed line errors |
| 016 | iterative closed cycle witness |
| 017 | bounded read / stdin |
| 018 | write / stdout |
| 019 | checked weighted critical path |
| 020 | 17 new IR tests plus existing regression |

No external dependencies, model calls, task execution or merge. Next gate: green regression, release and CLI smoke tests.

## CI acceptance
Run [49421726752](../../actions/runs/49421726752), head 946429a88838805066a992cbbb5d0397098b8d08, job 152123604658: 30 tests passed, zero failed, release build, demo, canonical and critical CLI comparisons passed. Main merge db7c4fcd53eaee8590dc0abd919d421e813f1155 contains the tested tree. Linux Rust 1.100.1 only. Phases 011–020 accepted for their scope.
