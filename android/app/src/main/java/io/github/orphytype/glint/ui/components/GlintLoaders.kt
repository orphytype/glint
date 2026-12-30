package io.github.orphytype.glint.ui.components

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
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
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
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalConfiguration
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
private fun rememberShimmerProgress(): Float {
    val transition = rememberInfiniteTransition(label = "glintShimmer")
    val progress by transition.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(
            animation = tween(
                durationMillis = 1350,
                easing = LinearEasing,
            ),
            repeatMode = RepeatMode.Restart,
        ),
        label = "glintShimmerPhase",
    )
    return progress
}

private fun shimmerBrush(
    progress: Float,
    phaseOffset: Float,
    isLight: Boolean,
): Brush {
    val baseColor = if (isLight) Color(0xFF0F172A) else Color.White
    val baseA = if (isLight) 0.052f else 0.055f
    val peakA = if (isLight) 0.115f else 0.135f
    // Continuous diagonal sweep with generous off-screen margin so loop restarts are invisible.
    val p = (progress + phaseOffset) % 1f
    val sweep = -520f + p * 1760f
    return Brush.linearGradient(
        colors = listOf(
            baseColor.copy(alpha = baseA),
            baseColor.copy(alpha = baseA),
            baseColor.copy(alpha = peakA),
            baseColor.copy(alpha = baseA),
            baseColor.copy(alpha = baseA),
        ),
        start = Offset(sweep - 260f, (sweep - 260f) * 0.35f),
        end = Offset(sweep + 260f, (sweep + 260f) * 0.35f + 160f),
    )
}

@Composable
fun RuneBone(
    modifier: Modifier = Modifier,
    shape: Shape = RoundedCornerShape(8.dp),
    alphaMultiplier: Float = 1f,
    shimmer: Float = rememberShimmerProgress(),
    phaseOffset: Float = 0f,
) {
    val isLight = GlintTheme.colors.isLight
    val brush = shimmerBrush(shimmer, phaseOffset, isLight)
    Box(
        modifier = modifier
            .graphicsLayer { alpha = alphaMultiplier.coerceIn(0f, 1f) }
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
    val shimmer = rememberShimmerProgress()
    val rowH = if (compact) 52.dp else 58.dp
    val coverSz = if (compact) 40.dp else 44.dp
    val coverR = if (compact) 8.dp else 10.dp

    Column(modifier = modifier.fillMaxWidth()) {
        for (i in 0 until count) {
            val phase = (i * 0.055f) % 1f
            val fade = if (count >= 4 && i + 2 >= count) {
                if (i + 1 == count) 0.42f else 0.72f
            } else {
                1f
            }
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(rowH)
                    .padding(horizontal = if (compact) 16.dp else 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                if (showCovers) {
                    RuneBone(
                        modifier = Modifier.size(coverSz),
                        shape = RoundedCornerShape(coverR),
                        alphaMultiplier = fade,
                        shimmer = shimmer,
                        phaseOffset = phase,
                    )
                } else {
                    Box(modifier = Modifier.width(22.dp), contentAlignment = Alignment.Center) {
                        RuneBone(
                            modifier = Modifier.size(14.dp, 11.dp),
                            shape = RoundedCornerShape(5.dp),
                            alphaMultiplier = fade,
                            shimmer = shimmer,
                            phaseOffset = phase,
                        )
                    }
                }
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    RuneBone(
                        modifier = Modifier
                            .fillMaxWidth(BONE_TITLES[i % BONE_TITLES.size])
                            .height(12.5.dp),
                        shape = RoundedCornerShape(6.dp),
                        alphaMultiplier = fade,
                        shimmer = shimmer,
                        phaseOffset = phase + 0.03f,
                    )
                    RuneBone(
                        modifier = Modifier
                            .fillMaxWidth(BONE_ARTISTS[i % BONE_ARTISTS.size])
                            .height(9.5.dp),
                        shape = RoundedCornerShape(5.dp),
                        alphaMultiplier = fade,
                        shimmer = shimmer,
                        phaseOffset = phase + 0.05f,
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
                            shimmer = shimmer,
                            phaseOffset = phase + 0.07f,
                        )
                        RuneBone(
                            modifier = Modifier.size(18.dp, 6.dp),
                            shape = RoundedCornerShape(3.dp),
                            alphaMultiplier = fade,
                            shimmer = shimmer,
                            phaseOffset = phase + 0.09f,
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
    cardSize: Dp = 114.dp,
    modifier: Modifier = Modifier,
) {
    val shimmer = rememberShimmerProgress()
    LazyRow(
        modifier = modifier.fillMaxWidth(),
        contentPadding = PaddingValues(horizontal = 16.dp),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
        userScrollEnabled = false,
    ) {
        items(count) { idx ->
            val phase = (idx * 0.07f) % 1f
            Column(
                modifier = Modifier.width(cardSize),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                RuneBone(
                    modifier = Modifier.size(cardSize),
                    shape = CircleShape,
                    shimmer = shimmer,
                    phaseOffset = phase,
                )
                RuneBone(
                    modifier = Modifier.size(cardSize * 0.70f, 11.5.dp),
                    shape = RoundedCornerShape(5.5.dp),
                    shimmer = shimmer,
                    phaseOffset = phase + 0.04f,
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
    val shimmer = rememberShimmerProgress()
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
                shimmer = shimmer,
            )
        }
        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            userScrollEnabled = false,
        ) {
            items(cardCount) { idx ->
                val phase = (idx * 0.075f) % 1f
                Column(
                    modifier = Modifier.width(cardSize),
                    verticalArrangement = Arrangement.spacedBy(7.dp),
                ) {
                    RuneBone(
                        modifier = Modifier.size(cardSize),
                        shape = RoundedCornerShape(18.dp),
                        shimmer = shimmer,
                        phaseOffset = phase,
                    )
                    RuneBone(
                        modifier = Modifier.size(cardSize * 0.78f, 12.dp),
                        shape = RoundedCornerShape(6.dp),
                        shimmer = shimmer,
                        phaseOffset = phase + 0.04f,
                    )
                    RuneBone(
                        modifier = Modifier.size(cardSize * 0.52f, 10.dp),
                        shape = RoundedCornerShape(5.dp),
                        shimmer = shimmer,
                        phaseOffset = phase + 0.06f,
                    )
                }
            }
        }
    }
}

@Composable
fun ExploreSkeleton(modifier: Modifier = Modifier) {
    val shimmer = rememberShimmerProgress()
    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(24.dp),
    ) {
        // Wave cards shelf matching ExploreWavesShelf (126dp x 102dp, 22dp radius)
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            RuneBone(
                modifier = Modifier
                    .padding(horizontal = 16.dp)
                    .size(124.dp, 20.dp),
                shape = RoundedCornerShape(8.dp),
                shimmer = shimmer,
            )
            LazyRow(
                contentPadding = PaddingValues(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                userScrollEnabled = false,
            ) {
                items(4) { idx ->
                    RuneBone(
                        modifier = Modifier.size(126.dp, 102.dp),
                        shape = RoundedCornerShape(22.dp),
                        shimmer = shimmer,
                        phaseOffset = idx * 0.07f,
                    )
                }
            }
        }
        CardShelfBones(cardCount = 4, cardSize = 152.dp)
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            RuneBone(
                modifier = Modifier
                    .padding(horizontal = 16.dp)
                    .size(116.dp, 20.dp),
                shape = RoundedCornerShape(8.dp),
                shimmer = shimmer,
                phaseOffset = 0.14f,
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
    val shimmer = rememberShimmerProgress()
    val config = LocalConfiguration.current
    val isLight = GlintTheme.colors.isLight
    val veilColor = if (isLight) Color(0xFF0F172A) else Color.White

    if (roundHero) {
        // Matches ArtistScreen full-bleed banner hero height & bottom-anchored title + actions.
        val statusTop = WindowInsets.statusBars.asPaddingValues().calculateTopPadding()
        val heroH = (config.screenWidthDp * 1.14f).coerceIn(404f, 496f).dp + statusTop
        Column(
            modifier = modifier.fillMaxWidth(),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(heroH)
                    .background(
                        Brush.verticalGradient(
                            0.0f to veilColor.copy(alpha = 0.08f),
                            0.55f to veilColor.copy(alpha = 0.04f),
                            1.0f to Color.Transparent,
                        ),
                    ),
                contentAlignment = Alignment.BottomCenter,
            ) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 20.dp, vertical = 18.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    RuneBone(
                        modifier = Modifier.size(214.dp, 30.dp),
                        shape = RoundedCornerShape(10.dp),
                        shimmer = shimmer,
                    )
                    RuneBone(
                        modifier = Modifier.size(144.dp, 13.dp),
                        shape = RoundedCornerShape(6.dp),
                        shimmer = shimmer,
                        phaseOffset = 0.05f,
                    )
                    Row(
                        modifier = Modifier.padding(top = 6.dp),
                        horizontalArrangement = Arrangement.spacedBy(18.dp),
                    ) {
                        repeat(3) { idx ->
                            Column(
                                modifier = Modifier.width(70.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(7.dp),
                            ) {
                                RuneBone(
                                    modifier = Modifier.size(52.dp),
                                    shape = CircleShape,
                                    shimmer = shimmer,
                                    phaseOffset = 0.08f + idx * 0.05f,
                                )
                                RuneBone(
                                    modifier = Modifier.size(48.dp, 10.dp),
                                    shape = RoundedCornerShape(5.dp),
                                    shimmer = shimmer,
                                    phaseOffset = 0.10f + idx * 0.05f,
                                )
                            }
                        }
                    }
                }
            }
            Spacer(Modifier.height(10.dp))
            TrackBones(count = 5)
        }
        return
    }

    // Matches AlbumScreen / PlaylistScreen hero coverSide = (screenWidthDp * 0.68f).coerceIn(236f, 296f)
    val coverSide = (config.screenWidthDp * 0.68f).coerceIn(236f, 296f).dp
    Column(
        modifier = modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .background(
                    Brush.verticalGradient(
                        0.0f to veilColor.copy(alpha = 0.068f),
                        0.48f to veilColor.copy(alpha = 0.032f),
                        1.0f to Color.Transparent,
                    ),
                )
                .statusBarsPadding()
                .padding(top = 66.dp, bottom = 18.dp, start = 16.dp, end = 16.dp),
            contentAlignment = Alignment.Center,
        ) {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                RuneBone(
                    modifier = Modifier.size(coverSide),
                    shape = RoundedCornerShape(22.dp),
                    shimmer = shimmer,
                )
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    RuneBone(
                        modifier = Modifier.size(216.dp, 24.dp),
                        shape = RoundedCornerShape(9.dp),
                        shimmer = shimmer,
                        phaseOffset = 0.05f,
                    )
                    RuneBone(
                        modifier = Modifier.size(142.dp, 13.dp),
                        shape = RoundedCornerShape(6.dp),
                        shimmer = shimmer,
                        phaseOffset = 0.08f,
                    )
                }
                Row(
                    modifier = Modifier.padding(top = 2.dp),
                    horizontalArrangement = Arrangement.spacedBy(18.dp),
                ) {
                    repeat(3) { idx ->
                        Column(
                            modifier = Modifier.width(70.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(7.dp),
                        ) {
                            RuneBone(
                                modifier = Modifier.size(52.dp),
                                shape = CircleShape,
                                shimmer = shimmer,
                                phaseOffset = 0.10f + idx * 0.05f,
                            )
                            RuneBone(
                                modifier = Modifier.size(48.dp, 10.dp),
                                shape = RoundedCornerShape(5.dp),
                                shimmer = shimmer,
                                phaseOffset = 0.12f + idx * 0.05f,
                            )
                        }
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
    val shimmer = rememberShimmerProgress()
    val widths = floatArrayOf(0.66f, 0.50f, 0.72f, 0.44f, 0.58f)
    Column(
        modifier = modifier
            .fillMaxWidth()
            .padding(vertical = 48.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        widths.forEachIndexed { idx, frac ->
            val p = (shimmer + idx * 0.085f) % 1f
            val sweep = -480f + p * 1680f
            val brush = Brush.linearGradient(
                colors = listOf(
                    fg.copy(alpha = 0.08f),
                    fg.copy(alpha = 0.08f),
                    fg.copy(alpha = 0.22f),
                    fg.copy(alpha = 0.08f),
                    fg.copy(alpha = 0.08f),
                ),
                start = Offset(sweep - 240f, 0f),
                end = Offset(sweep + 240f, 80f),
            )
            Box(
                modifier = Modifier
                    .fillMaxWidth(frac)
                    .height(22.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .background(brush),
            )
        }
    }
}
