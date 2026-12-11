#!/usr/bin/env bash
# Cross-compile libdshcore.so (arm64-v8a) from rust/dsh-core and place it
# where the app packaging picks native libraries up.
#
#   ANDROID_NDK_HOME=~/android-ndk-r29 rust/build-android.sh [out-dir]
#
# Default out-dir: toolchains/out/jniLibs/arm64-v8a (next to the engine
# libs from native/prebuilt.sh). The .so is built from source, never
# committed.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"
NDK="${ANDROID_NDK_HOME:-${NDK:-$HOME/android-ndk-r29}}"
OUT="${1:-$REPO/../toolchains/out/jniLibs/arm64-v8a}"
API=29
TRIPLE=aarch64-linux-android
CLANG="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/${TRIPLE}${API}-clang"

[ -x "$CLANG" ] || { echo "NDK clang not found: $CLANG (set ANDROID_NDK_HOME)" >&2; exit 1; }
command -v cargo >/dev/null || { echo "cargo not found" >&2; exit 1; }
rustup target list --installed | grep -qx "$TRIPLE" || rustup target add "$TRIPLE"

export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CLANG"
export CC_aarch64_linux_android="$CLANG"

cd "$HERE/dsh-core"
cargo build --release --features jni --target "$TRIPLE"
mkdir -p "$OUT"
cp "target/$TRIPLE/release/libdshcore.so" "$OUT/libdshcore.so"
echo "$OUT/libdshcore.so"
