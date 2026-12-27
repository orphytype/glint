package io.github.orphytype.glint.core

import android.content.Context
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import android.provider.Settings

enum class HapticKind {
    Tick,
    Light,
    Medium,
    Heavy,
    Success,
}

object Haptics {
    @Volatile
    private var appContext: Context? = null

    fun init(context: Context) {
        appContext = context.applicationContext
    }

    fun tick() = perform(HapticKind.Tick)
    fun light() = perform(HapticKind.Light)
    fun medium() = perform(HapticKind.Medium)
    fun heavy() = perform(HapticKind.Heavy)
    fun success() = perform(HapticKind.Success)

    fun perform(kind: HapticKind) {
        val ctx = appContext ?: return
        try {
            val enabled = Settings.System.getInt(
                ctx.contentResolver,
                Settings.System.HAPTIC_FEEDBACK_ENABLED,
                1,
            )
            if (enabled == 0) return
            val vib = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                val vm = ctx.getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as? VibratorManager
                vm?.defaultVibrator
            } else {
                @Suppress("DEPRECATION")
                ctx.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator
            }
            if (vib == null || !vib.hasVibrator()) return

            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                val effect = when (kind) {
                    HapticKind.Tick -> if (vib.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_LOW_TICK)) {
                        VibrationEffect.startComposition()
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_LOW_TICK, 0.55f)
                            .compose()
                    } else {
                        VibrationEffect.createPredefined(VibrationEffect.EFFECT_TICK)
                    }

                    HapticKind.Light -> if (vib.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_TICK)) {
                        VibrationEffect.startComposition()
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_TICK, 0.72f)
                            .compose()
                    } else {
                        VibrationEffect.createPredefined(VibrationEffect.EFFECT_TICK)
                    }

                    HapticKind.Medium -> if (vib.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_CLICK)) {
                        VibrationEffect.startComposition()
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_CLICK, 0.85f)
                            .compose()
                    } else {
                        VibrationEffect.createPredefined(VibrationEffect.EFFECT_CLICK)
                    }

                    HapticKind.Heavy -> if (vib.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_THUD)) {
                        VibrationEffect.startComposition()
                            .addPrimitive(VibrationEffect.Composition.PRIMITIVE_THUD, 0.90f)
                            .compose()
                    } else {
                        VibrationEffect.createPredefined(VibrationEffect.EFFECT_HEAVY_CLICK)
                    }

                    HapticKind.Success -> if (vib.areAllPrimitivesSupported(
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
                    HapticKind.Tick, HapticKind.Light -> VibrationEffect.EFFECT_TICK
                    HapticKind.Medium -> VibrationEffect.EFFECT_CLICK
                    HapticKind.Heavy -> VibrationEffect.EFFECT_HEAVY_CLICK
                    HapticKind.Success -> VibrationEffect.EFFECT_DOUBLE_CLICK
                }
                vib.vibrate(VibrationEffect.createPredefined(predefined))
            } else {
                val effect = when (kind) {
                    HapticKind.Tick -> VibrationEffect.createOneShot(6L, 75)
                    HapticKind.Light -> VibrationEffect.createOneShot(10L, 125)
                    HapticKind.Medium -> VibrationEffect.createOneShot(14L, 185)
                    HapticKind.Heavy -> VibrationEffect.createOneShot(20L, 235)
                    HapticKind.Success -> VibrationEffect.createWaveform(
                        longArrayOf(0L, 10L, 42L, 14L),
                        intArrayOf(0, 120, 0, 200),
                        -1,
                    )
                }
                vib.vibrate(effect)
            }
        } catch (_: Throwable) {
        }
    }
}
