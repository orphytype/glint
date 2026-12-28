package io.github.orphytype.glint.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.orphytype.glint.ui.theme.GlintTheme
import kotlin.math.roundToInt

private const val MAX_SAMPLES = 240
private const val UPDATE_INTERVAL_NS = 500_000_000L
private const val MAX_VALID_FRAME_NS = 2_000_000_000L

@Composable
fun FpsOverlay(
    enabled: Boolean,
    modifier: Modifier = Modifier,
) {
    if (!enabled) return

    val colors = GlintTheme.colors
    val view = LocalView.current
    val refreshHz = remember(view) {
        @Suppress("DEPRECATION")
        view.display?.refreshRate?.takeIf { it in 20f..360f } ?: 60f
    }

    var fps by remember { mutableIntStateOf(0) }
    var low1 by remember { mutableIntStateOf(0) }

    LaunchedEffect(Unit) {
        val deltas = LongArray(MAX_SAMPLES)
        val scratch = LongArray(MAX_SAMPLES)
        var head = 0
        var count = 0
        var lastFrameNs = 0L
        var lastUpdateNs = 0L

        while (true) {
            withFrameNanos { nowNs ->
                if (lastFrameNs != 0L) {
                    val dtNs = nowNs - lastFrameNs
                    if (dtNs in 1L..MAX_VALID_FRAME_NS) {
                        deltas[head] = dtNs
                        head = (head + 1) % MAX_SAMPLES
                        if (count < MAX_SAMPLES) count++
                    }
                }
                lastFrameNs = nowNs

                if (lastUpdateNs == 0L) {
                    lastUpdateNs = nowNs
                } else if (nowNs - lastUpdateNs >= UPDATE_INTERVAL_NS && count > 0) {
                    lastUpdateNs = nowNs
                    var sumNs = 0L
                    for (i in 0 until count) {
                        val v = deltas[i]
                        scratch[i] = v
                        sumNs += v
                    }
                    if (sumNs > 0L) {
                        scratch.sort(0, count)
                        val avgFps = (count * 1_000_000_000.0 / sumNs).roundToInt().coerceAtLeast(1)
                        val lowCount = (count / 100).coerceAtLeast(1)
                        var lowSumNs = 0L
                        for (i in count - lowCount until count) {
                            lowSumNs += scratch[i]
                        }
                        val lowFps = if (lowSumNs > 0L) {
                            (lowCount * 1_000_000_000.0 / lowSumNs).roundToInt().coerceIn(1, avgFps)
                        } else {
                            avgFps
                        }
                        fps = avgFps
                        low1 = lowFps
                    }
                }
            }
        }
    }

    val dotColor = when {
        fps == 0 -> colors.text3
        fps >= refreshHz * 0.85f -> Color(0xFF34C759)
        fps >= refreshHz * 0.55f -> Color(0xFFFFD60A)
        else -> Color(0xFFFF453A)
    }
    val bgColor = if (colors.isLight) Color(0xDDF4F4F6) else Color(0xCC111216)
    val rimColor = if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.12f)
    val textColor = if (colors.isLight) Color(0xFF141418) else Color(0xFFF2F2F7)
    val subColor = if (colors.isLight) Color(0xFF5A5A62) else Color(0xFFAEAEB6)

    val labelText = if (fps > 0) "$fps" else "—"
    val lowText = if (low1 > 0) "$low1" else "—"
    val numStyle = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontSize = 11.sp,
        fontWeight = FontWeight.SemiBold,
        fontFeatureSettings = "tnum",
        lineHeight = 13.sp,
    )
    val capStyle = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontSize = 10.sp,
        fontWeight = FontWeight.Medium,
        fontFeatureSettings = "tnum",
        lineHeight = 13.sp,
    )

    Row(
        modifier = modifier
            .clip(RoundedCornerShape(9.dp))
            .background(bgColor)
            .border(0.5.dp, rimColor, RoundedCornerShape(9.dp))
            .padding(horizontal = 8.dp, vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(5.dp),
    ) {
        Box(
            modifier = Modifier
                .size(6.dp)
                .clip(CircleShape)
                .background(dotColor),
        )
        Text(text = labelText, style = numStyle, color = textColor)
        Text(text = "FPS", style = capStyle, color = subColor)
        Text(text = "·", style = capStyle, color = subColor.copy(alpha = 0.6f))
        Text(text = "1%", style = capStyle, color = subColor)
        Text(text = lowText, style = numStyle, color = textColor.copy(alpha = 0.88f))
    }
}
