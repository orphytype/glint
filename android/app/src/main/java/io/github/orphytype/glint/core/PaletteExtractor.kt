package io.github.orphytype.glint.core

import android.graphics.Bitmap
import android.graphics.Color as AndroidColor
import io.github.orphytype.glint.model.FfiPalette
import io.github.orphytype.glint.model.FfiRgb
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

object PaletteExtractor {

    fun fromHue(hueDeg: Float): FfiPalette {
        val h = ((hueDeg % 360f) + 360f) % 360f
        val deep = hslToRgb(h, 0.48f, 0.14f)
        val c1 = hslToRgb((h + 10f) % 360f, 0.54f, 0.24f)
        val mid = hslToRgb((h + 18f) % 360f, 0.60f, 0.34f)
        val c3 = hslToRgb((h + 28f) % 360f, 0.64f, 0.44f)
        val hi = hslToRgb((h + 36f) % 360f, 0.68f, 0.54f)
        val accent = hslToRgb(h, 0.78f, 0.62f)
        return FfiPalette(
            colors = listOf(deep, c1, mid, c3, hi),
            accent = accent,
            vibrance = 0.68f,
            waveHue = h,
            waveSat = 0.72f,
            waveLight = 0.52f,
        )
    }

    fun extract(bitmap: Bitmap): FfiPalette {
        val w = bitmap.width
        val h = bitmap.height
        if (w <= 0 || h <= 0) return fromHue(250f)

        val pixels = IntArray(w * h)
        bitmap.getPixels(pixels, 0, w, 0, 0, w, h)

        val bins = 24
        val weightSum = FloatArray(bins)
        val rSum = FloatArray(bins)
        val gSum = FloatArray(bins)
        val bSum = FloatArray(bins)

        var totalR = 0f
        var totalG = 0f
        var totalB = 0f
        var totalCount = 0f
        val hsv = FloatArray(3)

        val step = max(1, (w * h) / 1024)
        var i = 0
        while (i < pixels.size) {
            val px = pixels[i]
            val a = AndroidColor.alpha(px)
            if (a >= 128) {
                val r = AndroidColor.red(px) / 255f
                val g = AndroidColor.green(px) / 255f
                val b = AndroidColor.blue(px) / 255f
                totalR += r
                totalG += g
                totalB += b
                totalCount += 1f

                AndroidColor.RGBToHSV(AndroidColor.red(px), AndroidColor.green(px), AndroidColor.blue(px), hsv)
                val sat = hsv[1]
                val v = hsv[2]

                val lumaWeight = 1f - abs(v - 0.52f) * 1.15f
                val score = (sat * sat * 2.2f + 0.08f) * lumaWeight.coerceIn(0.08f, 1f)
                val bin = ((hsv[0] / 360f) * bins).toInt().coerceIn(0, bins - 1)
                weightSum[bin] += score
                rSum[bin] += r * score
                gSum[bin] += g * score
                bSum[bin] += b * score
            }
            i += step
        }

        if (totalCount <= 0f) return fromHue(250f)

        var bestBin = 0
        var bestWeight = -1f
        for (b in 0 until bins) {
            if (weightSum[b] > bestWeight) {
                bestWeight = weightSum[b]
                bestBin = b
            }
        }

        val domR = if (bestWeight > 0f) rSum[bestBin] / bestWeight else totalR / totalCount
        val domG = if (bestWeight > 0f) gSum[bestBin] / bestWeight else totalG / totalCount
        val domB = if (bestWeight > 0f) bSum[bestBin] / bestWeight else totalB / totalCount

        var secBin = (bestBin + 4) % bins
        var secWeight = -1f
        for (b in 0 until bins) {
            val dist = min(abs(b - bestBin), bins - abs(b - bestBin))
            if (dist >= 3 && weightSum[b] > secWeight) {
                secWeight = weightSum[b]
                secBin = b
            }
        }
        val secR = if (secWeight > 0.1f) rSum[secBin] / secWeight else domR
        val secG = if (secWeight > 0.1f) gSum[secBin] / secWeight else domG
        val secB = if (secWeight > 0.1f) bSum[secBin] / secWeight else domB

        val domHsl = rgbToHsl(domR, domG, domB)
        val secHsl = rgbToHsl(secR, secG, secB)

        val sat = domHsl[1].coerceIn(0.18f, 0.85f)
        val secSat = secHsl[1].coerceIn(0.16f, 0.82f)

        val deep = hslToRgb(domHsl[0], (sat * 0.88f).coerceAtMost(0.75f), domHsl[2].coerceIn(0.11f, 0.22f))
        val c1 = hslToRgb(domHsl[0], sat, domHsl[2].coerceIn(0.20f, 0.34f))
        val mid = hslToRgb(domHsl[0], (sat * 1.05f).coerceAtMost(0.84f), domHsl[2].coerceIn(0.28f, 0.44f))
        val c3 = hslToRgb(secHsl[0], secSat, secHsl[2].coerceIn(0.32f, 0.50f))
        val hi = hslToRgb(secHsl[0], (secSat * 1.08f).coerceAtMost(0.88f), secHsl[2].coerceIn(0.42f, 0.58f))
        val accent = hslToRgb(domHsl[0], sat.coerceIn(0.55f, 0.90f), domHsl[2].coerceIn(0.50f, 0.66f))

        return FfiPalette(
            colors = listOf(deep, c1, mid, c3, hi),
            accent = accent,
            vibrance = sat,
            waveHue = domHsl[0],
            waveSat = sat.coerceIn(0.45f, 0.85f),
            waveLight = 0.52f,
        )
    }

    private fun rgbToHsl(r: Float, g: Float, b: Float): FloatArray {
        val mx = max(r, max(g, b))
        val mn = min(r, min(g, b))
        val l = (mx + mn) * 0.5f
        if (mx == mn) return floatArrayOf(220f, 0.08f, l)
        val d = mx - mn
        val s = if (l > 0.5f) d / (2f - mx - mn) else d / (mx + mn)
        val h = when (mx) {
            r -> ((g - b) / d + (if (g < b) 6f else 0f)) * 60f
            g -> ((b - r) / d + 2f) * 60f
            else -> ((r - g) / d + 4f) * 60f
        }
        return floatArrayOf(((h % 360f) + 360f) % 360f, s.coerceIn(0f, 1f), l.coerceIn(0f, 1f))
    }

    private fun hslToRgb(hDeg: Float, s: Float, l: Float): FfiRgb {
        val h = (((hDeg % 360f) + 360f) % 360f) / 360f
        if (s <= 0.001f) return FfiRgb(l, l, l)
        val q = if (l < 0.5f) l * (1f + s) else l + s - l * s
        val p = 2f * l - q
        fun hue2rgb(tRaw: Float): Float {
            var t = tRaw
            if (t < 0f) t += 1f
            if (t > 1f) t -= 1f
            return when {
                t < 1f / 6f -> p + (q - p) * 6f * t
                t < 1f / 2f -> q
                t < 2f / 3f -> p + (q - p) * (2f / 3f - t) * 6f
                else -> p
            }
        }
        return FfiRgb(
            r = hue2rgb(h + 1f / 3f).coerceIn(0f, 1f),
            g = hue2rgb(h).coerceIn(0f, 1f),
            b = hue2rgb(h - 1f / 3f).coerceIn(0f, 1f),
        )
    }
}
