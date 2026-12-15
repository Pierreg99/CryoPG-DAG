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
