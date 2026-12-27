# Glint for Android (Kotlin)

Experimental native Android client for Glint written in Kotlin with Jetpack Compose, AGSL shaders, Haze backdrop blur, AndroidX Media3 ExoPlayer, and Navigation 3.

It does not use Rust or JNI. The Yandex Music API, AES-128-CTR stream decryption, offline downloads, lyrics sync, and hardware audio playback all run directly in Kotlin and Media3, keeping the release APK under 5 MB. It uses the `io.github.orphytype.glint.experimental` package ID (`Glint Exp`) so it installs alongside the RUNE Android build.

## Prerequisites

- JDK 17+ (`JAVA_HOME`)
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
