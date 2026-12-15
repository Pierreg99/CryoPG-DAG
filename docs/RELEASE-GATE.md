# Release gate — OMEGA engineering preview

No release, tag, deployment or merge is authorized by this document.

| Gate | State after CI 49433457466 |
|---|---|
| Rust/Python/Node/browser regression | PASS: 106 Linux test executions and browser |
| Windows/WASM/Android | PASS: 63 Windows Rust tests, WASM runtime and Android cross-build; Android device runtime remains open |
| Native sandbox, filesystem/network deny | PARTIAL: dedicated root/network fixture verified; process-tree cleanup, root provenance and independent review open |
| Rust process/persistence integration and PostgreSQL | PARTIAL: trusted leaf-process runtime verified; native bridge candidate CI, durable persistence and PostgreSQL open |
| External MCP conformance and real cross-repository consumers | open |
| Independent accessibility/security audit | open |
| Source packaging and benchmark | PASS: benchmark, deterministic source archive and offline packages; no publication |
| Full SBOM, binary reproducibility and license clearance | open |
| Final acceptance | blocked until unresolved gates are verified |

No project license is assigned here. Public source visibility is not a license grant. Source SBOM metadata license does not license the underlying code.

Release authority must review exact head, CI, security and rights before any publication.

Verified source revision: `3ab1532f5cf113dbf35b9635f65508f0ac20c2f8`. See [Wave 10 evidence](WAVE-10.md). Final release gate remains blocked.
