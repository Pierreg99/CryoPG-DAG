# Wave 10 — benchmark and release-candidate gates

Source delivered; final platform and release checks must pass before any acceptance claim. This is a local engineering preview, not a published release.

- Benchmark: chain sizes 100, 1,000, 10,000, one warmup, five measured samples each; p50 and nearest-rank p95 in microseconds. No fixed latency/SLA assertion.
- Stress: full default node ceiling, dense bounded graph, edge ceiling.
- Deterministic mutation corpus: 512 bounded cases; not a native coverage-guided fuzzer.
- Tracked-source inventory: SHA-1/SHA-256 per file, package metadata and limited SPDX source inventory. No external schema validation, OS/runtime/toolchain inventory or license clearance.
- Reproducibility: two normalized source tar.gz builds compared byte-for-byte, archive contents verified. Binary reproducibility not claimed.
- Candidate packaging: offline Python wheel and npm tarball, installed-wheel integration tests, no registry upload. No actual release tag or deployment.
- Masterclass: ten bilingual lessons.
- Release review: fail closed until every remaining acceptance gate has evidence.

## Reproduce

```sh
cargo test --locked --offline --all-targets
cargo run --locked --offline --release --example benchmark
python3 scripts/release_check.py /tmp/cryodag-candidate
python3 -m pip wheel --no-build-isolation --no-deps --no-index --wheel-dir /tmp/cryodag-candidate ./sdk/python
npm pack --offline --ignore-scripts --pack-destination /tmp/cryodag-candidate ./sdk/typescript
```

See RELEASE-GATE.md for remaining limitations.
