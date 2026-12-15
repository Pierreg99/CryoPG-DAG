# Wave 09 — platforms and federation

Prior head 525e3a9736b7586dc6bed422e8cffa46e98fd0bd verified: 97 tests plus browser. Five new federation contract tests authored. Sequential CI: Linux regression → Windows Rust native tests/build/demo → Linux cross-target checks (WASM runtime smoke, Android aarch64 cross build using preinstalled NDK). Rust target downloads only if required; no NDK or external service provisioning.

WASM ABI uses actual core analysis with bounded integer arguments, no pointer ABI; not a full browser runtime SDK. Android binary build is not device or emulator execution. Windows job covers Rust core, not the full Python security adapter. A missing toolchain is a blocker, not a passing platform.

Federation: neutral versioned manifest, permission denial, local real compiler adapter, independent contract tests. No private repository contents or names published; no actual remote consumer integration yet. 089 and full 090 acceptance remain open.

```sh
rustup target add wasm32-unknown-unknown
cargo build --manifest-path platforms/wasm/Cargo.toml --locked --offline --release --target wasm32-unknown-unknown
node scripts/wasm_smoke.mjs platforms/wasm/target/wasm32-unknown-unknown/release/cryopg_dag_wasm.wasm
bash scripts/android_build.sh
```

## First platform run and corrective action
Run [49432840196](../../actions/runs/49432840196), head ab6ae89c1b20187ccdb09582272609cfddbda900: Linux regression passed (102 tests plus browser), Windows test job 152162370685 failed two API assertions because Git checkout converted the fixture to CRLF while canonical output correctly used LF. Cross targets skipped. Fix: explicit LF fixture policy and direct CRLF file-input test with LF expected bytes. New CI required; no Windows or cross-target pass claimed yet.

## CI acceptance after CRLF repair
Run [49433110570](../../actions/runs/49433110570), head 6c7f8ebc8d413201ea648ee660afc035f8ce8af6: completed success. Linux 102 tests and browser E2E; Windows 59 Rust tests and native release/demo; actual WASM runtime smoke; Android aarch64 API 24 ELF cross-build with NDK r27d. 081, 082, 085–088 accepted within scope; 083, 084, 090 partial; 089 remote consumer integration open. No Android device execution or complete WASM API.
