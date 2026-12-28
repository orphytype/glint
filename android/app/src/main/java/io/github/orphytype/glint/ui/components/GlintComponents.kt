package io.github.orphytype.glint.ui.components

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.horizontalDrag
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.layout
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withLink
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.floor
import coil3.compose.AsyncImage
import coil3.request.ImageRequest
import dev.chrisbanes.haze.HazeInput
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.blur.HazeBlurStyle
import dev.chrisbanes.haze.blur.HazeColorEffect
import dev.chrisbanes.haze.blur.hazeBlur
import io.github.orphytype.glint.core.DevicePerf
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.shaders.glintFrostRim
import io.github.orphytype.glint.ui.shaders.rememberShaderTimeState
import io.github.orphytype.glint.ui.theme.GlintTheme
import kotlinx.coroutines.delay
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.model.formatTime
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlin.math.sin

@Composable
fun GlintGlassSurface(
    hazeState: HazeState?,
    shape: Shape = RoundedCornerShape(20.dp),
    cornerRadius: Dp = 20.dp,
    frostStrength: Float = 0.85f,
    seed: Float = 1f,
    tintOverride: Color? = null,
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit,
) {
    val colors = GlintTheme.colors
    val density = LocalDensity.current
    val radiusPx = with(density) { cornerRadius.toPx() }
    val useBlur = hazeState != null && DevicePerf.useLiveHazeBlur
    val tint = tintOverride ?: if (colors.isLight) {
        Color.White.copy(alpha = if (useBlur) 0.58f else 0.86f)
    } else {
        Color(0xFF14161D).copy(alpha = if (useBlur) 0.42f else 0.78f)
    }

    val blurMod = if (useBlur && hazeState != null) {
        val blurDp = DevicePerf.blurRadiusDp.dp
        Modifier.hazeBlur(
            input = HazeInput.Sources(hazeState),
            style = HazeBlurStyle {
                blurEnabled(true)
                blurRadius(blurDp)
                noiseFactor(0f)
                backgroundColor(colors.bg)
                colorEffects(listOf(HazeColorEffect.tint(tint)))
            },
        )
    } else {
        Modifier.background(tint)
    }

    Box(
        modifier = modifier
            .clip(shape)
            .then(blurMod)
            .glintFrostRim(
                radiusPx = radiusPx,
                density = density.density,
                frostStrength = frostStrength,
                isLight = colors.isLight,
                seed = seed,
            ),
        content = content,
    )
}

@Composable
fun GlintGlassIconButton(
    icon: ImageVector,
    contentDescription: String?,
    onClick: () -> Unit,
    hazeState: HazeState? = null,
    size: Dp = 42.dp,
    iconSize: Dp = 20.dp,
    tint: Color = GlintTheme.colors.text,
    tintOverride: Color? = null,
    frostStrength: Float = 0.85f,
    seed: Float = 1f,
    modifier: Modifier = Modifier,
) {
    GlintGlassSurface(
        hazeState = hazeState,
        shape = CircleShape,
        cornerRadius = size / 2,
        frostStrength = frostStrength,
        seed = seed,
        tintOverride = tintOverride,
        modifier = modifier
            .size(size)
            .clickable {
                Haptics.light()
                onClick()
            },
    ) {
        Icon(
            imageVector = icon,
            contentDescription = contentDescription,
            tint = tint,
            modifier = Modifier
                .size(iconSize)
                .align(Alignment.Center),
        )
    }
}

@Composable
fun MorphPlayPauseIcon(
    playing: Boolean,
    tint: Color,
    modifier: Modifier = Modifier.size(28.dp),
    loading: Boolean = false,
) {
    val t by animateFloatAsState(
        targetValue = if (playing) 1f else 0f,
        animationSpec = spring(
            dampingRatio = 0.78f,
            stiffness = Spring.StiffnessMediumLow,
        ),
        label = "playPauseMorph",
    )

    // Hold off showing the spinner during fast track switches (< 280ms) so the button does not flicker.
    var showLoader by remember { mutableStateOf(false) }
    LaunchedEffect(loading) {
        if (loading) {
            kotlinx.coroutines.delay(280L)
            showLoader = true
        } else {
            showLoader = false
        }
    }

    val loadT by animateFloatAsState(
        targetValue = if (showLoader) 1f else 0f,
        animationSpec = spring(
            dampingRatio = 0.86f,
            stiffness = Spring.StiffnessMedium,
        ),
        label = "playLoadMorph",
    )

    var spinDeg by remember { mutableFloatStateOf(0f) }
    LaunchedEffect(loadT > 0.01f) {
        if (loadT <= 0.01f) return@LaunchedEffect
        var lastNs = withFrameNanos { it }
        while (true) {
            val nowNs = withFrameNanos { it }
            val dtSec = ((nowNs - lastNs) / 1_000_000_000f).coerceIn(0f, 0.05f)
            lastNs = nowNs
            spinDeg = (spinDeg + dtSec * 360f) % 360f
        }
    }

    Canvas(modifier = modifier) {
        val w = size.width
        val h = size.height
        val s = minOf(w, h)
        fun lerp(a: Float, b: Float) = a + (b - a) * t

        val playAlpha = (1f - loadT * 1.35f).coerceIn(0f, 1f)
        if (playAlpha > 0.01f) {
            val playScale = 1f - 0.36f * loadT
            val playTint = tint.copy(alpha = tint.alpha * playAlpha)
            val strokeW = s * 0.085f
            val roundStroke = Stroke(width = strokeW, cap = StrokeCap.Round, join = StrokeJoin.Round)
            scale(scaleX = playScale, scaleY = playScale, pivot = center) {
                val left = Path().apply {
                    moveTo(lerp(w * 0.28f, w * 0.25f), lerp(h * 0.19f, h * 0.21f))
                    lineTo(lerp(w * 0.56f, w * 0.39f), lerp(h * 0.35f, h * 0.21f))
                    lineTo(lerp(w * 0.56f, w * 0.39f), lerp(h * 0.65f, h * 0.79f))
                    lineTo(lerp(w * 0.28f, w * 0.25f), lerp(h * 0.81f, h * 0.79f))
                    close()
                }
                val right = Path().apply {
                    moveTo(lerp(w * 0.54f, w * 0.61f), lerp(h * 0.34f, h * 0.21f))
                    lineTo(lerp(w * 0.82f, w * 0.75f), lerp(h * 0.50f, h * 0.21f))
                    lineTo(lerp(w * 0.82f, w * 0.75f), lerp(h * 0.50f, h * 0.79f))
                    lineTo(lerp(w * 0.54f, w * 0.61f), lerp(h * 0.66f, h * 0.79f))
                    close()
                }
                drawPath(left, playTint, style = Fill)
                drawPath(left, playTint, style = roundStroke)
                drawPath(right, playTint, style = Fill)
                drawPath(right, playTint, style = roundStroke)
            }
        }

        val spinAlpha = ((loadT - 0.14f) / 0.86f).coerceIn(0f, 1f)
        if (spinAlpha > 0.01f) {
            val spinScale = 0.62f + 0.38f * loadT
            val outerR = s * 0.40f
            val innerR = s * 0.21f
            val spokeW = (s * 0.095f).coerceAtLeast(1.8.dp.toPx())
            scale(scaleX = spinScale, scaleY = spinScale, pivot = center) {
                rotate(degrees = spinDeg, pivot = center) {
                    for (i in 0 until 8) {
                        val angleRad = (i * 45.0) * (kotlin.math.PI / 180.0)
                        val cosA = kotlin.math.cos(angleRad).toFloat()
                        val sinA = kotlin.math.sin(angleRad).toFloat()
                        val spokeAlpha = (0.30f + 0.70f * ((i + 1) / 8f)) * spinAlpha
                        drawLine(
                            color = tint.copy(alpha = tint.alpha * spokeAlpha),
                            start = Offset(center.x + cosA * innerR, center.y + sinA * innerR),
                            end = Offset(center.x + cosA * outerR, center.y + sinA * outerR),
                            strokeWidth = spokeW,
                            cap = StrokeCap.Round,
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun InteractiveMarqueeText(
    text: String,
    style: TextStyle,
    color: Color,
    modifier: Modifier = Modifier,
) {
    val scrollState = rememberScrollState()
    var lastInteractionAt by remember { mutableStateOf(0L) }

    LaunchedEffect(text, scrollState.maxValue) {
        if (scrollState.maxValue <= 0) return@LaunchedEffect
        scrollState.scrollTo(0)
        delay(1600)
        var forward = true
        while (true) {
            if (scrollState.isScrollInProgress) {
                lastInteractionAt = System.currentTimeMillis()
                delay(120)
                continue
            }
            if (System.currentTimeMillis() - lastInteractionAt < 1800) {
                delay(180)
                continue
            }
            val step = if (forward) 1 else -1
            val next = (scrollState.value + step).coerceIn(0, scrollState.maxValue)
            scrollState.scrollTo(next)
            if (next >= scrollState.maxValue) {
                forward = false
                delay(1400)
            } else if (next <= 0) {
                forward = true
                delay(1800)
            } else {
                delay(22)
            }
        }
    }

    Row(
        modifier = modifier.horizontalScroll(scrollState),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = text,
            style = style,
            color = color,
            maxLines = 1,
            softWrap = false,
        )
    }
}

private fun wfFract(x: Float): Float = x - floor(x)

private fun wfHash21(x: Float, y: Float): Float {
    var px = wfFract(x * 0.1031f)
    var py = wfFract(y * 0.1031f)
    var pz = wfFract(x * 0.1031f)
    val d = px * (py + 33.33f) + py * (pz + 33.33f) + pz * (px + 33.33f)
    px += d
    py += d
    pz += d
    return wfFract((px + py) * pz)
}

private fun wfBarNoise(x: Float, seed: Float): Float {
    val i = floor(x)
    val f = x - i
    val u = f * f * (3f - 2f * f)
    val a = wfHash21(i, seed)
    val b = wfHash21(i + 1f, seed)
    return a + (b - a) * u
}

private fun wfSyntheticWave(idx: Float, seed: Float): Float {
    val n = wfBarNoise(idx * 0.18f, seed)
    val d = wfHash21(idx, seed * 1.7f)
    return 0.15f + 0.32f * (0.72f * n + 0.28f * d)
}

private fun wfWaveHeight(v: Float): Float = 0.06f + 0.48f * v.coerceIn(0f, 1f)

private fun trackWaveSeed(trackId: String): Float {
    var h = 13u
    for (b in trackId.toByteArray()) {
        h = h * 31u + (b.toInt() and 0xff).toUInt()
    }
    return (h % 997u).toFloat() + 0.37f
}

@Composable
fun WaveformSeekBar(
    positionMs: Long,
    durationMs: Long,
    peaks: List<Float>,
    activeColor: Color,
    inactiveColor: Color,
    onSeekMs: (Long) -> Unit,
    modifier: Modifier = Modifier,
    trackId: String = "",
    playing: Boolean = false,
    reduceMotion: Boolean = false,
) {
    var dragging by remember { mutableStateOf(false) }
    var dragFrac by remember { mutableFloatStateOf(0f) }
    var widthPx by remember { mutableIntStateOf(1) }
    var lastHapticBucket by remember { mutableIntStateOf(-1) }

    val targetSeed = remember(trackId) { trackWaveSeed(trackId) }
    var prevSeed by remember { mutableFloatStateOf(targetSeed) }
    var activeSeed by remember { mutableFloatStateOf(targetSeed) }
    val morph = remember { Animatable(1f) }
    LaunchedEffect(targetSeed) {
        if (targetSeed != activeSeed) {
            prevSeed = activeSeed
            activeSeed = targetSeed
            if (reduceMotion) {
                morph.snapTo(1f)
            } else {
                morph.snapTo(0f)
                morph.animateTo(1f, tween(340, easing = FastOutSlowInEasing))
            }
        }
    }

    val liveMix by animateFloatAsState(
        targetValue = if (playing && !reduceMotion) 1f else 0f,
        animationSpec = tween(260),
        label = "wf-live-mix",
    )
    val timeState = rememberShaderTimeState(enabled = playing && !reduceMotion)

    val progress = if (dragging) {
        dragFrac
    } else if (durationMs > 0L) {
        (positionMs.toFloat() / durationMs.toFloat()).coerceIn(0f, 1f)
    } else {
        0f
    }

    val uiDensity = LocalDensity.current
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(24.dp)
            .onSizeChanged { widthPx = it.width.coerceAtLeast(1) },
    ) {

        if (dragging && durationMs > 0L) {
            val previewMs = (dragFrac * durationMs).toLong().coerceIn(0L, durationMs)
            val liftYPx = with(uiDensity) { (-36).dp.roundToPx() }
            Box(
                modifier = Modifier
                    .layout { measurable, constraints ->
                        val placeable = measurable.measure(constraints.copy(minWidth = 0, minHeight = 0))
                        layout(0, 0) {
                            val half = placeable.width / 2
                            val cx = (dragFrac * widthPx).roundToInt().coerceIn(half, (widthPx - half).coerceAtLeast(half))
                            placeable.placeRelative(cx - half, liftYPx)
                        }
                    }
                    .background(Color(0xF014151B), RoundedCornerShape(10.dp))
                    .border(0.7.dp, Color.White.copy(alpha = 0.20f), RoundedCornerShape(10.dp))
                    .padding(horizontal = 9.dp, vertical = 4.dp),
            ) {
                Text(
                    text = formatTime(previewMs.toULong()),
                    color = Color.White,
                    fontSize = 11.5.sp,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        }

        Canvas(
            modifier = Modifier
                .fillMaxWidth()
                .height(24.dp)
                .pointerInput(durationMs) {
                    if (durationMs <= 0L) return@pointerInput
                    awaitEachGesture {
                        val down = awaitFirstDown(requireUnconsumed = false)
                        val w = size.width.toFloat().coerceAtLeast(1f)
                        var frac = (down.position.x / w).coerceIn(0f, 1f)
                        var moved = false
                        dragging = true
                        dragFrac = frac
                        lastHapticBucket = (frac * 24).toInt()
                        Haptics.tick()
                        val dragDone = horizontalDrag(down.id) { change ->
                            moved = true
                            change.consume()
                            frac = (change.position.x / w).coerceIn(0f, 1f)
                            dragFrac = frac
                            val bucket = (frac * 24).toInt()
                            if (bucket != lastHapticBucket) {
                                lastHapticBucket = bucket
                                Haptics.tick()
                            }
                        }
                        dragging = false
                        if (dragDone || !moved) {
                            onSeekMs((frac * durationMs).toLong())
                        }
                    }
                },
        ) {

            val hDp = size.height / density
            val pitchDp = if (hDp < 24f) 5.0f else 6.0f
            val barWDp = if (hDp < 24f) 2.5f else 3.0f
            val widthDp = size.width / density
            val count = floor(widthDp / pitchDp).toInt().coerceAtLeast(1)
            val stepX = size.width / count.toFloat()
            val barWPx = (barWDp * density).coerceAtMost(stepX * 0.65f)
            val maxH = (size.height - 2.dp.toPx()).coerceAtLeast(barWPx)
            val centerY = size.height * 0.5f
            val t = timeState.value
            val m = morph.value
            val sm = m * m * (3f - 2f * m)
            val useRealPeaks = peaks.size >= 24

            for (i in 0 until count) {
                val idxF = i.toFloat()
                val xNorm = (idxF + 0.5f) / count.toFloat()
                val baseH = if (useRealPeaks) {
                    val fPos = (xNorm * (peaks.size - 1)).coerceIn(0f, (peaks.size - 1).toFloat())
                    val i0 = floor(fPos).toInt().coerceIn(0, peaks.lastIndex)
                    val i1 = (i0 + 1).coerceAtMost(peaks.lastIndex)
                    val fracP = fPos - i0
                    val sample = peaks[i0] + (peaks[i1] - peaks[i0]) * fracP
                    wfWaveHeight(sample)
                } else {
                    val hCur = wfSyntheticWave(idxF, activeSeed)
                    if (sm < 0.999f) {
                        val hPrev = wfSyntheticWave(idxF, prevSeed)
                        hPrev + (hCur - hPrev) * sm
                    } else {
                        hCur
                    }
                }

                var hFrac = if (liveMix > 0.001f) {
                    val drive = 0.44f
                    val swell = 0.5f + 0.5f * sin(t * 2.2f - xNorm * 5.0f + activeSeed)
                    val ownPhase = wfHash21(idxF, activeSeed + 5.1f) * 6.2831853f
                    val ownRate = 2.6f + 2.8f * wfHash21(idxF, activeSeed + 13.7f)
                    val own = 0.5f + 0.5f * sin(t * ownRate + ownPhase)
                    val lively = 0.45f + 0.55f * drive
                    val hLive = (baseH * (0.80f + 0.45f * drive + 0.22f * (own - 0.5f) * lively + 0.10f * (swell - 0.5f) * lively))
                        .coerceIn(if (useRealPeaks) 0.06f else 0.08f, if (useRealPeaks) 0.66f else 0.60f)
                    baseH + (hLive - baseH) * liveMix
                } else {
                    baseH
                }

                if (dragging) {
                    val dist = abs(xNorm - progress)
                    if (dist < 0.07f) {
                        hFrac = (hFrac * (1f + (1f - dist / 0.07f) * 0.28f)).coerceAtMost(0.82f)
                    }
                }

                val barH = (hFrac * maxH).coerceAtLeast(barWPx)
                val cx = (idxF + 0.5f) * stepX
                drawRoundRect(
                    color = if (xNorm <= progress) activeColor else inactiveColor,
                    topLeft = Offset(cx - barWPx * 0.5f, centerY - barH * 0.5f),
                    size = Size(barWPx, barH),
                    cornerRadius = CornerRadius(barWPx * 0.5f, barWPx * 0.5f),
                )
            }
        }
    }
}

@Composable
fun CoverImage(
    url: String?,
    contentDescription: String?,
    shape: Shape = RoundedCornerShape(12.dp),
    modifier: Modifier = Modifier,
    decodePx: Int = 256,
    backgroundColor: Color = GlintTheme.colors.surface3,
) {
    val colors = GlintTheme.colors
    val context = LocalContext.current
    Box(
        modifier = modifier
            .clip(shape)
            .background(backgroundColor),
        contentAlignment = Alignment.Center,
    ) {
        if (!url.isNullOrBlank()) {
            key(url) {
                val req = remember(url, decodePx, context) {
                    ImageRequest.Builder(context)
                        .data(url)
                        .size(decodePx)
                        .build()
                }
                AsyncImage(
                    model = req,
                    contentDescription = contentDescription,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.fillMaxSize(),
                )
            }
        } else {
            Icon(
                imageVector = GlintIcons.Wave,
                contentDescription = null,
                tint = colors.text3,
                modifier = Modifier.size(24.dp),
            )
        }
    }
}

@Composable
fun PlayingBarsIndicator(
    playing: Boolean,
    tint: Color,
    modifier: Modifier = Modifier.size(16.dp),
) {
    val timeState = rememberShaderTimeState(enabled = playing)
    Canvas(modifier = modifier) {
        val time = timeState.value
        val barW = size.width * 0.22f
        val gap = (size.width - barW * 3f) * 0.5f
        for (i in 0 until 3) {
            val hFrac = if (playing) {
                (0.28f + 0.68f * abs(sin(time * (4.2f + i * 1.3f) + i * 1.4f))).coerceIn(0.22f, 1f)
            } else {
                0.30f + i * 0.14f
            }
            val barH = size.height * hFrac
            drawRoundRect(
                color = tint,
                topLeft = Offset(i * (barW + gap), size.height - barH),
                size = Size(barW, barH),
                cornerRadius = CornerRadius(barW * 0.5f, barW * 0.5f),
            )
        }
    }
}

@Composable
fun ClickableArtistsText(
    names: List<String>,
    ids: List<String>,
    fallbackText: String,
    color: Color,
    style: TextStyle,
    onOpenArtist: ((String) -> Unit)?,
    modifier: Modifier = Modifier,
    suffix: String? = null,
    maxLines: Int = 1,
    overflow: TextOverflow = TextOverflow.Ellipsis,
    textAlign: TextAlign = TextAlign.Unspecified,
) {
    val latestOnOpenArtist by rememberUpdatedState(onOpenArtist)
    val canLink = onOpenArtist != null && names.isNotEmpty() && ids.any { it.isNotBlank() }
    if (!canLink) {
        val plain = buildString {
            append(fallbackText)
            if (!suffix.isNullOrBlank()) append(suffix)
        }
        Text(
            text = plain,
            style = style,
            color = color,
            maxLines = maxLines,
            overflow = overflow,
            textAlign = textAlign,
            modifier = modifier,
        )
        return
    }
    val annotated = remember(names, ids, color, suffix) {
        buildAnnotatedString {
            names.forEachIndexed { idx, name ->
                if (idx > 0) append(", ")
                val id = ids.getOrNull(idx)?.takeIf { it.isNotBlank() }
                if (id != null) {
                    withLink(
                        LinkAnnotation.Clickable(
                            tag = "artist_$id",
                            styles = TextLinkStyles(style = SpanStyle(color = color)),
                            linkInteractionListener = {
                                Haptics.tick()
                                latestOnOpenArtist?.invoke(id)
                            },
                        ),
                    ) {
                        append(name)
                    }
                } else {
                    append(name)
                }
            }
            if (!suffix.isNullOrBlank()) {
                append(suffix)
            }
        }
    }
    Text(
        text = annotated,
        style = style.copy(color = color),
        maxLines = maxLines,
        overflow = overflow,
        textAlign = textAlign,
        modifier = modifier,
    )
}

@Composable
fun TrackRow(
    track: FfiTrack,
    isCurrent: Boolean,
    isPlaying: Boolean,
    isLiked: Boolean,
    isDownloaded: Boolean,
    onClick: () -> Unit,
    onMoreClick: () -> Unit,
    modifier: Modifier = Modifier,
    showLikeIcon: Boolean = false,
    trackNumber: Int? = null,
    onOpenArtist: ((String) -> Unit)? = null,
    leadingContent: (@Composable () -> Unit)? = null,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = modifier
            .fillMaxWidth()
            .height(58.dp)
            .clip(RoundedCornerShape(12.dp))
            .background(if (isCurrent) colors.surfaceSelected() else Color.Transparent)
            .clickable { onClick() }
            .padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (leadingContent != null) {
            leadingContent()
            Spacer(Modifier.width(8.dp))
        }
        if (trackNumber != null) {
            Box(
                modifier = Modifier.width(30.dp),
                contentAlignment = Alignment.Center,
            ) {
                if (isCurrent) {
                    PlayingBarsIndicator(playing = isPlaying, tint = colors.accent, modifier = Modifier.size(15.dp))
                } else {
                    Text(
                        text = trackNumber.toString(),
                        fontSize = 14.sp,
                        fontWeight = FontWeight.Medium,
                        color = colors.text3,
                        textAlign = TextAlign.Center,
                    )
                }
            }
            Spacer(Modifier.width(10.dp))
        } else {
            Box(modifier = Modifier.size(44.dp)) {
                CoverImage(
                    url = track.coverUrl,
                    contentDescription = track.fullTitle,
                    shape = RoundedCornerShape(10.dp),
                    decodePx = 128,
                    modifier = Modifier.fillMaxSize(),
                )
                if (isCurrent) {
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .clip(RoundedCornerShape(10.dp))
                            .background(Color.Black.copy(alpha = 0.48f)),
                        contentAlignment = Alignment.Center,
                    ) {
                        PlayingBarsIndicator(playing = isPlaying, tint = Color.White)
                    }
                }
            }
            Spacer(Modifier.width(12.dp))
        }
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    text = track.fullTitle,
                    fontSize = 15.sp,
                    fontWeight = FontWeight.Medium,
                    lineHeight = 20.sp,
                    color = if (isCurrent) colors.accent else colors.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                if (track.explicit) {
                    Spacer(Modifier.width(5.dp))
                    Box(
                        modifier = Modifier
                            .background(colors.chipFill, RoundedCornerShape(4.dp))
                            .padding(horizontal = 4.dp, vertical = 1.dp),
                    ) {
                        Text(
                            text = "E",
                            fontSize = 9.5.sp,
                            fontWeight = FontWeight.Bold,
                            color = colors.text2,
                        )
                    }
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                ClickableArtistsText(
                    names = track.artistNames,
                    ids = track.artistIds,
                    fallbackText = track.artistsLine,
                    color = colors.text2,
                    style = TextStyle(
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Normal,
                        lineHeight = 17.5.sp,
                    ),
                    onOpenArtist = onOpenArtist,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        if (showLikeIcon && isLiked) {
            Icon(
                imageVector = GlintIcons.HeartFilled,
                contentDescription = null,
                tint = colors.likeRed,
                modifier = Modifier
                    .padding(horizontal = 4.dp)
                    .size(15.dp),
            )
        }
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(CircleShape)
                .clickable {
                    Haptics.light()
                    onMoreClick()
                },
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = GlintIcons.MoreVert,
                contentDescription = null,
                tint = colors.text3,
                modifier = Modifier.size(18.dp),
            )
        }
    }
}

private fun io.github.orphytype.glint.ui.theme.GlintColors.surfaceSelected(): Color =
    if (isLight) Color(0xFF0F172A).copy(alpha = 0.08f) else Color.White.copy(alpha = 0.08f)

@Composable
fun MediaCard(
    title: String,
    subtitle: String?,
    coverUrl: String?,
    round: Boolean = false,
    onClick: () -> Unit,
    width: Dp = 148.dp,
    modifier: Modifier = Modifier,
) {
    val colors = GlintTheme.colors
    Column(
        modifier = modifier
            .width(width)
            .clip(RoundedCornerShape(14.dp))
            .clickable {
                Haptics.tick()
                onClick()
            }
            .padding(2.dp),
        horizontalAlignment = if (round) Alignment.CenterHorizontally else Alignment.Start,
    ) {
        CoverImage(
            url = coverUrl,
            contentDescription = title,
            shape = if (round) CircleShape else RoundedCornerShape(14.dp),
            decodePx = 280,
            modifier = Modifier
                .fillMaxWidth()
                .aspectRatio(1f),
        )
        Spacer(Modifier.height(8.dp))
        Text(
            text = title,
            style = MaterialTheme.typography.titleSmall,
            color = colors.text,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (!subtitle.isNullOrBlank()) {
            Spacer(Modifier.height(2.dp))
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = colors.text2,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}
