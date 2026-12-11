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

## Phase 2: JNI wiring

The app already loads native libraries (`NodeRuntime.kt` loads
`c++_shared`, `node`, `dshengine`), and `native/build.sh` builds the
engine with a downloaded toolchain. Wiring `dsh-core` in safely:

1. Add the `jni` crate (or hand-written `extern "C"` JNI signatures to
   keep dependencies at zero) behind a `jni` cargo feature, exporting
   e.g. `Java_io_github_jackwener_dsh_core_capability_RustCore_nativeOutwardMatches`
   and a batch diff entry point that takes parallel arrays
   (ids, contents, system flags, package names) to avoid per-element
   JNI crossings.
2. Cross-compile for `aarch64-linux-android` with the same NDK the
   engine build uses (`native/build.sh`, `toolchains/out`), producing
   `libdshcore.so` into `app/src/main/jniLibs/arm64-v8a/`.
3. Kotlin side: a `RustCore` object that tries
   `System.loadLibrary("dshcore")` once, exposes `available: Boolean`,
   and `ScreenModel` calls it only when available, falling back to the
   existing Kotlin code otherwise. Keep both implementations until the
   Rust path is device-verified.
4. Add a Gradle task (or extend `native/build.sh`) so release builds
   rebuild the `.so` from source instead of committing a binary.
5. Verify on device: same `ScreenModelTest` cases through the JNI path,
   plus a before/after timing on a large screen read.

## Later candidates

- `StableIds.assign`/`resolve` (matching loop over every element).
- Frame fingerprinting and rendering.
- Anything else that is pure and runs on every screen read.
