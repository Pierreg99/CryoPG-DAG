# Operational handover / Betriebsübergabe

**Engineering preview only / Nur Entwicklungsvorschau.** No production deployment, external provider execution or release is approved. Proposed maintenance owner: repository maintainer; independent security and release reviewer required. These are responsibilities, not assigned agents.

## Runbook / Betriebshandbuch

From the repository root, using an authorized local environment:

```sh
cargo test --locked --offline --all-targets
cargo build --locked --offline --release
cargo run --locked --offline -- demo
python3 -m unittest discover -s tests_py -v
node --test studio/model.test.cjs
```

For native evidence on an already provisioned authorized Linux runner:
```sh
CRYODAG_REQUIRE_NATIVE=1 cargo test --locked --offline --test native_runtime -- --nocapture
```
No permission expansion or runner policy changes if the test cannot run. A local Studio preview binds loopback only:
```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory studio
```

## Maintenance / Wartung

- Before starting: record main SHA, open PR, CI status and [Progress](PROGRESS.md). Keep [Roadmap](ROADMAP.md) as the acceptance ledger.
- On CI failure: inspect original job logs, reproduce the smallest failing test, do not claim root cause without evidence.
- Recovery: stop new admission when lifecycle state is uncertain; preserve audit records; use the SQLite reference recovery contract in [Wave 05](WAVE-05.md). Do not automatically replay unresolved running tasks.
- Rollback: review and revert the isolated feature-branch change, or close the unmerged PR. Never overwrite main or production data.
- Release: independent review of [Release Gate](RELEASE-GATE.md); no license grant, release upload or merge is implied by passing CI.

## Known gaps / Bekannte Lücken

Native fixture process-tree disappearance is verified, synchronous drain is not. PostgreSQL, integrated durable state, external MCP and federation, Android device tests, full accessibility, security, rights and SBOM review remain open. No automatic synchronization or background agent is configured by these documents.

DE: Keine unautorisierten Kosten, Rechteausweitung, privaten Veröffentlichungen oder ungeprüften Merges. EN: No unauthorized costs, privilege expansion, private publication or unchecked merges.

[Handoff](HANDOFF.md) · [Plan](PLAN.md) · [Masterclass DE](masterclass/DE.md) · [Masterclass EN](masterclass/EN.md)
