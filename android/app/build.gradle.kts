import java.io.File
import org.gradle.api.DefaultTask
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.RegularFileProperty
import org.gradle.api.tasks.InputFile
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.TaskAction

abstract class CopyReleaseNotesTask : DefaultTask() {
    @get:InputFile
    abstract val sourceFile: RegularFileProperty

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun copy() {
        val out = outputDir.get().asFile
        out.mkdirs()
        sourceFile.get().asFile.copyTo(File(out, "release-notes.md"), overwrite = true)
    }
}

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
}

fun readCargoVersion(): Pair<String, Int> {
    val cargoToml = rootProject.file("../Cargo.toml")
    val versionLine = if (cargoToml.isFile) {
        cargoToml.readLines().firstOrNull { it.trimStart().startsWith("version = \"") }
    } else null
    val ver = versionLine?.substringAfter('"')?.substringBefore('"') ?: "0.19.0"
    val parts = ver.substringBefore('-').split('.').map { it.toIntOrNull() ?: 0 }
    val major = parts.getOrElse(0) { 0 }
    val minor = parts.getOrElse(1) { 19 }
    val patch = parts.getOrElse(2) { 0 }
    return ver to (major * 10000 + minor * 100 + patch)
}

val (glintVersionName, glintVersionCode) = readCargoVersion()

android {
    namespace = "io.github.orphytype.glint"
    compileSdk {
        version = release(37) {
            minorApiLevel = 2
        }
    }

    defaultConfig {
        applicationId = "io.github.orphytype.glint.experimental"
        minSdk = 26
        targetSdk = 36
        versionCode = glintVersionCode
        versionName = "$glintVersionName-exp"
        resValue("string", "app_name", "Glint Exp")
    }

    signingConfigs {
        create("release") {
            val ksPath = System.getenv("GLINT_ANDROID_KEYSTORE")
            if (!ksPath.isNullOrBlank() && File(ksPath).isFile) {
                storeFile = File(ksPath)
                storePassword = System.getenv("GLINT_ANDROID_STORE_PASS") ?: ""
                keyAlias = System.getenv("GLINT_ANDROID_KEY_ALIAS") ?: "glint"
                keyPassword = System.getenv("GLINT_ANDROID_KEY_PASS") ?: storePassword
            }
        }
    }

    buildTypes {
        debug {
            isMinifyEnabled = false
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            val relSigning = signingConfigs.getByName("release")
            signingConfig = if (relSigning.storeFile != null) {
                relSigning
            } else {
                signingConfigs.getByName("debug")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
        resValues = true
    }

    packaging {
        jniLibs {
            useLegacyPackaging = false
        }
        resources {
            excludes += setOf(
                "/META-INF/{AL2.0,LGPL2.1}",
                "META-INF/versions/9/OSGI-INF/MANIFEST.MF",
            )
        }
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)

    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.compose.foundation)
    implementation(libs.androidx.compose.animation)
    implementation(libs.androidx.compose.material3)
    debugImplementation(libs.androidx.compose.ui.tooling)

    implementation(libs.androidx.navigation3.runtime)
    implementation(libs.androidx.navigation3.ui)

    implementation(libs.androidx.media3.common)
    implementation(libs.androidx.media3.exoplayer)
    implementation(libs.androidx.media3.datasource.okhttp)
    implementation(libs.androidx.media3.session)

    implementation(libs.haze)
    implementation(libs.haze.blur)

    implementation(libs.coil.compose)
    implementation(libs.coil.network.okhttp)

    implementation(libs.kotlinx.coroutines.android)
    implementation(libs.kotlinx.serialization.json)
}

androidComponents {
    onVariants { variant ->
        val taskProvider = tasks.register<CopyReleaseNotesTask>("copy${variant.name.replaceFirstChar { it.uppercase() }}ReleaseNotes") {
            sourceFile.set(rootProject.layout.projectDirectory.file("../packaging/release-notes.md"))
        }
        variant.sources.assets?.addGeneratedSourceDirectory(taskProvider, CopyReleaseNotesTask::outputDir)
    }
}
