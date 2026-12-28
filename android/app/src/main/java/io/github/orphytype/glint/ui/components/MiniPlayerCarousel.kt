package io.github.orphytype.glint.ui.components

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.chrisbanes.haze.HazeState
import io.github.orphytype.glint.core.CoverPalette
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.theme.GlintTheme
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import kotlin.math.abs

@Composable
fun MiniPlayerCarousel(
    currentTrack: FfiTrack,
    prevTrack: FfiTrack?,
    nextTrack: FfiTrack?,
    playing: Boolean,
    loading: Boolean = false,
    likedTracks: Set<String>,
    positionFlow: StateFlow<Long>,
    durationMs: Long,
    paletteFor: (String?) -> CoverPalette,
    hazeState: HazeState,
    frost: Float,
    inNowPlayingTab: Boolean,
    verticalDragHeightPx: Float = 0f,
    onTap: () -> Unit,
    onNext: () -> Unit,
    onPrev: () -> Unit,
    onToggleLike: (FfiTrack) -> Unit,
    onTogglePlay: () -> Unit,
    onVerticalDragStart: (() -> Unit)? = null,
    onVerticalDragProgress: ((Float) -> Unit)? = null,
    onVerticalDragEnd: ((progress: Float, velocityYPx: Float) -> Unit)? = null,
    onVerticalDragCancel: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    val density = LocalDensity.current
    val scope = rememberCoroutineScope()

    val latestPrev by rememberUpdatedState(prevTrack)
    val latestNext by rememberUpdatedState(nextTrack)
    val latestOnTap by rememberUpdatedState(onTap)
    val latestOnNext by rememberUpdatedState(onNext)
    val latestOnPrev by rememberUpdatedState(onPrev)
    val latestOnVStart by rememberUpdatedState(onVerticalDragStart)
    val latestOnVProgress by rememberUpdatedState(onVerticalDragProgress)
    val latestOnVEnd by rememberUpdatedState(onVerticalDragEnd)
    val latestOnVCancel by rememberUpdatedState(onVerticalDragCancel)

    val swipeX = remember { Animatable(0f) }
    var liveDragX by remember { mutableFloatStateOf(Float.NaN) }
    val localLiftY = remember { Animatable(0f) }
    var liveLiftY by remember { mutableFloatStateOf(Float.NaN) }

    BoxWithConstraints(
        modifier = modifier
            .fillMaxWidth()
            .padding(vertical = 6.dp)
            .height(62.dp),
    ) {
        val fullWPx = constraints.maxWidth.toFloat().coerceAtLeast(1f)
        val horizInsetDp = 14.dp
        val cardGapDp = 8.dp
        val cardWPx = (fullWPx - with(density) { (horizInsetDp * 2).toPx() }).coerceAtLeast(with(density) { 240.dp.toPx() })
        val cardWDp = with(density) { cardWPx.toDp() }
        val stepPx = cardWPx + with(density) { cardGapDp.toPx() }
        val hDragPx = if (verticalDragHeightPx > 1f) verticalDragHeightPx else with(density) { 460.dp.toPx() }
        val localVThresholdPx = with(density) { 28.dp.toPx() }
        val localVMaxPx = with(density) { 44.dp.toPx() }

        val offsetX = if (!liveDragX.isNaN()) liveDragX else swipeX.value
        val offsetY = if (!liveLiftY.isNaN()) liveLiftY else localLiftY.value

        // Stationary gesture surface so pointer coordinates never shift with the sliding cards.
        Box(
            modifier = Modifier
                .fillMaxSize()
                .pointerInput(stepPx, hDragPx, inNowPlayingTab) {
                    val slop = viewConfiguration.touchSlop
                    awaitEachGesture {
                        val down = awaitFirstDown(requireUnconsumed = false)
                        val pointerId = down.id
                        val startPos = down.position
                        val tracker = VelocityTracker()
                        tracker.addPosition(down.uptimeMillis, down.position)
                        var axis = 0 // 0 = undecided, 1 = horizontal, 2 = vertical up
                        var armedDir = 0
                        var curDx = 0f
                        var curProgress = 0f
                        var curLocalDy = 0f
                        var cancelled = false

                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == pointerId } ?: break
                            tracker.addPosition(change.uptimeMillis, change.position)
                            if (!change.pressed) {
                                if (axis == 0 && !change.isConsumed) {
                                    change.consume()
                                    Haptics.light()
                                    latestOnTap()
                                }
                                break
                            }
                            val totalDx = change.position.x - startPos.x
                            val totalDy = change.position.y - startPos.y
                            if (axis == 0) {
                                if (abs(totalDx) > slop && abs(totalDx) >= abs(totalDy) * 0.8f) {
                                    axis = 1
                                    scope.launch { swipeX.stop() }
                                } else if (totalDy < -slop && abs(totalDy) > abs(totalDx)) {
                                    axis = 2
                                    if (!inNowPlayingTab) {
                                        latestOnVStart?.invoke()
                                    } else {
                                        scope.launch { localLiftY.stop() }
                                    }
                                } else if (totalDy > slop * 1.4f && abs(totalDy) > abs(totalDx)) {
                                    cancelled = true
                                    break
                                }
                            }
                            if (axis == 1) {
                                change.consume()
                                val hasNext = latestNext != null
                                val hasPrev = latestPrev != null
                                val raw = totalDx * 1.15f
                                val blocked = (raw < 0f && !hasNext) || (raw > 0f && !hasPrev)
                                curDx = if (blocked) {
                                    raw * 0.28f
                                } else {
                                    raw.coerceIn(-stepPx * 1.15f, stepPx * 1.15f)
                                }
                                val threshold = stepPx * 0.22f
                                val nextArmed = when {
                                    hasNext && curDx <= -threshold -> -1
                                    hasPrev && curDx >= threshold -> 1
                                    else -> 0
                                }
                                if (nextArmed != armedDir) {
                                    armedDir = nextArmed
                                    Haptics.tick()
                                }
                                liveDragX = curDx
                            } else if (axis == 2) {
                                change.consume()
                                if (!inNowPlayingTab && latestOnVProgress != null) {
                                    curProgress = (-totalDy / hDragPx).coerceIn(0f, 1f)
                                    latestOnVProgress?.invoke(curProgress)
                                } else {
                                    curLocalDy = totalDy.coerceIn(-localVMaxPx, 0f)
                                    liveLiftY = curLocalDy
                                }
                            }
                        }

                        val vel = tracker.calculateVelocity()
                        if (axis == 1) {
                            val hasNext = latestNext != null
                            val hasPrev = latestPrev != null
                            val vx = (vel.x * 1.15f).coerceIn(-3600f, 3600f)
                            val threshold = stepPx * 0.22f
                            val goNext = !cancelled && hasNext && (curDx <= -threshold || (vx < -650f && curDx < -18f))
                            val goPrev = !cancelled && hasPrev && (curDx >= threshold || (vx > 650f && curDx > 18f))

                            val handoffStart = when {
                                goNext -> {
                                    latestOnNext()
                                    curDx + stepPx
                                }
                                goPrev -> {
                                    latestOnPrev()
                                    curDx - stepPx
                                }
                                else -> curDx
                            }
                            scope.launch {
                                swipeX.snapTo(handoffStart)
                                liveDragX = Float.NaN
                                swipeX.animateTo(
                                    targetValue = 0f,
                                    initialVelocity = vx,
                                    animationSpec = spring(
                                        dampingRatio = 0.86f,
                                        stiffness = Spring.StiffnessMedium,
                                    ),
                                )
                            }
                        } else if (axis == 2) {
                            if (!inNowPlayingTab && latestOnVEnd != null) {
                                if (cancelled) {
                                    latestOnVCancel?.invoke()
                                } else {
                                    latestOnVEnd?.invoke(curProgress, vel.y)
                                }
                            } else {
                                if (!cancelled && (curLocalDy <= -localVThresholdPx || vel.y < -600f)) {
                                    Haptics.light()
                                    latestOnTap()
                                }
                                val startY = curLocalDy
                                scope.launch {
                                    localLiftY.snapTo(startY)
                                    liveLiftY = Float.NaN
                                    localLiftY.animateTo(
                                        targetValue = 0f,
                                        animationSpec = spring(dampingRatio = 0.84f, stiffness = Spring.StiffnessMedium),
                                    )
                                }
                            }
                        }
                    }
                },
            contentAlignment = Alignment.Center,
        ) {
            if (prevTrack != null && offsetX > 0.5f) {
                MiniPlayerCardSlot(
                    track = prevTrack,
                    slotIndex = -1,
                    offsetX = offsetX,
                    offsetY = offsetY,
                    stepPx = stepPx,
                    cardWDp = cardWDp,
                    isCurrent = false,
                    playing = false,
                    liked = likedTracks.contains(prevTrack.id),
                    positionFlow = positionFlow,
                    durationMs = 0L,
                    palette = paletteFor(prevTrack.coverUrl),
                    hazeState = hazeState,
                    frost = frost,
                    inNowPlayingTab = inNowPlayingTab,
                    onToggleLike = {},
                    onTogglePlay = {},
                )
            }
            if (nextTrack != null && offsetX < -0.5f) {
                MiniPlayerCardSlot(
                    track = nextTrack,
                    slotIndex = 1,
                    offsetX = offsetX,
                    offsetY = offsetY,
                    stepPx = stepPx,
                    cardWDp = cardWDp,
                    isCurrent = false,
                    playing = false,
                    liked = likedTracks.contains(nextTrack.id),
                    positionFlow = positionFlow,
                    durationMs = 0L,
                    palette = paletteFor(nextTrack.coverUrl),
                    hazeState = hazeState,
                    frost = frost,
                    inNowPlayingTab = inNowPlayingTab,
                    onToggleLike = {},
                    onTogglePlay = {},
                )
            }
            MiniPlayerCardSlot(
                track = currentTrack,
                slotIndex = 0,
                offsetX = offsetX,
                offsetY = offsetY,
                stepPx = stepPx,
                cardWDp = cardWDp,
                isCurrent = true,
                playing = playing,
                loading = loading,
                liked = likedTracks.contains(currentTrack.id),
                positionFlow = positionFlow,
                durationMs = durationMs,
                palette = paletteFor(currentTrack.coverUrl),
                hazeState = hazeState,
                frost = frost,
                inNowPlayingTab = inNowPlayingTab,
                onToggleLike = { onToggleLike(currentTrack) },
                onTogglePlay = onTogglePlay,
            )
        }
    }
}

@Composable
private fun MiniPlayerCardSlot(
    track: FfiTrack,
    slotIndex: Int,
    offsetX: Float,
    offsetY: Float,
    stepPx: Float,
    cardWDp: androidx.compose.ui.unit.Dp,
    isCurrent: Boolean,
    playing: Boolean,
    loading: Boolean = false,
    liked: Boolean,
    positionFlow: StateFlow<Long>,
    durationMs: Long,
    palette: CoverPalette,
    hazeState: HazeState,
    frost: Float,
    inNowPlayingTab: Boolean,
    onToggleLike: () -> Unit,
    onTogglePlay: () -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val fg = if (inNowPlayingTab && !colors.isLight) Color.White else colors.text
    val fgSub = if (inNowPlayingTab && !colors.isLight) Color.White.copy(alpha = 0.68f) else colors.text2

    val slotDx = slotIndex * stepPx + offsetX
    val dist = (abs(slotDx) / stepPx.coerceAtLeast(1f)).coerceIn(0f, 1f)
    val cardAlpha = (1f - 0.52f * dist).coerceIn(0.32f, 1f)

    GlintGlassSurface(
        hazeState = hazeState,
        shape = RoundedCornerShape(16.dp),
        cornerRadius = 16.dp,
        frostStrength = frost,
        seed = if (inNowPlayingTab) 21f + slotIndex else 81f + slotIndex,
        tintOverride = if (colors.isLight) {
            Color(0xFFF7F7FA).copy(alpha = if (inNowPlayingTab) 0.56f else 0.62f)
        } else {
            Color(
                red = (0.067f + palette.mid.red * 0.14f).coerceIn(0f, 1f),
                green = (0.071f + palette.mid.green * 0.14f).coerceIn(0f, 1f),
                blue = (0.090f + palette.mid.blue * 0.14f).coerceIn(0f, 1f),
                alpha = if (inNowPlayingTab) 0.50f else 0.48f,
            )
        },
        modifier = Modifier
            .width(cardWDp)
            .height(62.dp)
            .graphicsLayer {
                translationX = slotDx
                translationY = if (isCurrent) offsetY else 0f
                alpha = cardAlpha
            },
    ) {
        Box(modifier = Modifier.fillMaxSize()) {
            if (isCurrent) {
                MiniBarProgressSweep(
                    positionFlow = positionFlow,
                    durationMs = durationMs,
                    tint = fg.copy(alpha = 0.085f),
                )
            }
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(start = 9.dp, end = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                CoverImage(
                    url = track.coverUrl,
                    contentDescription = track.fullTitle,
                    shape = RoundedCornerShape(10.dp),
                    decodePx = 128,
                    modifier = Modifier.size(44.dp),
                )
                Spacer(Modifier.width(10.dp))
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(1.5.dp),
                ) {
                    Text(
                        text = track.fullTitle,
                        fontSize = 14.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = fg,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = track.artistsLine,
                        fontSize = 12.5.sp,
                        color = fgSub,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Box(
                    modifier = Modifier
                        .size(42.dp)
                        .clip(CircleShape)
                        .then(if (isCurrent) Modifier.clickable(onClick = onToggleLike) else Modifier),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = if (liked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                        contentDescription = strings.like,
                        tint = if (liked) colors.likeRed else fgSub,
                        modifier = Modifier.size(20.5.dp),
                    )
                }
                Spacer(Modifier.width(2.dp))
                Box(
                    modifier = Modifier
                        .size(42.dp)
                        .clip(CircleShape)
                        .background(
                            if (inNowPlayingTab) fg.copy(alpha = 0.14f)
                            else if (isCurrent) colors.solid
                            else fg.copy(alpha = 0.12f),
                        )
                        .then(if (isCurrent) Modifier.clickable(onClick = onTogglePlay) else Modifier),
                    contentAlignment = Alignment.Center,
                ) {
                    if (isCurrent) {
                        MorphPlayPauseIcon(
                            playing = playing,
                            loading = loading,
                            tint = if (inNowPlayingTab) fg else colors.onSolid,
                            modifier = Modifier.size(19.dp),
                        )
                    } else {
                        Icon(
                            imageVector = GlintIcons.Play,
                            contentDescription = null,
                            tint = fg,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun MiniBarProgressSweep(
    positionFlow: StateFlow<Long>,
    durationMs: Long,
    tint: Color,
) {
    val posMs by positionFlow.collectAsState()
    val frac = if (durationMs > 0L) (posMs.toFloat() / durationMs.toFloat()).coerceIn(0f, 1f) else 0f
    if (frac > 0.002f) {
        Box(
            modifier = Modifier
                .fillMaxHeight()
                .fillMaxWidth(frac)
                .background(tint),
        )
    }
}
