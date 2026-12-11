# Rust optimization plan

This fork ("DSH Android but with Rust") moves pure, hot code paths from
Kotlin to Rust step by step, without removing any upstream feature or
permission. The Kotlin implementation always stays as the fallback until
a Rust path is verified on a real device.

## Phase 1 (done)

- App renamed to **DSH Android but with Rust** in all locales
  (`app_name` in `values`, `values-en`, `values-ru`).
  `applicationId`/package deliberately unchanged.
- New crate [`rust/dsh-core`](../rust/dsh-core): exact-semantics port of
  the pure functions in `ScreenModel.kt` —
  `ScreenDiff::of`, `LimitNotice::find`, `OutwardAction::matches`, plus
  `UiElement::line`/`content`. UTF-16 length checks and Unicode
  lower-casing match Kotlin. Unit tests mirror `ScreenModelTest.kt`.
- CI: `.github/workflows/rust.yml` runs `cargo fmt --check`,
  `cargo clippy -D warnings` and `cargo test` on changes under `rust/`.

Not yet wired into the APK: the crate is not called from Kotlin yet, so
phase 1 changes no runtime behavior.

## Phase 2: JNI wiring (done, device verification pending)

- `jni` cargo feature (`jni` crate) exporting batch-array entry points
  for `RustCore.kt`: `nativeOutwardMatches`, `nativeLimitNotice`,
  `nativeScreenDiff` (parallel ids/contents/system-flag arrays, one JNI
  crossing per screen read). Every export is total: conversion failure
  returns a sentinel and Kotlin falls back.
- Kotlin `RustCore` object loads `libdshcore.so` once, exposes
  `available`, and `ScreenDiff.of` / `LimitNotice.find` /
  `OutwardAction.matches` delegate to it, falling back to the original
  Kotlin implementations (`ofKotlin` / `findKotlin` / `matchesKotlin`)
  whenever the library is missing or a call fails. Behavior is
  identical without the `.so`.
- `rust/build-android.sh` cross-compiles `libdshcore.so` for
  `aarch64-linux-android` (API 29) with NDK r29, the same NDK as
  `native/build.sh`, into `toolchains/out/jniLibs/arm64-v8a/` next to
  the engine libraries. The binary is built from source, never
  committed. CI (`.github/workflows/rust.yml`) also cross-compiles it
  and uploads it as an artifact.
- Still pending: on-device verification (same `ScreenModelTest` cases
  through the JNI path) and a before/after timing on a large screen
  read. Until then both implementations stay.

## Later candidates

- `StableIds.assign`/`resolve` (matching loop over every element).
- Frame fingerprinting and rendering.
- Anything else that is pure and runs on every screen read.

## Building the APK with the Rust core

`app/build.gradle.kts` registers a `buildRustCore` task (runs
`rust/build-android.sh` into the jniLibs output dir). It is opt-in so
builds without cargo/NDK still work with the Kotlin fallback:

```bash
native/prebuilt.sh fetch          # libnode etc. (deletes *.so in jniLibs!)
OUT_DIR=<engineOut> js/build-engine.sh
ANDROID_NDK_HOME=<ndk-r29> ./gradlew :app:assembleRelease \
  -Pdsh.buildRust=true -Pdsh.engineOut=<engineOut>
```

Run the Gradle build after `prebuilt.sh fetch`, because fetch clears
the jniLibs directory (including a previously built `libdshcore.so`);
`buildRustCore` rebuilds it as part of `preBuild`.
