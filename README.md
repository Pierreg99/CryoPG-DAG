![CryoPG DAG Omega](assets/omega.svg)

# CryoPG-DAG OMEGA

[**Quickstart / Schnellstart**](#quickstart) · [**Roadmap 100**](docs/ROADMAP.md) · [**Masterclass DE**](docs/masterclass/DE.md) · [**Masterclass EN**](docs/masterclass/EN.md) · [**Agent profiles**](docs/AGENTS.md) · [**CI**](../../actions)

<img src="assets/core.svg" width="44" alt="Graph core"> <img src="assets/guard.svg" width="44" alt="Validation">

**DE:** Ein begrenzter deterministischer DAG-Kern für Abhängigkeitsplanung.  
**EN:** A bounded deterministic DAG core for dependency planning.

> Wave 02 engineering preview. Wave 01 passed 13 tests, release build and demo in [CI run 49420885806](../../actions/runs/49420885806). Wave 02 runtime acceptance is pending. No task execution, sandbox, external provider or production release is claimed.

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

## Status / Stand

See [architecture decision](docs/ADR-001.md), [100-phase roadmap](docs/ROADMAP.md) and [Wave 01 evidence](docs/WAVE-01.md). Future integrations use versioned contracts; none are currently active.
