# Glint for Android (Kotlin + Jetpack Compose)

Native Android frontend for Glint built with Kotlin, Jetpack Compose, AGSL shaders, Haze backdrop blur, AndroidX Media3, and Navigation 3 on top of the shared Rust `glint-core` engine (`crates/glint-ffi` via UniFFI).

## Prerequisites

- JDK 17+ (`JAVA_HOME`)
- Android SDK (`ANDROID_HOME`) with API 37.2 platform and NDK 27+ or 30+
- Rust toolchain with Android targets:
  ```bash
  rustup target add aarch64-linux-android armv7-linux-androideabi
  cargo install cargo-ndk --locked
  ```

## Build steps

1. Compile `libglint_ffi.so` for `arm64-v8a` and `armeabi-v7a` and generate Kotlin UniFFI bindings:
   - Windows PowerShell:
     ```powershell
     .\scripts\build-android-rust.ps1 -Profile release
     ```
   - macOS / Linux:
     ```bash
     ./scripts/build-android-rust.sh release
     ```
   For faster local iteration, pass `debug` instead of `release`. For an `x86_64` emulator, add `x86_64` to the ABI list and pass `-Pglint.abis=x86_64` to Gradle.

2. Build the APK with Gradle:
   ```powershell
   cd android
   .\gradlew.bat assembleDebug
   ```
   Or for a signed release build (requires `GLINT_ANDROID_KEYSTORE`, `GLINT_ANDROID_STORE_PASS`, `GLINT_ANDROID_KEY_ALIAS`, `GLINT_ANDROID_KEY_PASS`):
   ```powershell
   cd android
   .\gradlew.bat assembleRelease
   ```
