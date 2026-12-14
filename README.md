![CryoPG DAG Omega](assets/omega.svg)

# CryoPG-DAG OMEGA

[**Quickstart / Schnellstart**](#quickstart) · [**Roadmap 100**](docs/ROADMAP.md) · [**Masterclass DE**](docs/masterclass/DE.md) · [**Masterclass EN**](docs/masterclass/EN.md) · [**Agent profiles**](docs/AGENTS.md) · [**CI**](../../actions)

<img src="assets/core.svg" width="44" alt="Graph core"> <img src="assets/guard.svg" width="44" alt="Validation">

**DE:** Ein begrenzter deterministischer DAG-Kern für Abhängigkeitsplanung.  
**EN:** A bounded deterministic DAG core for dependency planning.

> Wave 01 engineering preview. Source and tests are provided; runtime acceptance requires a successful build/test report. No task execution, sandbox, external provider or production release is claimed.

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

## Status / Stand

See [architecture decision](docs/ADR-001.md), [100-phase roadmap](docs/ROADMAP.md) and [Wave 01 evidence](docs/WAVE-01.md). Future integrations use versioned contracts; none are currently active.
