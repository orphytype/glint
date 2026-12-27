package io.github.orphytype.glint.core

import android.app.ActivityManager
import android.content.Context
import android.os.Build

enum class PerfTier {
    LOW,
    MID,
    HIGH,
}

object DevicePerf {
    @Volatile
    var tier: PerfTier = PerfTier.MID
        private set

    @Volatile
    var isLowRam: Boolean = false
        private set

    fun init(context: Context) {
        val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager
        val lowRamFlag = am?.isLowRamDevice == true
        val memInfo = ActivityManager.MemoryInfo()
        am?.getMemoryInfo(memInfo)
        val totalGb = memInfo.totalMem / (1024.0 * 1024.0 * 1024.0)
        val cores = Runtime.getRuntime().availableProcessors()
        isLowRam = lowRamFlag || totalGb <= 4.2

        tier = when {
            Build.VERSION.SDK_INT < Build.VERSION_CODES.S || lowRamFlag || totalGb <= 4.2 || cores <= 4 -> PerfTier.LOW
            Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU || totalGb <= 6.5 -> PerfTier.MID
            else -> PerfTier.HIGH
        }
    }

    val useLiveHazeBlur: Boolean
        get() = tier != PerfTier.LOW && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S

    val blurRadiusDp: Float
        get() = when (tier) {
            PerfTier.HIGH -> 22f
            PerfTier.MID -> 16f
            PerfTier.LOW -> 0f
        }

    val useGpuSnowShader: Boolean
        get() = tier != PerfTier.LOW && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU

    val shaderFrameIntervalNanos: Long
        get() = when (tier) {
            PerfTier.HIGH -> 16_666_667L
            PerfTier.MID -> 33_333_333L
            PerfTier.LOW -> 33_333_333L
        }

    val audioSignalPollMs: Long
        get() = when (tier) {
            PerfTier.HIGH -> 33L
            PerfTier.MID -> 50L
            PerfTier.LOW -> 80L
        }

    val memoryCachePercent: Double
        get() = when (tier) {
            PerfTier.HIGH -> 0.20
            PerfTier.MID -> 0.16
            PerfTier.LOW -> 0.12
        }
}
