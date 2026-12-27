package io.github.orphytype.glint

import android.app.Activity
import android.app.Application
import android.content.ComponentName
import android.os.Bundle
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import coil3.ImageLoader
import coil3.disk.DiskCache
import coil3.memory.MemoryCache
import coil3.request.allowRgb565
import coil3.request.crossfade
import io.github.orphytype.glint.core.DevicePerf
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.core.SeasonalIconManager
import io.github.orphytype.glint.media.GlintMediaService
import okio.Path.Companion.toOkioPath
import java.io.File

class GlintApp : Application() {
    lateinit var imageLoader: ImageLoader
        private set

    lateinit var controller: GlintController
        private set

    override fun onCreate() {
        super.onCreate()
        DevicePerf.init(this)
        Haptics.init(this)

        imageLoader = ImageLoader.Builder(this)
            .memoryCache {
                MemoryCache.Builder()
                    .maxSizePercent(this, DevicePerf.memoryCachePercent)
                    .build()
            }
            .diskCache {
                DiskCache.Builder()
                    .directory(File(cacheDir, "coil_covers").toOkioPath())
                    .maxSizeBytes(if (DevicePerf.isLowRam) 80L * 1024L * 1024L else 128L * 1024L * 1024L)
                    .build()
            }
            .allowRgb565(DevicePerf.isLowRam)
            .crossfade(if (DevicePerf.isLowRam) 100 else 160)
            .build()

        controller = GlintController(this, imageLoader)

        val token = SessionToken(this, ComponentName(this, GlintMediaService::class.java))
        MediaController.Builder(this, token).buildAsync()

        registerActivityLifecycleCallbacks(object : ActivityLifecycleCallbacks {
            override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) {}
            override fun onActivityStarted(activity: Activity) {}
            override fun onActivityResumed(activity: Activity) {}
            override fun onActivityPaused(activity: Activity) {}
            override fun onActivityStopped(activity: Activity) {
                if (!activity.isChangingConfigurations) {
                    SeasonalIconManager.applyIfNeeded(this@GlintApp)
                }
            }
            override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) {}
            override fun onActivityDestroyed(activity: Activity) {}
        })
    }
}
