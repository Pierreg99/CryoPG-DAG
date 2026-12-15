# Wave 10 — benchmark and release-candidate gates

CI verified benchmark and candidate packaging at the checkpoint below; final release gates remain open. This is a local engineering preview, not a published release.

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

## Verified CI checkpoint — 2026-12-15

Tested code head: `3ab1532f5cf113dbf35b9635f65508f0ac20c2f8`. [Run 49433457466](https://github.com/Pierreg99/CryoPG-DAG/actions/runs/49433457466): all four jobs passed. Main merge `399ac42effa34c17d8cd260772565e5b88b02c0c` has the identical tested tree. This evidence refers to that exact source revision.

- Linux job 152164206886: 63 Rust + 24 Python + 8 Studio Node + 9 Python SDK + 2 Node SDK = 106 passing test executions, zero failures; STUDIO_BROWSER_PASS.
- Windows job 152164423066: 63 Rust tests, release build and native CLI demo passed.
- Platform job 152164759683: WASM_RUNTIME_PASS and ANDROID_CROSS_BUILD_PASS (not device execution).
- Release job 152164954419: benchmark, deterministic source archive, offline wheel/npm pack, wheel installation and 9 repeated SDK tests passed (not counted again).
- Source archive: 79 tracked files; SHA-256 fba042913933598011c3f639d921e2db9d00a53faef891d44aaf94dc07f46222.
- Wheel SHA-256 1504521565dd51ba7b2888ff974dd11ab3e58b8f41e073cda2a884dcff194d33; npm archive SHA-256 6257c9c976347aa1f3159df6a52e398e3d72599c9278b4d0d427368994ebe131.

| Chain nodes | p50 µs | p95 nearest-rank µs |
|---:|---:|---:|
| 100 | 222 | 339 |
| 1000 | 1988 | 2300 |
| 10000 | 24181 | 24759 |

Five measured samples per size on CI hardware; no SLA. Mutation tests are not coverage-guided fuzzing. Source archive reproducibility is not binary reproducibility. Candidate packages are not published. Full license review, SBOM, device runtime, native sandbox and independent reviews remain open.
