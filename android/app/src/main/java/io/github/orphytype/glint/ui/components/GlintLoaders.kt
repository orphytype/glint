package io.github.orphytype.glint.ui.components

import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.orphytype.glint.ui.theme.GlintTheme

import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

@Composable
fun RuneSpinner(
    color: Color = GlintTheme.colors.text,
    size: Dp = 20.dp,
    strokeWidth: Dp = 2.dp,
    modifier: Modifier = Modifier,
) {
    val transition = rememberInfiniteTransition(label = "runeSpinner")
    val angle by transition.animateFloat(
        initialValue = 0f,
        targetValue = 360f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 900, easing = LinearEasing),
            repeatMode = RepeatMode.Restart,
        ),
        label = "runeSpinnerAngle",
    )
    Canvas(modifier = modifier.size(size)) {
        val side = minOf(this.size.width, this.size.height).coerceAtLeast(1f)
        val cx = this.size.width * 0.5f
        val cy = this.size.height * 0.5f

        val rIn = side * 0.235f
        val rOut = side * 0.425f
        val strokePx = maxOf(strokeWidth.toPx(), side * 0.085f)
        val baseRad = angle * (PI.toFloat() / 180f)
        val spokes = 8
        for (i in 0 until spokes) {
            val spokeAngle = baseRad - i * (2f * PI.toFloat() / spokes) - PI.toFloat() * 0.5f
            val dirX = cos(spokeAngle)
            val dirY = sin(spokeAngle)

            val alphaFrac = (1f - i * 0.105f).coerceIn(0.24f, 1f)
            drawLine(
                color = color.copy(alpha = color.alpha * alphaFrac),
                start = Offset(cx + dirX * rIn, cy + dirY * rIn),
                end = Offset(cx + dirX * rOut, cy + dirY * rOut),
                strokeWidth = strokePx,
                cap = StrokeCap.Round,
            )
        }
    }
}

@Composable
private fun rememberBonePulse(delayMs: Int = 0): Float {
    val transition = rememberInfiniteTransition(label = "bonePulse")
    val v by transition.animateFloat(
        initialValue = 0.68f,
        targetValue = 1.0f,
        animationSpec = infiniteRepeatable(
            animation = tween(
                durationMillis = 1250,
                delayMillis = delayMs,
                easing = FastOutSlowInEasing,
            ),
            repeatMode = RepeatMode.Reverse,
        ),
        label = "boneAlpha",
    )
    return v
}

@Composable
fun RuneBone(
    modifier: Modifier = Modifier,
    shape: Shape = RoundedCornerShape(8.dp),
    alphaMultiplier: Float = 1f,
    pulse: Float = rememberBonePulse(),
) {
    val isLight = GlintTheme.colors.isLight
    val veilColor = if (isLight) Color(0xFF0F172A) else Color.White
    val brush = Brush.linearGradient(
        0.0f to veilColor.copy(alpha = 0.046f),
        0.5f to veilColor.copy(alpha = 0.088f),
        1.0f to veilColor.copy(alpha = 0.040f),
    )
    Box(
        modifier = modifier
            .graphicsLayer { alpha = (pulse * alphaMultiplier).coerceIn(0f, 1f) }
            .clip(shape)
            .background(brush),
    )
}

private val BONE_TITLES = floatArrayOf(0.56f, 0.40f, 0.48f, 0.62f, 0.36f, 0.52f, 0.44f, 0.58f)
private val BONE_ARTISTS = floatArrayOf(0.30f, 0.24f, 0.34f, 0.26f, 0.22f, 0.32f, 0.25f, 0.28f)

@Composable
fun TrackBones(
    count: Int = 4,
    compact: Boolean = false,
    showCovers: Boolean = true,
    modifier: Modifier = Modifier,
) {
    val pulse = rememberBonePulse()
    val rowH = if (compact) 52.dp else 58.dp
    val coverSz = if (compact) 40.dp else 44.dp
    val coverR = if (compact) 8.dp else 10.dp

    Column(modifier = modifier.fillMaxWidth()) {
        for (i in 0 until count) {
            val fade = if (count >= 4 && i + 2 >= count) {
                if (i + 1 == count) 0.42f else 0.72f
            } else {
                1f
            }
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(rowH)
                    .padding(horizontal = if (compact) 16.dp else 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                if (showCovers) {
                    RuneBone(
                        modifier = Modifier.size(coverSz),
                        shape = RoundedCornerShape(coverR),
                        alphaMultiplier = fade,
                        pulse = pulse,
                    )
                } else {
                    Box(modifier = Modifier.width(22.dp), contentAlignment = Alignment.Center) {
                        RuneBone(
                            modifier = Modifier.size(12.dp),
                            shape = CircleShape,
                            alphaMultiplier = fade,
                            pulse = pulse,
                        )
                    }
                }
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(7.dp),
                ) {
                    RuneBone(
                        modifier = Modifier
                            .fillMaxWidth(BONE_TITLES[i % BONE_TITLES.size])
                            .height(12.5.dp),
                        shape = RoundedCornerShape(6.dp),
                        alphaMultiplier = fade,
                        pulse = pulse,
                    )
                    RuneBone(
                        modifier = Modifier
                            .fillMaxWidth(BONE_ARTISTS[i % BONE_ARTISTS.size])
                            .height(9.5.dp),
                        shape = RoundedCornerShape(5.dp),
                        alphaMultiplier = fade,
                        pulse = pulse,
                    )
                }
                if (!compact) {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        RuneBone(
                            modifier = Modifier.size(18.dp),
                            shape = CircleShape,
                            alphaMultiplier = fade,
                            pulse = pulse,
                        )
                        RuneBone(
                            modifier = Modifier.size(18.dp, 6.dp),
                            shape = RoundedCornerShape(3.dp),
                            alphaMultiplier = fade,
                            pulse = pulse,
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun ArtistRowBones(
    count: Int = 5,
    cardSize: Dp = 116.dp,
    modifier: Modifier = Modifier,
) {
    val pulse = rememberBonePulse()
    LazyRow(
        modifier = modifier.fillMaxWidth(),
        contentPadding = PaddingValues(horizontal = 16.dp),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
        userScrollEnabled = false,
    ) {
        items(count) {
            Column(
                modifier = Modifier.width(cardSize),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                RuneBone(
                    modifier = Modifier.size(cardSize),
                    shape = CircleShape,
                    pulse = pulse,
                )
                RuneBone(
                    modifier = Modifier.size(cardSize * 0.72f, 11.dp),
                    shape = RoundedCornerShape(5.dp),
                    pulse = pulse,
                )
            }
        }
    }
}

@Composable
fun CardShelfBones(
    cardCount: Int = 4,
    cardSize: Dp = 148.dp,
    showHeader: Boolean = true,
    modifier: Modifier = Modifier,
) {
    val pulse = rememberBonePulse()
    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (showHeader) {
            RuneBone(
                modifier = Modifier
                    .padding(horizontal = 16.dp)
                    .size(164.dp, 20.dp),
                shape = RoundedCornerShape(8.dp),
                pulse = pulse,
            )
        }
        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            userScrollEnabled = false,
        ) {
            items(cardCount) {
                Column(
                    modifier = Modifier.width(cardSize),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    RuneBone(
                        modifier = Modifier.size(cardSize),
                        shape = RoundedCornerShape(16.dp),
                        pulse = pulse,
                    )
                    RuneBone(
                        modifier = Modifier.size(cardSize * 0.78f, 12.dp),
                        shape = RoundedCornerShape(6.dp),
                        pulse = pulse,
                    )
                    RuneBone(
                        modifier = Modifier.size(cardSize * 0.52f, 10.dp),
                        shape = RoundedCornerShape(5.dp),
                        pulse = pulse,
                    )
                }
            }
        }
    }
}

@Composable
fun ExploreSkeleton(modifier: Modifier = Modifier) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .statusBarsPadding()
            .padding(top = 64.dp),
        verticalArrangement = Arrangement.spacedBy(26.dp),
    ) {
        CardShelfBones(cardCount = 3, cardSize = 152.dp)
        CardShelfBones(cardCount = 3, cardSize = 148.dp)
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            RuneBone(
                modifier = Modifier
                    .padding(horizontal = 16.dp)
                    .size(120.dp, 20.dp),
                shape = RoundedCornerShape(8.dp),
            )
            TrackBones(count = 5)
        }
    }
}

@Composable
fun DetailHeroSkeleton(
    roundHero: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val pulse = rememberBonePulse()
    val isLight = GlintTheme.colors.isLight
    val veilColor = if (isLight) Color(0xFF0F172A) else Color.White

    Column(
        modifier = modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .background(
                    Brush.verticalGradient(
                        0.0f to veilColor.copy(alpha = 0.065f),
                        0.45f to veilColor.copy(alpha = 0.032f),
                        1.0f to Color.Transparent,
                    ),
                )
                .statusBarsPadding()
                .padding(top = 62.dp, bottom = 22.dp),
            contentAlignment = Alignment.Center,
        ) {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                RuneBone(
                    modifier = Modifier.size(if (roundHero) 176.dp else 210.dp),
                    shape = if (roundHero) CircleShape else RoundedCornerShape(22.dp),
                    pulse = pulse,
                )
                RuneBone(
                    modifier = Modifier.size(196.dp, 24.dp),
                    shape = RoundedCornerShape(9.dp),
                    pulse = pulse,
                )
                RuneBone(
                    modifier = Modifier.size(132.dp, 13.dp),
                    shape = RoundedCornerShape(6.dp),
                    pulse = pulse,
                )
                Row(
                    modifier = Modifier.padding(top = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(18.dp),
                ) {
                    repeat(3) {
                        RuneBone(
                            modifier = Modifier.size(52.dp),
                            shape = CircleShape,
                            pulse = pulse,
                        )
                    }
                }
            }
        }
        Spacer(Modifier.height(6.dp))
        TrackBones(count = 6)
    }
}

@Composable
fun LyricsBones(
    fg: Color = Color.White,
    modifier: Modifier = Modifier,
) {
    val widths = floatArrayOf(0.66f, 0.50f, 0.72f, 0.44f, 0.58f)
    Column(
        modifier = modifier
            .fillMaxWidth()
            .padding(vertical = 48.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        widths.forEachIndexed { idx, frac ->
            val pulse = rememberBonePulse(delayMs = idx * 140)
            Box(
                modifier = Modifier
                    .fillMaxWidth(frac)
                    .height(22.dp)
                    .graphicsLayer { alpha = (0.45f + 0.55f * pulse) * 0.14f }
                    .clip(RoundedCornerShape(8.dp))
                    .background(fg),
            )
        }
    }
}
