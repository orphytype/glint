package io.github.orphytype.glint.ui.screens.splash

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import io.github.orphytype.glint.ui.screens.login.buildGlintStarPoints
import io.github.orphytype.glint.ui.screens.login.buildPebblePoints
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.pow
import kotlin.math.sin

private val SPLASH_INK = Color(0xFF121212)
private val SPLASH_HOLIDAY_INK = Color(0xFF0C1018)
private val SPLASH_PAPER = Color(0xFFF4F2EE)

private const val MARK_H = 1.5f
private const val GAP = 0.56f
private const val BASELINE = 0.5f

private const val APPEAR_S = 0.14f
private const val MOVE_AT_S = 0.08f
private const val MOVE_S = 0.34f
private const val MIN_HOLD_S = 0.62f
private const val FADE_S = 0.22f

private fun easeOutCubic(x: Float): Float {
    val t = x.coerceIn(0f, 1f)
    return 1f - (1f - t).pow(3)
}

private fun easeOutBack(x: Float): Float {
    val t = x.coerceIn(0f, 1f) - 1f
    val c1 = 1.45f
    val c3 = c1 + 1f
    return (1f + c3 * t * t * t + c1 * t * t).coerceAtLeast(0f)
}

private fun easeInOut(x: Float): Float {
    val t = x.coerceIn(0f, 1f)
    return t * t * (3f - 2f * t)
}

@Composable
fun LaunchSplashOverlay(
    ready: Boolean,
    winterFx: Boolean,
    reduceMotion: Boolean,
    onFinished: () -> Unit,
    modifier: Modifier = Modifier,
) {
    var elapsedS by remember { mutableFloatStateOf(0f) }
    var leaveAtS by remember { mutableStateOf<Float?>(null) }
    val latestReady by rememberUpdatedState(ready)
    val latestOnFinished by rememberUpdatedState(onFinished)

    LaunchedEffect(reduceMotion) {
        var startNs = -1L
        val holdS = if (reduceMotion) 0.24f else MIN_HOLD_S
        while (true) {
            val done = withFrameNanos { nowNs ->
                if (startNs < 0L) startNs = nowNs
                val t = ((nowNs - startNs) / 1_000_000_000f).coerceAtLeast(0f)
                elapsedS = t
                val curLeave = leaveAtS
                if (curLeave == null && latestReady && t >= holdS) {
                    leaveAtS = t
                }
                val lv = leaveAtS
                lv != null && t >= lv + FADE_S
            }
            if (done) {
                latestOnFinished()
                break
            }
        }
    }

    val pebblePts = remember { buildPebblePoints(160) }
    val glintPts = remember { buildGlintStarPoints(160) }
    val bounds = remember(pebblePts) {
        var minX = Float.MAX_VALUE
        var maxX = -Float.MAX_VALUE
        var minY = Float.MAX_VALUE
        var maxY = -Float.MAX_VALUE
        for (p in pebblePts) {
            if (p.x < minX) minX = p.x
            if (p.x > maxX) maxX = p.x
            if (p.y < minY) minY = p.y
            if (p.y > maxY) maxY = p.y
        }
        floatArrayOf(minY, maxY, minX, maxX)
    }

    val t = elapsedS
    val appear = if (reduceMotion) 1f else easeOutCubic(t / APPEAR_S)
    val moved = if (reduceMotion) 1f else easeOutBack((t - MOVE_AT_S) / MOVE_S)
    val gone = leaveAtS?.let { easeInOut((t - it) / FADE_S) } ?: 0f
    val masterAlpha = (1f - gone).coerceIn(0f, 1f)
    if (masterAlpha <= 0.002f) return

    Box(
        modifier = modifier
            .fillMaxSize()
            .pointerInput(Unit) {

                awaitPointerEventScope {
                    while (true) {
                        awaitPointerEvent()
                    }
                }
            },
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val w = size.width
            val h = size.height
            val ink = if (winterFx) SPLASH_HOLIDAY_INK else SPLASH_INK
            drawRect(color = ink.copy(alpha = masterAlpha))

            if (winterFx) {
                val animT = if (reduceMotion) 0.4f else t
                val sc = (w / 420f).coerceIn(0.78f, 1.15f)
                for (i in 0 until 18) {
                    val fi = i.toFloat()
                    val sx = (sin(fi * 73.13f + 17f) * 0.5f + 0.5f).coerceIn(0.03f, 0.97f)
                    val sy = (cos(fi * 41.7f + 9f) * 0.5f + 0.5f).coerceIn(0f, 1f)
                    val speed = (14f + (i % 5) * 6f) * density
                    val x = sx * w + sin(animT * 0.7f + fi * 1.1f) * 12f * density
                    val y = ((sy * h + animT * speed) % (h + 20f * density)) - 10f * density
                    val dx = (x - w * 0.5f) / (w * 0.28f).coerceAtLeast(1f)
                    val dy = (y - h * 0.5f) / (h * 0.18f).coerceAtLeast(1f)
                    val centerFade = ((dx * dx + dy * dy) * 0.65f).coerceIn(0.18f, 1f)
                    val r = (1.3f + (i % 3) * 0.85f) * sc * density * 0.7f
                    val a = (0.14f + (i % 4) * 0.055f) * centerFade * masterAlpha * appear
                    drawCircle(color = Color(0xFFEAF5FF).copy(alpha = a), radius = r, center = Offset(x, y))
                }

                val topY = 32f * density
                val spans = 2
                val spanW = w / spans
                val sag = 24f * density
                val wireColor = Color(0xFF465268).copy(alpha = 0.65f * masterAlpha * appear)
                val bulbColors = listOf(
                    Color(0xFFFFD970),
                    Color(0xFFFF6B7A),
                    Color(0xFF6EE7B7),
                    Color(0xFF88D4FF),
                    Color(0xFFFFB454),
                )
                var bulbIdx = 0
                for (f in 0 until spans) {
                    val x0 = f * spanW
                    val x1 = x0 + spanW
                    val wirePath = Path()
                    for (s in 0..16) {
                        val u = s / 16f
                        val wx = x0 + (x1 - x0) * u
                        val wy = topY + sag * (4f * u * (1f - u))
                        if (s == 0) wirePath.moveTo(wx, wy) else wirePath.lineTo(wx, wy)
                    }
                    drawPath(wirePath, color = wireColor, style = Stroke(width = 1.4f * density, cap = StrokeCap.Round))
                    for (k in 1 until 5) {
                        val u = k / 5f
                        val bx = x0 + (x1 - x0) * u
                        val by = topY + sag * (4f * u * (1f - u)) + 5f * density
                        val col = bulbColors[bulbIdx % bulbColors.size]
                        val tw = 0.58f + 0.42f * sin(animT * 2.6f + bulbIdx * 1.15f)
                        bulbIdx++
                        drawCircle(col.copy(alpha = 0.14f * tw * masterAlpha * appear), radius = 11f * density, center = Offset(bx, by))
                        drawCircle(col.copy(alpha = (0.75f + 0.25f * tw) * masterAlpha * appear), radius = 3.2f * density, center = Offset(bx, by))
                    }
                }
            }

            val cap = (minOf(w / 6.2f, 44f * density)).coerceIn(28f * density, 48f * density)
            val top = bounds[0]
            val bottom = bounds[1]
            val left = bounds[2]
            val right = bounds[3]
            val k = MARK_H / (bottom - top).coerceAtLeast(0.001f)
            val markW = (right - left) * k
            val wordW = WORDMARK_BOX_W
            val totalW = markW + GAP + wordW
            val markEnd = -totalW * 0.5f + markW * 0.5f
            val wordEnd = markEnd + markW * 0.5f + GAP
            val markX = markEnd * moved
            val wordX = -wordW + (wordEnd + wordW) * moved

            val ox = w * 0.5f
            val oy = h * 0.5f
            val scale = (0.86f + 0.14f * appear) * k * cap
            val midX = (left + right) * 0.5f
            val midY = (top + bottom) * 0.5f

            val wordAlpha = (masterAlpha * ((moved - 0.06f) / 0.35f).coerceIn(0f, 1f))
            if (wordAlpha > 0.005f) {
                val wordPath = Path().apply { fillType = PathFillType.EvenOdd }
                for (contour in WORDMARK_BODY) {
                    var i = 0
                    while (i < contour.size) {
                        val px = ox + (wordX + contour[i]) * cap
                        val py = oy + (BASELINE + contour[i + 1]) * cap
                        if (i == 0) wordPath.moveTo(px, py) else wordPath.lineTo(px, py)
                        i += 2
                    }
                    wordPath.close()
                }
                for (hole in WORDMARK_HOLES) {
                    var i = 0
                    while (i < hole.size) {
                        val px = ox + (wordX + hole[i]) * cap
                        val py = oy + (BASELINE + hole[i + 1]) * cap
                        if (i == 0) wordPath.moveTo(px, py) else wordPath.lineTo(px, py)
                        i += 2
                    }
                    wordPath.close()
                }
                drawPath(wordPath, color = SPLASH_PAPER.copy(alpha = wordAlpha))
            }

            if (moved < 0.999f) {
                val cutX = ox + markX * cap + (right - midX) * scale
                drawRect(
                    color = ink.copy(alpha = masterAlpha),
                    topLeft = Offset(0f, oy - cap * 1.4f),
                    size = Size(cutX.coerceAtLeast(0f), cap * 2.8f),
                )
            }

            val pebblePath = Path().apply { fillType = PathFillType.EvenOdd }
            pebblePts.forEachIndexed { idx, pt ->
                val px = ox + markX * cap + (pt.x - midX) * scale
                val py = oy + (pt.y - midY) * scale
                if (idx == 0) pebblePath.moveTo(px, py) else pebblePath.lineTo(px, py)
            }
            pebblePath.close()
            glintPts.forEachIndexed { idx, pt ->
                val px = ox + markX * cap + (pt.x - midX) * scale
                val py = oy + (pt.y - midY) * scale
                if (idx == 0) pebblePath.moveTo(px, py) else pebblePath.lineTo(px, py)
            }
            pebblePath.close()
            drawPath(pebblePath, color = SPLASH_PAPER.copy(alpha = masterAlpha * appear))
        }
    }
}

private const val WORDMARK_BOX_W = 3.2967f

private val WORDMARK_BODY: Array<FloatArray> = arrayOf(

    floatArrayOf(
        0.5452f, -0.0965f, 0.6490f, -0.0810f, 0.7298f, -0.0598f, 0.7897f, -0.0316f, 0.8305f, 0.0046f,
        0.8540f, 0.0500f, 0.8619f, 0.1056f, 0.8487f, 0.1727f, 0.8091f, 0.2312f, 0.7433f, 0.2813f,
        0.6522f, 0.3195f, 0.5370f, 0.3424f, 0.3978f, 0.3500f, 0.2725f, 0.3453f, 0.1776f, 0.3312f,
        0.1099f, 0.3086f, 0.0658f, 0.2784f, 0.0415f, 0.2418f, 0.0334f, 0.1997f, 0.0462f, 0.1515f,
        0.0844f, 0.1097f, 0.1340f, 0.0843f, 0.2071f, 0.0652f, 0.1674f, 0.0465f, 0.1416f, 0.0246f,
        0.1253f, -0.0051f, 0.1199f, -0.0406f, 0.1253f, -0.0766f, 0.1415f, -0.1097f, 0.1706f, -0.1385f,
        0.2147f, -0.1618f, 0.2756f, -0.1779f, 0.2182f, -0.1966f, 0.1476f, -0.2364f, 0.0961f, -0.2885f,
        0.0647f, -0.3502f, 0.0543f, -0.4189f, 0.0660f, -0.4983f, 0.1010f, -0.5673f, 0.1578f, -0.6241f,
        0.2349f, -0.6668f, 0.3302f, -0.6934f, 0.4419f, -0.7023f, 0.5627f, -0.6911f, 0.6063f, -0.7713f,
        0.6603f, -0.8275f, 0.7213f, -0.8608f, 0.7861f, -0.8719f, 0.8478f, -0.8586f, 0.8907f, -0.8192f,
        0.9056f, -0.7564f, 0.8944f, -0.6977f, 0.8617f, -0.6578f, 0.8137f, -0.6441f, 0.7697f, -0.6557f,
        0.7402f, -0.6883f, 0.7146f, -0.7141f, 0.6809f, -0.7222f, 0.6503f, -0.7133f, 0.6207f, -0.6750f,
        0.6859f, -0.6436f, 0.7436f, -0.5958f, 0.7818f, -0.5369f, 0.8004f, -0.4464f, 0.7888f, -0.3671f,
        0.7537f, -0.2980f, 0.6970f, -0.2412f, 0.6202f, -0.1985f, 0.5249f, -0.1719f, 0.4128f, -0.1630f,
        0.3530f, -0.1655f, 0.3391f, -0.1458f, 0.3497f, -0.1311f, 0.3901f, -0.1183f, 0.4606f, -0.1068f,
    ),

    floatArrayOf(
        2.1594f, -0.6454f, 2.1594f, -0.5774f, 2.2276f, -0.6317f, 2.2880f, -0.6691f, 2.3579f, -0.6969f,
        2.4222f, -0.7061f, 2.5079f, -0.6906f, 2.5752f, -0.6440f, 2.6187f, -0.5720f, 2.6332f, -0.4804f,
        2.6332f, -0.1421f, 2.6381f, -0.1032f, 2.6545f, -0.0868f, 2.6862f, -0.0722f, 2.7023f, -0.0397f,
        2.6903f, -0.0106f, 2.6516f, 0.0000f, 2.3453f, 0.0000f, 2.3067f, -0.0106f, 2.2939f, -0.0423f,
        2.3172f, -0.0791f, 2.3470f, -0.0967f, 2.3556f, -0.1421f, 2.3556f, -0.4409f, 2.3452f, -0.4964f,
        2.3146f, -0.5297f, 2.2674f, -0.5408f, 2.2134f, -0.5300f, 2.1594f, -0.4966f, 2.1594f, -0.1416f,
        2.1641f, -0.1034f, 2.1802f, -0.0869f, 2.2104f, -0.0694f, 2.2208f, -0.0423f, 2.2079f, -0.0106f,
        2.1694f, 0.0000f, 1.8631f, 0.0000f, 1.8245f, -0.0106f, 1.8125f, -0.0397f, 1.8327f, -0.0749f,
        1.8677f, -0.0908f, 1.8818f, -0.1416f, 1.8818f, -0.4950f, 1.8758f, -0.5260f, 1.8576f, -0.5385f,
        1.8277f, -0.5465f, 1.8089f, -0.5780f, 1.8210f, -0.6063f, 1.8505f, -0.6219f, 2.0022f, -0.6800f,
        2.0575f, -0.6993f, 2.0984f, -0.7052f, 2.1383f, -0.6935f, 2.1576f, -0.6618f,
    ),

    floatArrayOf(
        1.2329f, -1.0146f, 1.2329f, -0.1416f, 1.2377f, -0.1031f, 1.2538f, -0.0869f, 1.2859f, -0.0723f,
        1.3021f, -0.0397f, 1.2900f, -0.0106f, 1.2513f, 0.0000f, 0.9367f, 0.0000f, 0.8981f, -0.0106f,
        0.8861f, -0.0397f, 0.9062f, -0.0749f, 0.9413f, -0.0908f, 0.9554f, -0.1416f, 0.9554f, -0.8642f,
        0.9494f, -0.8952f, 0.9312f, -0.9077f, 0.9012f, -0.9157f, 0.8824f, -0.9472f, 0.8945f, -0.9755f,
        0.9241f, -0.9911f, 1.0758f, -1.0492f, 1.1327f, -1.0688f, 1.1694f, -1.0744f, 1.2114f, -1.0627f,
        1.2312f, -1.0310f,
    ),

    floatArrayOf(
        2.7784f, -0.5985f, 2.7433f, -0.6124f, 2.7216f, -0.6463f, 2.7345f, -0.6756f, 2.7681f, -0.6859f,
        2.8084f, -0.6859f, 2.8347f, -0.6928f, 2.8635f, -0.7180f, 2.9699f, -0.8335f, 3.0101f, -0.8667f,
        3.0463f, -0.8775f, 3.0766f, -0.8649f, 3.0876f, -0.8285f, 3.0876f, -0.6859f, 3.2442f, -0.6859f,
        3.2812f, -0.6737f, 3.2897f, -0.6512f, 3.2727f, -0.6149f, 3.2327f, -0.5961f, 3.1845f, -0.5918f,
        3.0876f, -0.5918f, 3.0876f, -0.2462f, 3.0957f, -0.1883f, 3.1198f, -0.1527f, 3.1582f, -0.1407f,
        3.1946f, -0.1496f, 3.2262f, -0.1882f, 3.2529f, -0.2217f, 3.2794f, -0.2226f, 3.2967f, -0.1839f,
        3.2885f, -0.1306f, 3.2522f, -0.0673f, 3.1918f, -0.0183f, 3.1115f, 0.0119f, 3.0417f, 0.0187f,
        2.9439f, 0.0053f, 2.8708f, -0.0349f, 2.8252f, -0.1022f, 2.8100f, -0.1969f, 2.8100f, -0.5529f,
        2.8025f, -0.5824f,
    ),

    floatArrayOf(
        1.6965f, -0.6454f, 1.6965f, -0.1416f, 1.7013f, -0.1031f, 1.7174f, -0.0869f, 1.7494f, -0.0723f,
        1.7656f, -0.0397f, 1.7536f, -0.0106f, 1.7149f, 0.0000f, 1.4003f, 0.0000f, 1.3617f, -0.0106f,
        1.3496f, -0.0397f, 1.3698f, -0.0749f, 1.4049f, -0.0908f, 1.4189f, -0.1416f, 1.4189f, -0.4950f,
        1.4130f, -0.5260f, 1.3948f, -0.5385f, 1.3648f, -0.5465f, 1.3460f, -0.5780f, 1.3581f, -0.6063f,
        1.3876f, -0.6219f, 1.5394f, -0.6800f, 1.5962f, -0.6996f, 1.6330f, -0.7052f, 1.6749f, -0.6935f,
        1.6947f, -0.6618f,
    ),

    floatArrayOf(
        1.5419f, -0.7798f, 1.4752f, -0.7886f, 1.4240f, -0.8150f, 1.3914f, -0.8565f, 1.3805f, -0.9105f,
        1.3914f, -0.9639f, 1.4240f, -1.0048f, 1.4752f, -1.0307f, 1.5419f, -1.0393f, 1.6087f, -1.0306f,
        1.6600f, -1.0047f, 1.6926f, -0.9639f, 1.7035f, -0.9105f, 1.6926f, -0.8565f, 1.6600f, -0.8150f,
        1.6087f, -0.7886f,
    ),
)

private val WORDMARK_HOLES: Array<FloatArray> = arrayOf(

    floatArrayOf(
        0.3934f, -0.6241f, 0.3629f, -0.6103f, 0.3435f, -0.5793f, 0.3356f, -0.5159f, 0.3419f, -0.4447f,
        0.3580f, -0.3658f, 0.3787f, -0.3059f, 0.4042f, -0.2664f, 0.4348f, -0.2473f, 0.4736f, -0.2490f,
        0.5026f, -0.2732f, 0.5169f, -0.3188f, 0.5168f, -0.3873f, 0.5030f, -0.4765f, 0.4813f, -0.5511f,
        0.4536f, -0.5996f, 0.4196f, -0.6227f,
    ),

    floatArrayOf(
        0.2691f, 0.0827f, 0.2513f, 0.1013f, 0.2413f, 0.1369f, 0.2525f, 0.1885f, 0.2861f, 0.2281f,
        0.3486f, 0.2533f, 0.4465f, 0.2617f, 0.5224f, 0.2579f, 0.5823f, 0.2425f, 0.6118f, 0.2157f,
        0.6186f, 0.1866f, 0.6043f, 0.1548f, 0.5573f, 0.1320f, 0.4673f, 0.1134f, 0.3656f, 0.0992f,
    ),
)
