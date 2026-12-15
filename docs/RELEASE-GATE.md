# Release gate — OMEGA engineering preview

No release, tag, deployment or merge is authorized by this document.

| Gate | State before final CI |
|---|---|
| Rust/Python/Node/browser regression | previous Linux evidence available; new head pending |
| Windows/WASM/Android | exact platform run evidence required |
| Native sandbox, filesystem/network deny | open |
| Rust process/persistence integration and PostgreSQL | open |
| External MCP conformance and real cross-repository consumers | open |
| Independent accessibility/security audit | open |
| Source packaging and benchmark | CI pending |
| Full SBOM, binary reproducibility and license clearance | open |
| Final acceptance | blocked until unresolved gates are verified |

No project license is assigned here. Public source visibility is not a license grant. Source SBOM metadata license does not license the underlying code.

Release authority must review exact head, CI, security and rights before any publication.
