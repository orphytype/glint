<div align="center">

<img src="../assets/glint.png" width="88" alt="Glint Exp">

# Glint for Android (Kotlin)

Experimental native Android client for Glint (`Glint Exp`), built with Kotlin, Jetpack Compose, AGSL shaders, Haze backdrop blur, AndroidX Media3 ExoPlayer, and Navigation 3.

<img src="../assets/readme/header-flourish.svg" width="680" alt="">

<p>
  <a href="https://github.com/orphytype/glint/releases/latest/download/Glint-0.20.3-android-native.apk"><img src="https://img.shields.io/badge/Download-Glint--0.20.3--android--native.apk-7F52FF?style=for-the-badge&logo=android&logoColor=white&labelColor=14171d" alt="Download Native Android APK"></a>
  <a href="../README.md"><img src="https://img.shields.io/badge/Main%20README-Desktop%20%26%20RUNE-1f232b?style=for-the-badge&labelColor=14171d" alt="Back to main README"></a>
</p>

</div>

## Overview

This client does not use Rust or JNI. The Yandex Music API, AES-128-CTR stream decryption, offline downloads, line-synced and word-synced lyrics, Dynamic Island notifications, and hardware audio playback all run directly in Kotlin and Media3 ExoPlayer, keeping the release APK around 3.7 MB.

It uses the `io.github.orphytype.glint.experimental` package ID (`Glint Exp`) so it installs side by side with the RUNE Android build without overwriting data.

## Highlights

- **Playback and audio**: Media3 ExoPlayer with background service, lock-screen media controls, hardware equalizer, gapless queue management, swipe-to-remove queue items, and waveform seeking.
- **Native visual polish**: AGSL fluted-glass Home wave shader, Haze real-time backdrop blur under the mini-player and floating buttons, smooth spring-driven player sheet, and top Dynamic Island notifications with swipe dismiss and live download progress.
- **Offline downloads**: quality picker (Saver, Balanced, Lossless) before downloading, automatic online/offline detection, deduplicated Tracks/Albums/Artists library, and a live queue with per-track retry and cancel controls.
- **Discovery and curation**: My Wave presets and seed stations, Explore editorial shelves, Search with history, artist and track dislikes, AI track filtering, and FckCensor support.

<p align="center"><img src="../assets/readme/divider-fluted.svg" width="760" alt=""></p>

## Prerequisites

- JDK 17 or newer (`JAVA_HOME`)
- Android SDK (`ANDROID_HOME`) with API 37.2 platform (`platforms;android-37.2`) and `build-tools;37.0.0`

## Building

Debug APK:

```powershell
cd android
.\gradlew.bat assembleDebug
```

Release APK (outputs `android/app/build/outputs/apk/release/app-release.apk`):

```powershell
cd android
.\gradlew.bat assembleRelease
```

On Linux or macOS, run `./gradlew assembleRelease` instead.

To sign a release build, set `GLINT_ANDROID_KEYSTORE`, `GLINT_ANDROID_STORE_PASS`, `GLINT_ANDROID_KEY_ALIAS`, and `GLINT_ANDROID_KEY_PASS` in the environment before running Gradle. Without them, Gradle falls back to the debug keystore.

<p align="center"><img src="../assets/readme/footer-signoff.svg" width="680" alt=""></p>
