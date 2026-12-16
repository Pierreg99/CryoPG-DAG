![CryoPG DAG Omega](assets/omega.svg)

# DAG-OM · CryoPG-DAG OMEGA

[Quickstart / Schnellstart](#quickstart) · [Architecture / Architektur](docs/ADR-001.md) · [Agent profiles](docs/AGENTS.md)

## Project cockpit / Projekt-Cockpit

[![PROGRESS — Fortschritt · 80/100](assets/cta/progress.svg)](docs/PROGRESS.md) [![ROADMAP — 100 Phasen · 10 Waves](assets/cta/roadmap.svg)](docs/ROADMAP.md) [![PLAN — Entwicklungsplan](assets/cta/plan.svg)](docs/PLAN.md)

[![HANDOFF — Engineering-Übergabe](assets/cta/handoff.svg)](docs/HANDOFF.md) [![HANDOVER — Betrieb & Wartung](assets/cta/handover.svg)](docs/HANDOVER.md) [![CI EVIDENCE — Tests & Nachweise](assets/cta/ci.svg)](https://github.com/Pierreg99/DAG-OM/actions/runs/49442507247)

[![MASTERCLASS DE — Deutsche Anleitung](assets/cta/de.svg)](docs/masterclass/DE.md) [![MASTERCLASS EN — English guide](assets/cta/en.svg)](docs/masterclass/EN.md) [![RELEASE GATE — Sicherheit · Freigabe](assets/cta/security.svg)](docs/RELEASE-GATE.md)

Text navigation / Textnavigation: [PROGRESS](docs/PROGRESS.md) · [ROADMAP](docs/ROADMAP.md) · [PLAN](docs/PLAN.md) · [HANDOFF](docs/HANDOFF.md) · [HANDOVER](docs/HANDOVER.md) · [CI EVIDENCE](https://github.com/Pierreg99/DAG-OM/actions/runs/49442507247) · [MASTERCLASS DE](docs/masterclass/DE.md) · [MASTERCLASS EN](docs/masterclass/EN.md) · [RELEASE GATE](docs/RELEASE-GATE.md).


<img src="assets/core.svg" width="44" alt="Graph core"> <img src="assets/guard.svg" width="44" alt="Validation">

**DE:** Ein begrenzter deterministischer DAG-Kern für Abhängigkeitsplanung.  
**EN:** A bounded deterministic DAG core for dependency planning.

> **Engineering preview / Entwicklungsvorschau · 80/100 scoped phases accepted.** Latest verified source: `e6f96df5` ([CI 49442507247](https://github.com/Pierreg99/DAG-OM/actions/runs/49442507247)): 125 Linux test executions, 63 Windows Rust tests, four successful jobs, browser E2E, WASM runtime and Android cross-build. Native Rust filesystem/network and eventual fixture process-tree cleanup verified. No general untrusted-code certification, synchronous descendant drainage, Android device test or production release. [Evidence / Nachweise](docs/PROGRESS.md).

## Quickstart

Requires Rust 1.75+ and Cargo. No third-party Rust dependencies.

```sh
cargo test --locked --offline --all-targets
cargo run --locked --offline -- demo
```

The demo prints an execution *plan*, not task results.

```mermaid
flowchart LR
  A[Analyze] --> B[Build]
  B --> C[Test]
  C --> D[Review]
```

## Engineering contract

- Edge direction: prerequisite → dependent.
- Invalid IDs, duplicates, unknown endpoints and self-edges rejected; longer cycles detected at compile time.
- Lexicographic ready queue, iterative Kahn algorithm, no partial plan on cycles.
- Default ceilings: 10,000 nodes, 50,000 edges; configurable by trusted caller.
- No shell execution, network, credentials or external model calls in this wave.

## Graph IR v1 / Compiler

<img src="assets/compiler.svg" width="56" alt="Compiler">

[**IR specification**](docs/IR-V1.md) · [**Example**](examples/diamond.dag) · [**Wave 02 evidence**](docs/WAVE-02.md)

```sh
cargo run --locked --offline -- canonical < examples/diamond.dag
cargo run --locked --offline -- critical < examples/diamond.dag
```

Versioned UTF-8 records, bounded import/export, deterministic canonical form, closed cycle witness and weighted critical path. No execution.

```mermaid
flowchart LR
  A[IR v1] --> B[Schema + limits]
  B --> C[Graph compiler]
  C --> D[Canonical export]
  C --> E[Critical path]
  B --> F[Diagnostic]
```

## Scheduler / Runtime

<img src="assets/scheduler.svg" width="56" alt="Scheduler">

[**Wave 03 contract / evidence**](docs/WAVE-03.md) · [**Runtime tests**](tests/scheduler.rs)

Deterministic priority queue, bounded leases, dependency failure propagation, retry delays and trusted in-process parallel callbacks. In-process cancellation is acknowledgement-based; the Linux process adapter additionally kills direct children on cancellation/deadline. Native fixture descendant disappearance is verified, not synchronous process-tree drainage.

```mermaid
flowchart LR
  P[Pending] --> R[Running]
  R --> S[Succeeded]
  R --> F[Failed]
  R --> C[Cancelled]
  R --> P
  P --> B[Blocked]
```

## Agent & Proof DAG

[**Wave 04 contract**](docs/WAVE-04.md) · [**Agent source**](src/agent.rs) · [**Proof source**](src/proof.rs)

Typed local capabilities, explicit approval dependencies and a finite symbolic verifier with provenance. No live agent providers or external symbolic engine integration claimed.

```mermaid
flowchart LR
  A[Approval] --> B[Capability checked work]
  C[Trusted axioms] --> D[Rule verification]
  D --> E[Provenance]
```

## Persistent Memory

[**SQLite reference adapter**](memory/store.py) · [**Recovery contract**](docs/WAVE-05.md)

```sh
python3 -m unittest discover -s tests_py -v
```

Local transactional event journal, deterministic checkpoint, recovery replay and crash tests. Rust scheduler wiring and PostgreSQL remain open.

## Security & Budget

[**Threat model**](docs/WAVE-06.md) · [**Policy and process adapter**](security/runtime.py)

Explicit capability and approval checks, atomic budget reservations, bounded audit and trusted Linux process cancellation. Native isolation is denied when required and unavailable. The opt-in [namespace adapter](docs/NATIVE-ISOLATION.md) passed its dedicated root/network fixture; no untrusted-code sandbox certification. [Rust process runtime](docs/PROCESS-RUNTIME.md) passed eight direct-child tests in [run 49437302689](../../actions/runs/49437302689); direct Rust namespace fixture tests passed in [run 49442507247](https://github.com/Pierreg99/DAG-OM/actions/runs/49442507247). General process-tree drainage and independent review remain open.

## DAG Studio

[**Open Studio source**](studio/index.html) · [**Studio guide**](docs/WAVE-07.md)

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory studio
```

Local graph workspace: add/edit/remove nodes and edges, view SVG and accessible timeline, validate cycles and export canonical IR. No task execution.

## SDK / REST / MCP

[**Local interface guide**](docs/WAVE-08.md) · [**OpenAPI v1**](docs/openapi-v1.json) · [**Python SDK**](sdk/python) · [**TypeScript SDK**](sdk/typescript)

Read-only interfaces use the compiled Rust core. Local REST is loopback-only. MCP implements a bounded stateless 2026-07-28 stdio subset, not a certified general server.

## Native targets & Federation

[**Platform guide**](docs/WAVE-09.md) · [**Neutral federation manifest**](federation/manifest.json) · [**WASM ABI**](platforms/wasm)

Sequential Linux, Windows and cross-target checks. Local contract adapter only; native device and remote consumer acceptance remain separate gates.

## Benchmark & Release Candidate

[**Benchmark and packaging guide**](docs/WAVE-10.md) · [**Release gate**](docs/RELEASE-GATE.md)

Bounded benchmark, stress/mutation tests, deterministic source archive and source inventory. Offline SDK candidate packages only. Full security, licensing and release acceptance remain open.

## Progress / Fortschritt

![80 of 100 phases accepted; 20 partial or open](assets/cta/status.svg)

| Wave | Scope / Bereich | Accepted / Abgenommen |
|---|---|---:|
| 01 | Graph core | 10/10 |
| 02 | Graph IR | 10/10 |
| 03 | Scheduler | 7/10 |
| 04 | Agent & proof | 8/10 |
| 05 | Persistence | 8/10 |
| 06 | Security | 9/10 |
| 07 | Studio | 9/10 |
| 08 | SDK / MCP | 8/10 |
| 09 | Platforms | 6/10 |
| 10 | Release | 5/10 |

Formal phase acceptance remains separate from individual passing tests. [Detailed progress](docs/PROGRESS.md) · [Remaining work](docs/PLAN.md) · [Handoff](docs/HANDOFF.md) · [Handover](docs/HANDOVER.md).

## Security and license / Sicherheit und Lizenz

The release gate is blocked. No project license is assigned in the repository; public visibility is not a license grant. / Die Release-Freigabe bleibt blockiert. Öffentliche Sichtbarkeit ist keine Lizenzfreigabe. No automatic merges, deployments or paid provider calls. / Keine automatischen Merges, Deployments oder nicht autorisierten kostenpflichtigen Aufrufe.

## Status / Stand

See [architecture decision](docs/ADR-001.md), [100-phase roadmap](docs/ROADMAP.md) and [Wave 01 evidence](docs/WAVE-01.md). See [release gate](docs/RELEASE-GATE.md) for limitations; external integrations remain unverified.
