# Release gate — OMEGA engineering preview

No release, tag, deployment or merge is authorized by this document.

| Gate | State after CI 49442507247 |
|---|---|
| Rust/Python/Node/browser regression | PASS: 125 Linux test executions and browser |
| Windows/WASM/Android | PASS: 63 Windows Rust tests, WASM runtime and Android cross-build; Android device runtime remains open |
| Native sandbox, filesystem/network deny | PARTIAL: dedicated root/network and eventual fixture descendant disappearance verified; synchronous drainage, root provenance and independent review open |
| Rust process/persistence integration and PostgreSQL | PARTIAL: trusted leaf-process runtime and native bridge fixture verified; durable persistence and PostgreSQL open |
| External MCP conformance and real cross-repository consumers | open |
| Independent accessibility/security audit | open |
| Source packaging and benchmark | PASS: benchmark, deterministic source archive and offline packages; no publication |
| Full SBOM, binary reproducibility and license clearance | open |
| Final acceptance | blocked until unresolved gates are verified |

No project license is assigned here. Public source visibility is not a license grant. Source SBOM metadata license does not license the underlying code.

Release authority must review exact head, CI, security and rights before any publication.

Verified source revision: `e6f96df5654b431db284f31fc60aac38b628b7c3`. [Progress](PROGRESS.md). See [Wave 10 evidence](WAVE-10.md). Final release gate remains blocked.
