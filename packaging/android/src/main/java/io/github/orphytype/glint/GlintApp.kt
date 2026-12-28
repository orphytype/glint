package io.github.orphytype.glint

import android.app.Activity
import android.app.Application
import android.os.Bundle
import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import android.provider.Settings
import java.io.File
import java.io.FileInputStream
import java.util.Calendar

class GlintApp : Application() {
    private val mainHandler = Handler(Looper.getMainLooper())

    private var lastHandledDeepLink: String? = null
    @Volatile
    private var pendingInstallApkPath: String? = null

    override fun onCreate() {
        super.onCreate()
        instance = this
        System.loadLibrary("glint")
        nativeInitAndroidContext(this)
        registerActivityLifecycleCallbacks(object : ActivityLifecycleCallbacks {
            override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) {
                deliverIntentUrl(activity.intent)
            }
            override fun onActivityResumed(activity: Activity) {
                deliverIntentUrl(activity.intent)
                val pending = pendingInstallApkPath
                if (pending != null && packageManager.canRequestPackageInstalls()) {
                    pendingInstallApkPath = null
                    val res = installApk(pending)
                    if (res == INSTALL_START_LAUNCHED) {
                        notifyInstallResult(INSTALL_RESULT_RESUMED)
                    } else if (res == INSTALL_START_FAILED) {
                        notifyInstallResult(INSTALL_RESULT_FAILED)
                    }
                }
                if (GlintMediaService.cachedPlaying) {
                    syncMediaService(startIfStopped = GlintMediaService.cachedTitle.isNotEmpty())
                    GlintMediaService.nativeOnCommand(GlintMediaService.CMD_ENSURE_OUTPUT, 0L)
                }
            }
            override fun onActivityStarted(activity: Activity) {}
            override fun onActivityPaused(activity: Activity) {}
            override fun onActivityStopped(activity: Activity) {
                if (!activity.isChangingConfigurations) {
                    applySeasonalLauncherIcon()
                }
            }
            override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) {}
            override fun onActivityDestroyed(activity: Activity) {}
        })
    }

    fun setSeasonalIcon(enabled: Boolean) {
        getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putBoolean(KEY_SEASONAL_ICON, enabled)
            .apply()
    }

    private fun desiredLauncherAlias(): String {
        val enabled = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .getBoolean(KEY_SEASONAL_ICON, true)
        if (!enabled) return ALIAS_DEFAULT
        return when (Calendar.getInstance().get(Calendar.MONTH)) {
            Calendar.MARCH, Calendar.APRIL, Calendar.MAY -> ALIAS_SPRING
            Calendar.JUNE, Calendar.JULY, Calendar.AUGUST -> ALIAS_SUMMER
            Calendar.SEPTEMBER, Calendar.OCTOBER, Calendar.NOVEMBER -> ALIAS_AUTUMN
            else -> ALIAS_WINTER
        }
    }

    private fun applySeasonalLauncherIcon() {
        try {
            val pm = packageManager
            val target = desiredLauncherAlias()
            val targetComponent = ComponentName(this, target)
            val alreadyOnlyTarget = ALL_ALIASES.all { alias ->
                val state = pm.getComponentEnabledSetting(ComponentName(this, alias))
                if (alias == target) {
                    state == PackageManager.COMPONENT_ENABLED_STATE_ENABLED ||
                        (alias == ALIAS_DEFAULT && state == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT)
                } else {
                    state == PackageManager.COMPONENT_ENABLED_STATE_DISABLED ||
                        (alias != ALIAS_DEFAULT && state == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT)
                }
            }
            if (alreadyOnlyTarget) return
            // Enable the target alias before disabling others so the launcher never sees zero icons.
            pm.setComponentEnabledSetting(
                targetComponent,
                PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
                PackageManager.DONT_KILL_APP,
            )
            for (alias in ALL_ALIASES) {
                if (alias == target) continue
                pm.setComponentEnabledSetting(
                    ComponentName(this, alias),
                    PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                    PackageManager.DONT_KILL_APP,
                )
            }
        } catch (_: Throwable) {
        }
    }

    companion object {
        const val INSTALL_START_FAILED = 0
        const val INSTALL_START_LAUNCHED = 1
        const val INSTALL_START_NEEDS_PERMISSION = 2

        const val INSTALL_RESULT_SUCCESS = 1
        const val INSTALL_RESULT_ABORTED = 2
        const val INSTALL_RESULT_FAILED = 3
        const val INSTALL_RESULT_RESUMED = 4

        @Volatile
        private var instance: GlintApp? = null

        fun notifyInstallResult(code: Int) {
            try {
                instance?.nativeOnInstallResult(code)
            } catch (_: Throwable) {
            }
        }

        private const val PREFS_NAME = "glint_launcher"
        private const val KEY_SEASONAL_ICON = "seasonal_icon"
        private const val ALIAS_DEFAULT = "io.github.orphytype.glint.LauncherDefault"
        private const val ALIAS_WINTER = "io.github.orphytype.glint.LauncherWinter"
        private const val ALIAS_SPRING = "io.github.orphytype.glint.LauncherSpring"
        private const val ALIAS_SUMMER = "io.github.orphytype.glint.LauncherSummer"
        private const val ALIAS_AUTUMN = "io.github.orphytype.glint.LauncherAutumn"
        private val ALL_ALIASES = arrayOf(ALIAS_DEFAULT, ALIAS_WINTER, ALIAS_SPRING, ALIAS_SUMMER, ALIAS_AUTUMN)
    }

    private fun deliverIntentUrl(intent: Intent?) {
        if (intent?.action != Intent.ACTION_VIEW) return
        val url = intent.dataString ?: return
        if (url == lastHandledDeepLink) return
        if (url.startsWith("https://music.yandex.ru/") || url.startsWith("https://music.yandex.com/")) {
            lastHandledDeepLink = url
            intent.data = null
            nativeOnDeepLink(url)
        }
    }

    fun openInstallPermissionSettings() {
        mainHandler.post {
            try {
                val intent = Intent(
                    Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                    Uri.parse("package:$packageName"),
                ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                startActivity(intent)
            } catch (_: Throwable) {
            }
        }
    }

    fun installApk(apkPath: String): Int {
        val file = File(apkPath)
        if (!file.isFile) return INSTALL_START_FAILED
        if (!packageManager.canRequestPackageInstalls()) {
            pendingInstallApkPath = apkPath
            openInstallPermissionSettings()
            return INSTALL_START_NEEDS_PERMISSION
        }
        pendingInstallApkPath = null
        var session: PackageInstaller.Session? = null
        return try {
            val installer = packageManager.packageInstaller
            val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
            params.setSize(file.length())
            params.setAppPackageName(packageName)
            val sessionId = installer.createSession(params)
            session = installer.openSession(sessionId)
            session.openWrite("glint-update.apk", 0L, file.length()).use { out ->
                FileInputStream(file).use { input ->
                    val buf = ByteArray(64 * 1024)
                    while (true) {
                        val read = input.read(buf)
                        if (read <= 0) break
                        out.write(buf, 0, read)
                    }
                }
                session.fsync(out)
            }
            val callback = Intent(this, GlintInstallReceiver::class.java)
            val flags = PendingIntent.FLAG_UPDATE_CURRENT or
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
            val pending = PendingIntent.getBroadcast(this, sessionId, callback, flags)
            session.commit(pending.intentSender)
            session.close()
            session = null
            INSTALL_START_LAUNCHED
        } catch (_: Throwable) {
            try {
                session?.abandon()
            } catch (_: Throwable) {
            }
            INSTALL_START_FAILED
        }
    }

    fun hapticEffect(kind: Int) {
        try {
            val enabled = Settings.System.getInt(contentResolver, Settings.System.HAPTIC_FEEDBACK_ENABLED, 1)
            if (enabled == 0) return
            val vib = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                val vm = getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as? VibratorManager
                vm?.defaultVibrator
            } else {
                @Suppress("DEPRECATION")
                getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator
            }
            if (vib == null || !vib.hasVibrator()) return
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                val effect = when (kind) {
                    // 0 = Tick (subtle detent)
                    0 -> if (vib.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_LOW_TICK)) {
                        VibrationEffect.startComposition()
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_LOW_TICK, 0.55f)
                            .compose()
                    } else {
                        VibrationEffect.createPredefined(VibrationEffect.EFFECT_TICK)
                    }
                    // 1 = Light tap
                    1 -> if (vib.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_TICK)) {
                        VibrationEffect.startComposition()
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_TICK, 0.72f)
                            .compose()
                    } else {
                        VibrationEffect.createPredefined(VibrationEffect.EFFECT_TICK)
                    }
                    // 2 = Medium click
                    2 -> if (vib.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_CLICK)) {
                        VibrationEffect.startComposition()
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_CLICK, 0.85f)
                            .compose()
                    } else {
                        VibrationEffect.createPredefined(VibrationEffect.EFFECT_CLICK)
                    }
                    // 3 = Heavy impact
                    3 -> if (vib.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_THUD)) {
                        VibrationEffect.startComposition()
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_THUD, 0.90f)
                            .compose()
                    } else {
                        VibrationEffect.createPredefined(VibrationEffect.EFFECT_HEAVY_CLICK)
                    }
                    // 4 = Success double-tap
                    else -> if (vib.areAllPrimitivesSupported(
                            VibrationEffect.Composition.PRIMITIVE_TICK,
                            VibrationEffect.Composition.PRIMITIVE_CLICK,
                        )
                    ) {
                        VibrationEffect.startComposition()
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_TICK, 0.55f)
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_CLICK, 0.88f, 44)
                            .compose()
                    } else {
                        VibrationEffect.createPredefined(VibrationEffect.EFFECT_DOUBLE_CLICK)
                    }
                }
                vib.vibrate(effect)
            } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                val predefined = when (kind) {
                    0, 1 -> VibrationEffect.EFFECT_TICK
                    2 -> VibrationEffect.EFFECT_CLICK
                    3 -> VibrationEffect.EFFECT_HEAVY_CLICK
                    else -> VibrationEffect.EFFECT_DOUBLE_CLICK
                }
                vib.vibrate(VibrationEffect.createPredefined(predefined))
            } else {
                val effect = when (kind) {
                    0 -> VibrationEffect.createOneShot(6L, 75)
                    1 -> VibrationEffect.createOneShot(10L, 125)
                    2 -> VibrationEffect.createOneShot(14L, 185)
                    3 -> VibrationEffect.createOneShot(20L, 235)
                    else -> VibrationEffect.createWaveform(longArrayOf(0L, 10L, 42L, 14L), intArrayOf(0, 120, 0, 200), -1)
                }
                vib.vibrate(effect)
            }
        } catch (_: Throwable) {
        }
    }

    fun mediaUpdateTrack(title: String, artist: String, album: String, durationMs: Long) {
        GlintMediaService.cachedTitle = title
        GlintMediaService.cachedArtist = artist
        GlintMediaService.cachedAlbum = album
        GlintMediaService.cachedDurationMs = durationMs.coerceAtLeast(0L)
        GlintMediaService.cachedCover = null
        syncMediaService(startIfStopped = true)
    }

    fun mediaUpdateCover(coverPng: ByteArray) {
        val bmp = GlintMediaService.decodeCover(coverPng) ?: return
        GlintMediaService.cachedCover = bmp
        syncMediaService(startIfStopped = false)
    }

    fun mediaUpdateState(playing: Boolean, positionMs: Long, canNext: Boolean) {
        GlintMediaService.cachedPlaying = playing
        GlintMediaService.cachedPositionMs = positionMs.coerceAtLeast(0L)
        GlintMediaService.cachedCanNext = canNext
        syncMediaService(startIfStopped = playing && GlintMediaService.cachedTitle.isNotEmpty())
    }

    fun mediaClear() {
        GlintMediaService.cachedTitle = ""
        GlintMediaService.cachedArtist = ""
        GlintMediaService.cachedAlbum = ""
        GlintMediaService.cachedDurationMs = 0L
        GlintMediaService.cachedCover = null
        GlintMediaService.cachedPlaying = false
        GlintMediaService.cachedPositionMs = 0L
        mainHandler.post {
            GlintMediaService.instance?.stopMedia()
        }
    }

    private fun syncMediaService(startIfStopped: Boolean) {
        mainHandler.post {
            val svc = GlintMediaService.instance
            if (svc != null) {
                svc.applyCurrent()
            } else if (startIfStopped) {
                try {
                    val intent = Intent(this, GlintMediaService::class.java)
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                        startForegroundService(intent)
                    } else {
                        startService(intent)
                    }
                } catch (_: Throwable) {
                }
            }
        }
    }

    private external fun nativeInitAndroidContext(context: Context)
    private external fun nativeOnDeepLink(url: String)
    private external fun nativeOnInstallResult(code: Int)
}
