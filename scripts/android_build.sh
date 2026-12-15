#!/usr/bin/env bash
set -euo pipefail
ndk="${ANDROID_NDK_HOME:-${ANDROID_NDK_LATEST_HOME:-${ANDROID_NDK_ROOT:-}}}"
if [[ -z "$ndk" && -n "${ANDROID_HOME:-}" && -d "$ANDROID_HOME/ndk" ]]; then
  ndk="$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -n 1)"
fi
linker="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang"
if [[ ! -x "$linker" ]]; then
  echo "ANDROID_BUILD_BLOCKED: preinstalled NDK linker unavailable"
  exit 1
fi
rustup target add aarch64-linux-android
CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$linker" cargo build --locked --offline --release --target aarch64-linux-android
file target/aarch64-linux-android/release/cryopg-dag | tee /tmp/cryodag-android-file.txt
grep -E 'ELF.*(ARM aarch64|ARM64|aarch64)' /tmp/cryodag-android-file.txt
echo "ANDROID_CROSS_BUILD_PASS (not device execution)"
