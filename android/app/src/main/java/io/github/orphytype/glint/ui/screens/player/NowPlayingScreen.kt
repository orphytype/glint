package io.github.orphytype.glint.ui.screens.player

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.collectIsDraggedAsState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.scale
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.zIndex
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.hazeSource
import io.github.orphytype.glint.core.CoverPalette
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.ui.components.ClickableArtistsText
import io.github.orphytype.glint.ui.components.CoverImage
import io.github.orphytype.glint.ui.components.GlintGlassIconButton
import io.github.orphytype.glint.ui.components.GlintGlassSurface
import io.github.orphytype.glint.ui.components.InteractiveMarqueeText
import io.github.orphytype.glint.ui.components.LyricsBones
import io.github.orphytype.glint.ui.components.MiniPlayerCarousel
import io.github.orphytype.glint.ui.components.MorphPlayPauseIcon
import io.github.orphytype.glint.ui.components.PlayingBarsIndicator
import io.github.orphytype.glint.ui.components.RuneSpinner
import io.github.orphytype.glint.ui.components.TrackRow
import io.github.orphytype.glint.ui.components.WaveformSeekBar
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.shaders.AmbientStageBackground
import io.github.orphytype.glint.ui.theme.CormorantFontFamily
import io.github.orphytype.glint.ui.theme.GlintTheme
import io.github.orphytype.glint.ui.theme.OnestFontFamily
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.launch
import io.github.orphytype.glint.model.FfiDownloadStatus
import io.github.orphytype.glint.model.FfiLyrics
import io.github.orphytype.glint.model.FfiQuality
import io.github.orphytype.glint.model.FfiRepeat
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.model.formatTime
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlin.math.sin

enum class PlayerPanel {
    Cover,
    Queue,
    Lyrics,
}

@Composable
fun NowPlayingScreen(
    controller: GlintController,
    openProgress: Float,
    screenHeightPx: Float,
    onDragProgress: (Float) -> Unit,
    onSettleOpen: (velocityProgress: Float) -> Unit,
    onSettleClose: (velocityProgress: Float) -> Unit,
    onDismiss: () -> Unit,
    onOpenTrackMenu: (FfiTrack) -> Unit,
    onOpenQueueTrackMenu: (FfiTrack, Int) -> Unit = { _, _ -> },
    onOpenWaveSheet: () -> Unit,
    onOpenQualitySheet: () -> Unit,
    onShareTrack: (FfiTrack) -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenAlbum: (String) -> Unit = {},
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val playback by controller.playback.collectAsState()
    val queue by controller.queue.collectAsState()
    val waveform by controller.waveform.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val dislikedTracks by controller.dislikedTracks.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val settings by controller.settings.collectAsState()
    val lyricsPair by controller.currentLyrics.collectAsState()
    val lyricsLoading by controller.lyricsLoading.collectAsState()
    val paletteMap by controller.paletteMap.collectAsState()

    val currentTrack = playback.current ?: return
    val currentIndex = (playback.queueIndex?.toInt() ?: 0).coerceIn(0, (queue.size - 1).coerceAtLeast(0))
    val lyrics: FfiLyrics? = if (lyricsPair?.first == currentTrack.id) lyricsPair?.second else null
    val hasLyrics = lyrics != null && (lyrics.lines.isNotEmpty() || lyrics.instrumental)

    var panel by remember { mutableStateOf(PlayerPanel.Cover) }
    val hazeState = remember { HazeState() }
    val scope = rememberCoroutineScope()

    LaunchedEffect(currentTrack.id, lyricsLoading, hasLyrics) {
        if (panel == PlayerPanel.Lyrics && !lyricsLoading && lyricsPair?.first == currentTrack.id && !hasLyrics) {
            panel = PlayerPanel.Cover
        }
    }

    val pagerCount = queue.size.coerceAtLeast(1)
    val pagerState = rememberPagerState(
        initialPage = currentIndex,
        pageCount = { pagerCount },
    )
    val isUserDragging by pagerState.interactionSource.collectIsDraggedAsState()
    var userSwipeActive by remember { mutableStateOf(false) }
    var lastPanelWasCover by remember { mutableStateOf(panel == PlayerPanel.Cover) }
    val latestIndex by rememberUpdatedState(currentIndex)
    val latestQueue by rememberUpdatedState(queue)
    val latestIsUserDragging by rememberUpdatedState(isUserDragging)
    val latestOpenProgress by rememberUpdatedState(openProgress)
    val latestOnDragProgress by rememberUpdatedState(onDragProgress)
    val latestOnSettleOpen by rememberUpdatedState(onSettleOpen)
    val latestOnSettleClose by rememberUpdatedState(onSettleClose)

    LaunchedEffect(isUserDragging) {
        if (isUserDragging) {
            userSwipeActive = true
        }
    }
    LaunchedEffect(currentTrack.id, currentIndex, pagerCount, panel) {
        if (panel != PlayerPanel.Cover) {
            lastPanelWasCover = false
            return@LaunchedEffect
        }
        val justReturnedToCover = !lastPanelWasCover
        lastPanelWasCover = true
        if (latestIsUserDragging) return@LaunchedEffect
        val target = currentIndex.coerceIn(0, (pagerCount - 1).coerceAtLeast(0))
        val pageMismatch = pagerState.currentPage != target
        val offsetStuck = abs(pagerState.currentPageOffsetFraction) > 0.002f
        if (pageMismatch || offsetStuck) {
            if (!justReturnedToCover && abs(pagerState.currentPage - target) == 1 && !offsetStuck) {
                pagerState.animateScrollToPage(target)
                if (abs(pagerState.currentPageOffsetFraction) > 0.001f) {
                    pagerState.scrollToPage(target, 0f)
                }
            } else {
                pagerState.scrollToPage(target, 0f)
            }
        }
    }
    LaunchedEffect(pagerState, panel) {
        if (panel != PlayerPanel.Cover) return@LaunchedEffect
        snapshotFlow {
            Triple(
                pagerState.isScrollInProgress,
                pagerState.currentPage,
                pagerState.currentPageOffsetFraction,
            )
        }.collect { (scrolling, page, frac) ->
            if (!scrolling && !latestIsUserDragging) {
                val q = latestQueue
                val target = latestIndex.coerceIn(0, (q.size - 1).coerceAtLeast(0))
                if (userSwipeActive) {
                    userSwipeActive = false
                    val settled = pagerState.settledPage
                    if (settled != latestIndex && settled in q.indices) {
                        controller.playIndex(settled)
                    } else if (abs(frac) > 0.002f) {
                        pagerState.scrollToPage(target, 0f)
                    }
                } else if (page != target || abs(frac) > 0.002f) {
                    pagerState.scrollToPage(target, 0f)
                }
            }
        }
    }

    val (prevTrack, nextTrack) = remember(queue, currentIndex, playback.repeat, dislikedTracks) {
        controller.adjacentTracks(queue, currentIndex, playback.repeat, dislikedTracks)
    }

    val pageOffset = pagerState.currentPageOffsetFraction
    val baseTrack = queue.getOrNull(pagerState.currentPage) ?: currentTrack
    val targetIdx = (pagerState.currentPage + if (pageOffset >= 0f) 1 else -1).coerceIn(0, (queue.size - 1).coerceAtLeast(0))
    val targetTrack = queue.getOrNull(targetIdx) ?: baseTrack
    val palA = remember(baseTrack.coverUrl, paletteMap) { controller.paletteFor(baseTrack.coverUrl) }
    val palB = remember(targetTrack.coverUrl, paletteMap) { controller.paletteFor(targetTrack.coverUrl) }

    // Stationary outer gesture layer drives the shell's openProgress directly so
    // releasing a downward swipe continues smoothly to 0 without snapping back up.
    val dismissDragModifier = Modifier.pointerInput(panel, screenHeightPx) {
        if (panel != PlayerPanel.Cover) return@pointerInput
        val slop = viewConfiguration.touchSlop
        val h = screenHeightPx.coerceAtLeast(1f)
        awaitEachGesture {
            val down = awaitFirstDown(requireUnconsumed = false)
            val pointerId = down.id
            val startPos = down.position
            val startProgress = latestOpenProgress.coerceIn(0f, 1f)
            val tracker = VelocityTracker()
            tracker.addPosition(down.uptimeMillis, down.position)
            var draggingDown = false
            var curProgress = startProgress
            var cancelled = false

            while (true) {
                val event = awaitPointerEvent()
                val change = event.changes.firstOrNull { it.id == pointerId } ?: break
                tracker.addPosition(change.uptimeMillis, change.position)
                if (!change.pressed) break
                val totalDx = change.position.x - startPos.x
                val totalDy = change.position.y - startPos.y
                if (!draggingDown) {
                    if (change.isConsumed) {
                        cancelled = true
                        break
                    }
                    if (totalDy > slop && totalDy > abs(totalDx) * 1.15f) {
                        draggingDown = true
                    } else if (abs(totalDx) > slop * 1.2f || totalDy < -slop * 1.2f) {
                        cancelled = true
                        break
                    }
                }
                if (draggingDown) {
                    change.consume()
                    curProgress = (startProgress - totalDy / h).coerceIn(0f, 1f)
                    latestOnDragProgress(curProgress)
                }
            }

            if (draggingDown) {
                val vyPx = tracker.calculateVelocity().y
                val vProgress = (-vyPx / h).coerceIn(-12f, 12f)
                if (!cancelled && (curProgress < 0.84f || vyPx > 650f)) {
                    Haptics.light()
                    latestOnSettleClose(vProgress.coerceAtMost(0f))
                } else {
                    latestOnSettleOpen(vProgress.coerceAtLeast(0f))
                }
            }
        }
    }

    val frostStrength = if (settings.winterFx) 0.82f else 0f
    val fg = if (colors.isLight) colors.text else Color.White

    Box(
        modifier = Modifier
            .fillMaxSize()
            .then(dismissDragModifier),
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .graphicsLayer {
                    translationY = (1f - openProgress.coerceIn(0f, 1f)) * screenHeightPx
                },
        ) {

        AmbientStageBackground(
            deepA = palA.deep,
            midA = palA.mid,
            hiA = palA.hi,
            deepB = palB.deep,
            midB = palB.mid,
            hiB = palB.hi,
            morphProgress = pageOffset,
            isLight = colors.isLight,
            animate = !settings.reduceMotion,
            modifier = Modifier
                .fillMaxSize()
                .hazeSource(hazeState),
        )

        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .navigationBarsPadding(),
        ) {

            val headerCircleTint = if (colors.isLight) Color.White.copy(alpha = 0.50f) else Color.White.copy(alpha = 0.13f)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 18.dp)
                    .padding(top = 12.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                GlintGlassIconButton(
                    icon = GlintIcons.ChevronDown,
                    contentDescription = null,
                    onClick = {
                        if (panel != PlayerPanel.Cover) {
                            panel = PlayerPanel.Cover
                        } else {
                            onDismiss()
                        }
                    },
                    hazeState = hazeState,
                    size = 38.dp,
                    iconSize = 19.dp,
                    tint = fg.copy(alpha = 0.92f),
                    tintOverride = headerCircleTint,
                    frostStrength = 0f,
                    seed = 70f,
                )

                AnimatedContent(
                    targetState = panel != PlayerPanel.Cover,
                    transitionSpec = { fadeIn(tween(200)) togetherWith fadeOut(tween(150)) },
                    label = "headerCenter",
                ) { inPanel ->
                    if (inPanel) {
                        GlintGlassSurface(
                            hazeState = hazeState,
                            shape = CircleShape,
                            cornerRadius = 19.dp,
                            frostStrength = 0f,
                            seed = 71f,
                            tintOverride = headerCircleTint,
                        ) {
                            Row(modifier = Modifier.padding(3.dp)) {
                                listOf(PlayerPanel.Queue to strings.queue, PlayerPanel.Lyrics to strings.lyrics).forEach { (tab, label) ->
                                    val selected = panel == tab
                                    val enabled = tab != PlayerPanel.Lyrics || hasLyrics
                                    Box(
                                        modifier = Modifier
                                            .clip(CircleShape)
                                            .background(if (selected) fg.copy(alpha = 0.18f) else Color.Transparent)
                                            .clickable(enabled = enabled) {
                                                Haptics.tick()
                                                panel = tab
                                            }
                                            .padding(horizontal = 14.dp, vertical = 7.dp),
                                    ) {
                                        Text(
                                            text = label,
                                            fontSize = 13.sp,
                                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                                            color = fg.copy(alpha = if (enabled) (if (selected) 0.98f else 0.70f) else 0.34f),
                                        )
                                    }
                                }
                            }
                        }
                    } else {
                        Spacer(Modifier.width(1.dp))
                    }
                }

                GlintGlassIconButton(
                    icon = GlintIcons.Share,
                    contentDescription = strings.share,
                    onClick = { onShareTrack(currentTrack) },
                    hazeState = hazeState,
                    size = 38.dp,
                    iconSize = 18.5.dp,
                    tint = fg.copy(alpha = 0.92f),
                    tintOverride = headerCircleTint,
                    frostStrength = 0f,
                    seed = 72f,
                )
            }

            Box(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth(),
            ) {
                AnimatedContent(
                    targetState = panel,
                    transitionSpec = {
                        fadeIn(tween(220)) togetherWith fadeOut(tween(160))
                    },
                    label = "playerPanel",
                ) { activePanel ->
                    when (activePanel) {
                        PlayerPanel.Cover -> {
                            Column(
                                modifier = Modifier
                                    .fillMaxSize()
                                    .padding(bottom = 14.dp),
                            ) {
                                Spacer(Modifier.weight(0.65f))

                                val pauseScale by animateFloatAsState(
                                    targetValue = if (playback.playing) 1f else 0.955f,
                                    animationSpec = spring(dampingRatio = 0.78f, stiffness = Spring.StiffnessLow),
                                    label = "pauseCoverScale",
                                )
                                HorizontalPager(
                                    state = pagerState,
                                    beyondViewportPageCount = 1,
                                    key = { page -> "${queue.getOrNull(page)?.id ?: "empty"}-$page" },
                                    contentPadding = PaddingValues(horizontal = 34.dp),
                                    pageSpacing = 12.dp,
                                    modifier = Modifier.fillMaxWidth(),
                                ) { page ->
                                    val trackAtPage = if (!pagerState.isScrollInProgress && page == currentIndex) {
                                        currentTrack
                                    } else {
                                        queue.getOrNull(page) ?: currentTrack
                                    }
                                    val signedDist = (page - pagerState.currentPage) - pagerState.currentPageOffsetFraction
                                    val dist = abs(signedDist).coerceIn(0f, 1f)
                                    val cardScale = (1f - 0.085f * dist) * (if (page == pagerState.currentPage) pauseScale else 1f)
                                    val cardAlpha = 1f - 0.24f * dist
                                    Box(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .aspectRatio(1f)
                                            .graphicsLayer {
                                                scaleX = cardScale
                                                scaleY = cardScale

                                                translationX = -signedDist.coerceIn(-1f, 1f) * (size.width * (1f - cardScale) * 0.5f)
                                                alpha = cardAlpha
                                            }
                                            .shadow(
                                                elevation = if (page == pagerState.currentPage) 22.dp else 4.dp,
                                                shape = RoundedCornerShape(22.dp),
                                                ambientColor = Color.Black.copy(alpha = 0.50f),
                                                spotColor = Color.Black.copy(alpha = 0.50f),
                                            ),
                                    ) {
                                        CoverImage(
                                            url = trackAtPage.coverUrl,
                                            contentDescription = trackAtPage.fullTitle,
                                            shape = RoundedCornerShape(22.dp),
                                            decodePx = 540,
                                            modifier = Modifier.fillMaxSize(),
                                        )
                                    }
                                }

                                Spacer(Modifier.weight(0.58f))

                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(horizontal = 20.dp),
                                    verticalArrangement = Arrangement.spacedBy(16.dp),
                                ) {

                                    Column(
                                        modifier = Modifier.fillMaxWidth(),
                                        verticalArrangement = Arrangement.spacedBy(6.dp),
                                    ) {
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            verticalAlignment = Alignment.CenterVertically,
                                        ) {
                                            Box(
                                                modifier = Modifier
                                                    .weight(1f)
                                                    .clip(RoundedCornerShape(8.dp))
                                                    .clickable(enabled = !currentTrack.albumId.isNullOrBlank()) {
                                                        currentTrack.albumId?.takeIf { it.isNotBlank() }?.let { id ->
                                                            Haptics.tick()
                                                            onDismiss()
                                                            onOpenAlbum(id)
                                                        }
                                                    },
                                            ) {
                                                InteractiveMarqueeText(
                                                    text = currentTrack.fullTitle,
                                                    style = MaterialTheme.typography.headlineSmall.copy(
                                                        fontSize = 23.sp,
                                                        fontWeight = FontWeight.ExtraBold,
                                                        letterSpacing = (-0.4).sp,
                                                        lineHeight = 27.sp,
                                                    ),
                                                    color = fg,
                                                )
                                            }
                                            Spacer(Modifier.width(8.dp))
                                            Box(
                                                modifier = Modifier
                                                    .size(36.dp)
                                                    .clip(CircleShape)
                                                    .clickable {
                                                        Haptics.light()
                                                        onOpenTrackMenu(currentTrack)
                                                    },
                                                contentAlignment = Alignment.Center,
                                            ) {
                                                Icon(
                                                    imageVector = GlintIcons.More,
                                                    contentDescription = null,
                                                    tint = fg.copy(alpha = 0.80f),
                                                    modifier = Modifier.size(20.dp),
                                                )
                                            }
                                        }
                                        Row(
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .horizontalScroll(rememberScrollState()),
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                                        ) {
                                            val names = if (currentTrack.artistNames.isNotEmpty()) currentTrack.artistNames else listOf(currentTrack.artistsLine)
                                            names.forEachIndexed { idx, name ->
                                                val artId = currentTrack.artistIds.getOrNull(idx)?.takeIf { it.isNotBlank() }
                                                val artCover = currentTrack.artistCovers.getOrNull(idx)
                                                Row(
                                                    modifier = Modifier
                                                        .clip(CircleShape)
                                                        .clickable(enabled = artId != null) {
                                                            if (artId != null) {
                                                                Haptics.tick()
                                                                onDismiss()
                                                                onOpenArtist(artId)
                                                            }
                                                        }
                                                        .padding(vertical = 2.dp),
                                                    verticalAlignment = Alignment.CenterVertically,
                                                    horizontalArrangement = Arrangement.spacedBy(7.dp),
                                                ) {
                                                    if (!artCover.isNullOrBlank()) {
                                                        CoverImage(
                                                            url = artCover,
                                                            contentDescription = name,
                                                            shape = CircleShape,
                                                            decodePx = 96,
                                                            modifier = Modifier.size(22.dp),
                                                        )
                                                    } else {
                                                        Box(
                                                            modifier = Modifier
                                                                .size(22.dp)
                                                                .clip(CircleShape)
                                                                .background(fg.copy(alpha = 0.14f)),
                                                            contentAlignment = Alignment.Center,
                                                        ) {
                                                            Text(
                                                                text = name.firstOrNull()?.uppercase() ?: "",
                                                                fontSize = 10.5.sp,
                                                                fontWeight = FontWeight.Bold,
                                                                color = fg.copy(alpha = 0.82f),
                                                            )
                                                        }
                                                    }
                                                    Text(
                                                        text = name,
                                                        fontSize = 15.sp,
                                                        fontWeight = FontWeight.Medium,
                                                        color = fg.copy(alpha = 0.78f),
                                                        maxLines = 1,
                                                    )
                                                }
                                            }
                                        }
                                    }

                                    NowPlayingSeekSection(
                                        positionFlow = controller.positionMs,
                                        durationMs = playback.durationMs.toLong(),
                                        trackId = currentTrack.id,
                                        playing = playback.playing,
                                        reduceMotion = settings.reduceMotion,
                                        peaks = waveform,
                                        fg = fg,
                                        onSeekMs = { controller.seekMs(it) },
                                    )

                                    val isLiked = likedTracks.contains(currentTrack.id)
                                    val isDisliked = dislikedTracks.contains(currentTrack.id)
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .height(60.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.SpaceBetween,
                                    ) {
                                        Box(
                                            modifier = Modifier
                                                .size(42.dp)
                                                .clip(CircleShape)
                                                .clickable { controller.dislikeTrack(currentTrack) },
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            Icon(
                                                imageVector = GlintIcons.Dislike,
                                                contentDescription = strings.dislike,
                                                tint = if (isDisliked) Color(0xFFEF5350) else fg.copy(alpha = 0.72f),
                                                modifier = Modifier.size(21.dp),
                                            )
                                        }
                                        Row(
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.spacedBy(26.dp),
                                        ) {
                                            Box(
                                                modifier = Modifier
                                                    .size(48.dp)
                                                    .clip(CircleShape)
                                                    .clickable { controller.prev() },
                                                contentAlignment = Alignment.Center,
                                            ) {
                                                Icon(GlintIcons.SkipPrev, null, tint = fg, modifier = Modifier.size(26.dp))
                                            }
                                            Box(
                                                modifier = Modifier
                                                    .size(60.dp)
                                                    .clip(CircleShape)
                                                    .clickable { controller.togglePlay() },
                                                contentAlignment = Alignment.Center,
                                            ) {
                                                MorphPlayPauseIcon(
                                                    playing = playback.playing,
                                                    loading = playback.loading,
                                                    tint = fg,
                                                    modifier = Modifier.size(34.dp),
                                                )
                                            }
                                            Box(
                                                modifier = Modifier
                                                    .size(48.dp)
                                                    .clip(CircleShape)
                                                    .clickable { controller.next() },
                                                contentAlignment = Alignment.Center,
                                            ) {
                                                Icon(GlintIcons.SkipNext, null, tint = fg, modifier = Modifier.size(26.dp))
                                            }
                                        }
                                        Box(
                                            modifier = Modifier
                                                .size(42.dp)
                                                .clip(CircleShape)
                                                .clickable { controller.toggleLikeTrack(currentTrack) },
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            Icon(
                                                imageVector = if (isLiked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                                                contentDescription = strings.like,
                                                tint = if (isLiked) colors.likeRed else fg.copy(alpha = 0.85f),
                                                modifier = Modifier.size(21.dp),
                                            )
                                        }
                                    }
                                }

                                Spacer(Modifier.weight(0.95f))

                                Box(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(horizontal = 20.dp),
                                ) {
                                    NowPlayingBottomArch(
                                        shuffle = playback.shuffle,
                                        repeat = playback.repeat,
                                        isWave = playback.isWave,
                                        quality = playback.quality,
                                        streamCodec = playback.streamQuality?.codec,
                                        hasLyrics = hasLyrics,
                                        fg = fg,
                                        isLight = colors.isLight,
                                        hazeState = hazeState,
                                        onOpenQueue = {
                                            Haptics.tick()
                                            panel = PlayerPanel.Queue
                                        },
                                        onToggleShuffle = {
                                            controller.toggleShuffle()
                                        },
                                        onOpenWaveSheet = {
                                            Haptics.light()
                                            onOpenWaveSheet()
                                        },
                                        onOpenQualitySheet = {
                                            Haptics.light()
                                            onOpenQualitySheet()
                                        },
                                        onCycleRepeat = {
                                            controller.cycleRepeat()
                                        },
                                        onOpenLyrics = {
                                            Haptics.tick()
                                            panel = PlayerPanel.Lyrics
                                        },
                                    )
                                }
                            }
                        }

                        PlayerPanel.Queue -> {
                            Column(modifier = Modifier.fillMaxSize()) {
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .fillMaxWidth()
                                        .padding(horizontal = 14.dp),
                                ) {
                                    val downloadedIds = remember(downloads) {
                                        downloads.values.filter { it.status == FfiDownloadStatus.DONE }.mapTo(HashSet()) { it.trackId }
                                    }
                                    QueuePanel(
                                        queue = queue,
                                        currentIndex = currentIndex,
                                        isPlaying = playback.playing,
                                        shuffle = playback.shuffle,
                                        repeat = playback.repeat,
                                        likedTracks = likedTracks,
                                        downloads = downloadedIds,
                                        reduceMotion = settings.reduceMotion,
                                        fg = fg,
                                        onPlayIndex = { controller.playIndex(it) },
                                        onTogglePlay = { controller.togglePlay() },
                                        onToggleLike = { t -> controller.toggleLikeTrack(t) },
                                        onMoveNext = { idx ->
                                            controller.moveInQueueNext(idx)
                                        },
                                        onRemoveAt = { idx ->
                                            controller.removeFromQueue(idx, strings.undo, strings.removedFromQueue)
                                        },
                                        onReorder = { from, to ->
                                            controller.queueReorder(from, to)
                                        },
                                        onToggleShuffle = {
                                            controller.toggleShuffle()
                                        },
                                        onCycleRepeat = {
                                            controller.cycleRepeat()
                                        },
                                        onClearUpNext = {
                                            controller.queueClearUpNext()
                                        },
                                        onMoreTrack = { t, i -> onOpenQueueTrackMenu(t, i) },
                                        onOpenArtist = { id ->
                                            onDismiss()
                                            onOpenArtist(id)
                                        },
                                    )
                                }
                                MiniPlayerCarousel(
                                    currentTrack = currentTrack,
                                    prevTrack = prevTrack,
                                    nextTrack = nextTrack,
                                    playing = playback.playing,
                                    loading = playback.loading,
                                    likedTracks = likedTracks,
                                    positionFlow = controller.positionMs,
                                    durationMs = playback.durationMs.toLong(),
                                    paletteFor = { url -> controller.paletteFor(url) },
                                    hazeState = hazeState,
                                    frost = frostStrength,
                                    inNowPlayingTab = true,
                                    onTap = {
                                        Haptics.tick()
                                        panel = PlayerPanel.Cover
                                    },
                                    onNext = { controller.next() },
                                    onPrev = { controller.prevTrackForced() },
                                    onToggleLike = { t -> controller.toggleLikeTrack(t) },
                                    onTogglePlay = { controller.togglePlay() },
                                    modifier = Modifier.padding(bottom = 4.dp),
                                )
                            }
                        }

                        PlayerPanel.Lyrics -> {
                            Column(modifier = Modifier.fillMaxSize()) {
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .fillMaxWidth()
                                        .padding(horizontal = 22.dp),
                                ) {
                                    LyricsPanel(
                                        trackId = currentTrack.id,
                                        lyrics = lyrics,
                                        loading = lyricsLoading && lyrics == null,
                                        playing = playback.playing,
                                        trackLoading = playback.loading,
                                        durationMs = playback.durationMs.toLong(),
                                        lyricSize = settings.lyricSize,
                                        lyricAlign = settings.lyricAlign,
                                        lyricFont = settings.lyricFont,
                                        reduceMotion = settings.reduceMotion,
                                        positionFlow = controller.positionMs,
                                        fg = fg,
                                        onSeekMs = { ms ->
                                            Haptics.tick()
                                            controller.seekMs(ms)
                                        },
                                    )
                                }
                                MiniPlayerCarousel(
                                    currentTrack = currentTrack,
                                    prevTrack = prevTrack,
                                    nextTrack = nextTrack,
                                    playing = playback.playing,
                                    loading = playback.loading,
                                    likedTracks = likedTracks,
                                    positionFlow = controller.positionMs,
                                    durationMs = playback.durationMs.toLong(),
                                    paletteFor = { url -> controller.paletteFor(url) },
                                    hazeState = hazeState,
                                    frost = frostStrength,
                                    inNowPlayingTab = true,
                                    onTap = {
                                        Haptics.tick()
                                        panel = PlayerPanel.Cover
                                    },
                                    onNext = { controller.next() },
                                    onPrev = { controller.prevTrackForced() },
                                    onToggleLike = { t -> controller.toggleLikeTrack(t) },
                                    onTogglePlay = { controller.togglePlay() },
                                    modifier = Modifier.padding(bottom = 4.dp),
                                )
                            }
                        }
                    }
                }
            }
        }
        }
    }
}

@Composable
private fun NowPlayingSeekSection(
    positionFlow: StateFlow<Long>,
    durationMs: Long,
    trackId: String,
    playing: Boolean,
    reduceMotion: Boolean,
    peaks: List<Float>,
    fg: Color,
    onSeekMs: (Long) -> Unit,
) {
    val posMs by positionFlow.collectAsState()
    Column(modifier = Modifier.fillMaxWidth()) {
        WaveformSeekBar(
            positionMs = posMs,
            durationMs = durationMs,
            peaks = peaks,
            trackId = trackId,
            playing = playing,
            reduceMotion = reduceMotion,
            activeColor = fg,
            inactiveColor = fg.copy(alpha = 0.28f),
            onSeekMs = onSeekMs,
        )
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 3.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                text = formatTime(posMs.coerceAtLeast(0L).toULong()),
                fontSize = 11.5.sp,
                fontWeight = FontWeight.Medium,
                letterSpacing = 0.15.sp,
                color = fg.copy(alpha = 0.62f),
            )
            val left = (durationMs - posMs).coerceAtLeast(0L)
            Text(
                text = "-${formatTime(left.toULong())}",
                fontSize = 11.5.sp,
                fontWeight = FontWeight.Medium,
                letterSpacing = 0.15.sp,
                color = fg.copy(alpha = 0.62f),
            )
        }
    }
}

@Composable
private fun NowPlayingBottomArch(
    shuffle: Boolean,
    repeat: FfiRepeat,
    isWave: Boolean,
    quality: FfiQuality,
    streamCodec: String?,
    hasLyrics: Boolean,
    fg: Color,
    isLight: Boolean,
    hazeState: HazeState,
    onOpenQueue: () -> Unit,
    onToggleShuffle: () -> Unit,
    onOpenWaveSheet: () -> Unit,
    onOpenQualitySheet: () -> Unit,
    onCycleRepeat: () -> Unit,
    onOpenLyrics: () -> Unit,
) {
    val strings = LocalStrings.current
    val qualityBadge = when {
        streamCodec == "FLAC" -> "FLAC"
        quality == FfiQuality.BEST -> "FLAC"
        quality == FfiQuality.SAVER -> "LQ"
        else -> "HQ"
    }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(44.dp)
            .padding(horizontal = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Box(
            modifier = Modifier
                .size(38.dp)
                .clip(CircleShape)
                .clickable { onOpenQueue() },
            contentAlignment = Alignment.Center,
        ) {
            Icon(GlintIcons.Queue, strings.queue, tint = fg.copy(alpha = 0.72f), modifier = Modifier.size(18.5.dp))
        }

        Box(
            modifier = Modifier
                .size(38.dp)
                .clip(CircleShape)
                .clickable { onToggleShuffle() },
            contentAlignment = Alignment.Center,
        ) {
            Icon(GlintIcons.Shuffle, null, tint = if (shuffle) fg else fg.copy(alpha = 0.64f), modifier = Modifier.size(17.5.dp))
            if (shuffle) {
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .padding(bottom = 2.dp)
                        .size(4.dp)
                        .clip(CircleShape)
                        .background(fg.copy(alpha = 0.92f)),
                )
            }
        }

        GlintGlassSurface(
            hazeState = hazeState,
            shape = CircleShape,
            cornerRadius = 19.dp,
            frostStrength = 0f,
            seed = 73f,
            tintOverride = if (isLight) Color.White.copy(alpha = 0.50f) else Color.White.copy(alpha = 0.13f),
            modifier = Modifier.height(38.dp),
        ) {
            Row(
                modifier = Modifier.height(38.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .height(38.dp)
                        .clickable { onOpenWaveSheet() }
                        .padding(start = 15.dp, end = 12.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = GlintIcons.Wave,
                        contentDescription = strings.myWave,
                        tint = if (isWave) fg else fg.copy(alpha = 0.78f),
                        modifier = Modifier.size(16.5.dp),
                    )
                }
                Box(
                    modifier = Modifier
                        .width(1.dp)
                        .height(15.dp)
                        .background(fg.copy(alpha = if (isLight) 0.14f else 0.18f)),
                )
                Box(
                    modifier = Modifier
                        .height(38.dp)
                        .clickable { onOpenQualitySheet() }
                        .padding(start = 12.dp, end = 14.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    val qualityIcon = when (qualityBadge) {
                        "LQ" -> GlintIcons.QualitySaver
                        "FLAC" -> GlintIcons.QualityBest
                        else -> GlintIcons.QualityBalanced
                    }
                    Icon(
                        imageVector = qualityIcon,
                        contentDescription = qualityBadge,
                        tint = fg.copy(alpha = 0.88f),
                        modifier = Modifier.size(21.dp),
                    )
                }
            }
        }

        Box(
            modifier = Modifier
                .size(38.dp)
                .clip(CircleShape)
                .clickable { onCycleRepeat() },
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = if (repeat == FfiRepeat.ONE) GlintIcons.RepeatOne else GlintIcons.Repeat,
                contentDescription = null,
                tint = if (repeat != FfiRepeat.OFF) fg else fg.copy(alpha = 0.64f),
                modifier = Modifier.size(17.5.dp),
            )
            if (repeat != FfiRepeat.OFF) {
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .padding(bottom = 2.dp)
                        .size(4.dp)
                        .clip(CircleShape)
                        .background(fg.copy(alpha = 0.92f)),
                )
            }
        }

        Box(
            modifier = Modifier
                .size(38.dp)
                .clip(CircleShape)
                .clickable(enabled = hasLyrics) { onOpenLyrics() },
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = GlintIcons.Lyrics,
                contentDescription = strings.lyrics,
                tint = fg.copy(alpha = if (hasLyrics) 0.72f else 0.24f),
                modifier = Modifier.size(18.5.dp),
            )
        }
    }
}

private data class QueueEntry(
    val uid: Long,
    val track: FfiTrack,
)

private fun reconcileEntries(
    existing: List<QueueEntry>,
    tracks: List<FfiTrack>,
    allocUid: () -> Long,
): List<QueueEntry> {
    val buckets = HashMap<String, ArrayDeque<QueueEntry>>(existing.size)
    for (entry in existing) {
        buckets.getOrPut(entry.track.id) { ArrayDeque() }.addLast(entry)
    }
    return tracks.map { track ->
        val reused = buckets[track.id]?.removeFirstOrNull()
        if (reused != null) QueueEntry(uid = reused.uid, track = track) else QueueEntry(uid = allocUid(), track = track)
    }
}

@Composable
private fun QueuePanel(
    queue: List<FfiTrack>,
    currentIndex: Int,
    isPlaying: Boolean,
    shuffle: Boolean,
    repeat: FfiRepeat,
    likedTracks: Set<String>,
    downloads: Set<String>,
    reduceMotion: Boolean,
    fg: Color,
    onPlayIndex: (Int) -> Unit,
    onTogglePlay: () -> Unit,
    onToggleLike: (FfiTrack) -> Unit,
    onMoveNext: (Int) -> Unit,
    onRemoveAt: (Int) -> Unit,
    onReorder: (Int, Int) -> Unit,
    onToggleShuffle: () -> Unit,
    onCycleRepeat: () -> Unit,
    onClearUpNext: () -> Unit,
    onMoreTrack: (FfiTrack, Int) -> Unit,
    onOpenArtist: (String) -> Unit,
) {
    val strings = LocalStrings.current
    val density = LocalDensity.current
    val latestCurrentIndex by rememberUpdatedState(currentIndex)
    val latestOnPlayIndex by rememberUpdatedState(onPlayIndex)

    val upstreamUpcomingTracks = remember(queue, currentIndex) {
        if (currentIndex + 1 < queue.size) queue.subList(currentIndex + 1, queue.size) else emptyList()
    }

    var nextUid by remember { mutableLongStateOf(1L) }
    val allocUid = remember { { val id = nextUid; nextUid = id + 1L; id } }
    var localUpcoming by remember { mutableStateOf(reconcileEntries(emptyList(), upstreamUpcomingTracks, allocUid)) }
    val latestLocalUpcoming by rememberUpdatedState(localUpcoming)

    var draggingUid by remember { mutableStateOf<Long?>(null) }
    var dragStartIdx by remember { mutableIntStateOf(-1) }
    var dragCurIdx by remember { mutableIntStateOf(-1) }
    var dragOffsetY by remember { mutableFloatStateOf(0f) }

    LaunchedEffect(upstreamUpcomingTracks) {
        if (draggingUid == null) {
            val sameOrder = localUpcoming.size == upstreamUpcomingTracks.size &&
                localUpcoming.indices.all { i -> localUpcoming[i].track.id == upstreamUpcomingTracks[i].id }
            if (!sameOrder) {
                localUpcoming = reconcileEntries(localUpcoming, upstreamUpcomingTracks, allocUid)
            }
        }
    }

    fun liveQueueIndex(uid: Long): Int? {
        val upIdx = latestLocalUpcoming.indexOfFirst { it.uid == uid }
        return if (upIdx >= 0) latestCurrentIndex + 1 + upIdx else null
    }

    val listState = rememberLazyListState()
    val rowStepPx = with(density) { 62.dp.toPx() }
    val autoScrollEdgePx = with(density) { 74.dp.toPx() }

    // RUNE keeps "Now playing" pinned at the top and resets only the up-next scroller on track change.
    val currentTrackId = queue.getOrNull(currentIndex)?.id
    LaunchedEffect(currentIndex, currentTrackId) {
        if (draggingUid == null && queue.isNotEmpty()) {
            listState.scrollToItem(index = 0, scrollOffset = 0)
        }
    }

    fun applyDragDelta(dy: Float) {
        if (draggingUid == null || dragCurIdx !in localUpcoming.indices) return
        dragOffsetY += dy
        while (dragOffsetY > rowStepPx * 0.52f && dragCurIdx < localUpcoming.lastIndex) {
            val next = localUpcoming.toMutableList()
            val moved = next.removeAt(dragCurIdx)
            next.add(dragCurIdx + 1, moved)
            localUpcoming = next
            dragCurIdx += 1
            dragOffsetY -= rowStepPx
            Haptics.tick()
        }
        while (dragOffsetY < -rowStepPx * 0.52f && dragCurIdx > 0) {
            val next = localUpcoming.toMutableList()
            val moved = next.removeAt(dragCurIdx)
            next.add(dragCurIdx - 1, moved)
            localUpcoming = next
            dragCurIdx -= 1
            dragOffsetY += rowStepPx
            Haptics.tick()
        }
    }

    fun startDrag(entryUid: Long) {
        val idx = latestLocalUpcoming.indexOfFirst { it.uid == entryUid }
        if (idx < 0) return
        Haptics.medium()
        draggingUid = entryUid
        dragStartIdx = idx
        dragCurIdx = idx
        dragOffsetY = 0f
    }

    fun finishDrag(commit: Boolean) {
        val from = dragStartIdx
        val to = dragCurIdx
        draggingUid = null
        dragStartIdx = -1
        dragCurIdx = -1
        dragOffsetY = 0f
        if (commit && from >= 0 && to >= 0 && from != to) {
            onReorder(latestCurrentIndex + 1 + from, latestCurrentIndex + 1 + to)
        } else if (!commit) {
            localUpcoming = reconcileEntries(localUpcoming, upstreamUpcomingTracks, allocUid)
        }
    }

    LaunchedEffect(draggingUid) {
        val activeUid = draggingUid ?: return@LaunchedEffect
        var lastNs = -1L
        while (draggingUid == activeUid) {
            val dtSec = withFrameNanos { now ->
                val d = if (lastNs < 0L) 0.016f else ((now - lastNs) / 1_000_000_000f).coerceIn(0f, 0.05f)
                lastNs = now
                d
            }
            val layout = listState.layoutInfo
            val draggedInfo = layout.visibleItemsInfo.firstOrNull { it.key == "up-$activeUid" } ?: continue
            val itemCenter = draggedInfo.offset + draggedInfo.size * 0.5f + dragOffsetY
            val vpStart = layout.viewportStartOffset.toFloat()
            val vpEnd = layout.viewportEndOffset.toFloat()
            val maxSpeedPxPerSec = rowStepPx * 7.5f
            val scrollDelta = when {
                itemCenter < vpStart + autoScrollEdgePx -> {
                    val f = ((vpStart + autoScrollEdgePx - itemCenter) / autoScrollEdgePx).coerceIn(0f, 1f)
                    -maxSpeedPxPerSec * f * dtSec
                }
                itemCenter > vpEnd - autoScrollEdgePx -> {
                    val f = ((itemCenter - (vpEnd - autoScrollEdgePx)) / autoScrollEdgePx).coerceIn(0f, 1f)
                    maxSpeedPxPerSec * f * dtSec
                }
                else -> 0f
            }
            if (abs(scrollDelta) > 0.5f) {
                val consumed = listState.scrollBy(scrollDelta)
                if (abs(consumed) > 0.1f) {
                    applyDragDelta(consumed)
                }
            }
        }
    }

    val upNextCount = localUpcoming.size
    val curTrack = queue.getOrNull(currentIndex)
    if (curTrack == null) {
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(strings.queueEmpty, fontSize = 14.sp, color = fg.copy(alpha = 0.56f))
        }
        return
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Column(modifier = Modifier.fillMaxWidth()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 8.dp, end = 8.dp, top = 2.dp, bottom = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(
                    text = strings.nowPlaying,
                    fontSize = 13.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = fg.copy(alpha = 0.72f),
                    modifier = Modifier.weight(1f),
                )
                Box(
                    modifier = Modifier
                        .size(32.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(if (shuffle) fg.copy(alpha = 0.22f) else fg.copy(alpha = 0.10f))
                        .clickable { onToggleShuffle() },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(GlintIcons.Shuffle, null, tint = if (shuffle) fg else fg.copy(alpha = 0.68f), modifier = Modifier.size(16.dp))
                }
                Box(
                    modifier = Modifier
                        .size(32.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(if (repeat != FfiRepeat.OFF) fg.copy(alpha = 0.22f) else fg.copy(alpha = 0.10f))
                        .clickable { onCycleRepeat() },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = if (repeat == FfiRepeat.ONE) GlintIcons.RepeatOne else GlintIcons.Repeat,
                        contentDescription = null,
                        tint = if (repeat != FfiRepeat.OFF) fg else fg.copy(alpha = 0.68f),
                        modifier = Modifier.size(16.dp),
                    )
                }
            }
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 6.dp)
                    .clip(RoundedCornerShape(15.dp))
                    .background(fg.copy(alpha = if (GlintTheme.colors.isLight) 0.075f else 0.095f)),
            ) {
                QueueTrackRow(
                    track = curTrack,
                    isCurrent = true,
                    isPlaying = isPlaying,
                    isDownloaded = downloads.contains(curTrack.id),
                    liked = likedTracks.contains(curTrack.id),
                    durationMs = curTrack.durationMs,
                    showGrip = false,
                    isDragging = false,
                    fg = fg,
                    onClick = onTogglePlay,
                    onToggleLike = { onToggleLike(curTrack) },
                    onMoreClick = { onMoreTrack(curTrack, currentIndex) },
                    onOpenArtist = onOpenArtist,
                )
            }
        }

        Spacer(Modifier.height(10.dp))

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 8.dp, end = 8.dp, bottom = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                text = strings.upNext,
                fontSize = 13.sp,
                fontWeight = FontWeight.SemiBold,
                color = fg.copy(alpha = 0.72f),
            )
            if (upNextCount > 0) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(strings.tracksCount(upNextCount), fontSize = 13.sp, color = fg.copy(alpha = 0.56f))
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(10.dp))
                            .background(fg.copy(alpha = 0.12f))
                            .clickable { onClearUpNext() }
                            .padding(horizontal = 10.dp, vertical = 5.dp),
                    ) {
                        Text(strings.clear, fontSize = 12.sp, fontWeight = FontWeight.Medium, color = fg.copy(alpha = 0.92f))
                    }
                }
            }
        }

        LazyColumn(
            state = listState,
            userScrollEnabled = draggingUid == null,
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)
                .drawWithContent {
                    drawContent()
                    val fadeFrac = (24.dp.toPx() / size.height.coerceAtLeast(1f)).coerceIn(0.02f, 0.16f)
                    drawRect(
                        brush = Brush.verticalGradient(
                            0f to Color.Transparent,
                            fadeFrac to Color.Black,
                            (1f - fadeFrac) to Color.Black,
                            1f to Color.Transparent,
                        ),
                        blendMode = BlendMode.DstIn,
                    )
                },
            contentPadding = PaddingValues(start = 6.dp, end = 6.dp, bottom = 28.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            if (upNextCount == 0) {
                item(key = "np-queue-next-empty") {
                    Text(
                        text = strings.queueEmpty,
                        fontSize = 13.sp,
                        color = fg.copy(alpha = 0.48f),
                        modifier = Modifier.padding(start = 8.dp, top = 10.dp),
                    )
                }
            }
            itemsIndexed(
                items = localUpcoming,
                key = { _, entry -> "up-${entry.uid}" },
                contentType = { _, _ -> "queue_track" },
            ) { _, entry ->
                val isDragging = draggingUid == entry.uid
                val liftScale by animateFloatAsState(
                    targetValue = if (isDragging) 1.02f else 1f,
                    animationSpec = spring(dampingRatio = 0.86f, stiffness = Spring.StiffnessMedium),
                    label = "qDragScale",
                )
                val siblingAlpha by animateFloatAsState(
                    targetValue = if (draggingUid != null && !isDragging) 0.58f else 1f,
                    animationSpec = spring(dampingRatio = 1f, stiffness = Spring.StiffnessMedium),
                    label = "qDragDim",
                )
                Box(
                    modifier = Modifier
                        .zIndex(if (isDragging) 20f else 0f)
                        .then(
                            if (isDragging) {
                                Modifier.graphicsLayer {
                                    translationY = dragOffsetY
                                    scaleX = liftScale
                                    scaleY = liftScale
                                    clip = false
                                }
                            } else {
                                Modifier
                                    .graphicsLayer { alpha = siblingAlpha }
                                    .animateItem(
                                        placementSpec = spring(dampingRatio = 0.86f, stiffness = Spring.StiffnessMedium),
                                    )
                            },
                        ),
                ) {
                    RuneSwipeableQueueRow(
                        entryUid = entry.uid,
                        track = entry.track,
                        isDownloaded = downloads.contains(entry.track.id),
                        liked = likedTracks.contains(entry.track.id),
                        isDragging = isDragging,
                        anyDragging = draggingUid != null,
                        fg = fg,
                        onClick = {
                            if (draggingUid == null) {
                                liveQueueIndex(entry.uid)?.let(latestOnPlayIndex)
                            }
                        },
                        onToggleLike = { onToggleLike(entry.track) },
                        onMoreClick = { liveQueueIndex(entry.uid)?.let { idx -> onMoreTrack(entry.track, idx) } },
                        onOpenArtist = onOpenArtist,
                        onDragStart = { startDrag(entry.uid) },
                        onDragDeltaY = { dy -> applyDragDelta(dy) },
                        onDragEnd = { finishDrag(commit = true) },
                        onDragCancel = { finishDrag(commit = false) },
                        onSwipeRightPlayNext = {
                            val upIdx = latestLocalUpcoming.indexOfFirst { it.uid == entry.uid }
                            if (upIdx >= 0) {
                                val qIdx = latestCurrentIndex + 1 + upIdx
                                if (upIdx > 0) {
                                    val next = latestLocalUpcoming.toMutableList()
                                    val moved = next.removeAt(upIdx)
                                    next.add(0, moved)
                                    localUpcoming = next
                                }
                                onMoveNext(qIdx)
                            }
                        },
                        onSwipeLeftRemove = {
                            val upIdx = latestLocalUpcoming.indexOfFirst { it.uid == entry.uid }
                            if (upIdx >= 0) {
                                val qIdx = latestCurrentIndex + 1 + upIdx
                                val next = latestLocalUpcoming.toMutableList()
                                next.removeAt(upIdx)
                                localUpcoming = next
                                onRemoveAt(qIdx)
                            }
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun RuneSwipeableQueueRow(
    entryUid: Long,
    track: FfiTrack,
    isDownloaded: Boolean,
    liked: Boolean,
    isDragging: Boolean,
    anyDragging: Boolean,
    fg: Color,
    onClick: () -> Unit,
    onToggleLike: () -> Unit,
    onMoreClick: () -> Unit,
    onOpenArtist: (String) -> Unit,
    onDragStart: () -> Unit,
    onDragDeltaY: (Float) -> Unit,
    onDragEnd: () -> Unit,
    onDragCancel: () -> Unit,
    onSwipeRightPlayNext: () -> Unit,
    onSwipeLeftRemove: () -> Unit,
) {
    val colors = GlintTheme.colors
    val density = LocalDensity.current
    val scope = rememberCoroutineScope()
    val offsetX = remember(entryUid) { Animatable(0f) }
    var liveDx by remember(entryUid) { mutableFloatStateOf(Float.NaN) }
    var rowCoords by remember { mutableStateOf<LayoutCoordinates?>(null) }
    val thresholdPx = with(density) { 54.dp.toPx() }
    val maxDragPx = with(density) { 88.dp.toPx() }

    val latestAnyDragging by rememberUpdatedState(anyDragging)
    val latestOnDragStart by rememberUpdatedState(onDragStart)
    val latestOnDragDeltaY by rememberUpdatedState(onDragDeltaY)
    val latestOnDragEnd by rememberUpdatedState(onDragEnd)
    val latestOnDragCancel by rememberUpdatedState(onDragCancel)
    val latestOnSwipeRight by rememberUpdatedState(onSwipeRightPlayNext)
    val latestOnSwipeLeft by rememberUpdatedState(onSwipeLeftRemove)

    val dx = when {
        isDragging -> 0f
        !liveDx.isNaN() -> liveDx
        else -> offsetX.value
    }

    // Gesture surface stays stationary so pointer coordinates never drift with the sliding row.
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .onGloballyPositioned { rowCoords = it }
            .pointerInput(entryUid, thresholdPx, maxDragPx) {
                val slop = viewConfiguration.touchSlop
                val longPressMs = viewConfiguration.longPressTimeoutMillis
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    if (latestAnyDragging) return@awaitEachGesture
                    val pointerId = down.id
                    val startPos = down.position
                    var lastPos = startPos
                    val downTimeMs = down.uptimeMillis
                    var mode = 0 // 0 = undecided, 1 = horizontal swipe, 2 = vertical reorder
                    var armedDir = 0
                    var curDx = 0f
                    var lastWinY = rowCoords?.localToWindow(startPos)?.y ?: startPos.y
                    var cancelled = false

                    while (mode == 0) {
                        val remaining = (longPressMs - (android.os.SystemClock.uptimeMillis() - downTimeMs)).coerceAtLeast(0L)
                        val event = if (remaining > 0L) {
                            withTimeoutOrNull(remaining) { awaitPointerEvent() }
                        } else {
                            null
                        }
                        if (event == null) {
                            if (latestAnyDragging) return@awaitEachGesture
                            mode = 2
                            lastWinY = rowCoords?.localToWindow(lastPos)?.y ?: lastPos.y
                            latestOnDragStart()
                            break
                        }
                        val change = event.changes.firstOrNull { it.id == pointerId } ?: return@awaitEachGesture
                        if (!change.pressed || change.isConsumed) return@awaitEachGesture
                        lastPos = change.position
                        val totalDx = change.position.x - startPos.x
                        val totalDy = change.position.y - startPos.y
                        if (abs(totalDx) > slop && abs(totalDx) >= abs(totalDy) * 0.85f) {
                            mode = 1
                            scope.launch { offsetX.stop() }
                            val damped = if (abs(totalDx) <= thresholdPx) {
                                totalDx
                            } else {
                                val over = abs(totalDx) - thresholdPx
                                (if (totalDx >= 0f) 1f else -1f) * (thresholdPx + over * 0.25f).coerceAtMost(maxDragPx)
                            }
                            curDx = damped
                            liveDx = damped
                            change.consume()
                        } else if (abs(totalDy) > slop && abs(totalDy) > abs(totalDx)) {
                            // Let LazyColumn scroll normally when moving vertically before long press.
                            return@awaitEachGesture
                        }
                    }

                    while (true) {
                        val event = awaitPointerEvent()
                        val change = event.changes.firstOrNull { it.id == pointerId }
                        if (change == null) {
                            cancelled = true
                            break
                        }
                        if (!change.pressed) {
                            if (mode != 0) change.consume()
                            break
                        }
                        if (change.isConsumed) {
                            cancelled = true
                            break
                        }
                        if (mode == 1) {
                            change.consume()
                            val raw = change.position.x - startPos.x
                            val damped = if (abs(raw) <= thresholdPx) {
                                raw
                            } else {
                                val over = abs(raw) - thresholdPx
                                (if (raw >= 0f) 1f else -1f) * (thresholdPx + over * 0.25f).coerceAtMost(maxDragPx)
                            }
                            val nextArmed = when {
                                damped >= thresholdPx -> 1
                                damped <= -thresholdPx -> -1
                                else -> 0
                            }
                            if (nextArmed != armedDir) {
                                armedDir = nextArmed
                                Haptics.tick()
                            }
                            curDx = damped
                            liveDx = damped
                        } else if (mode == 2) {
                            change.consume()
                            val curWinY = rowCoords?.localToWindow(change.position)?.y ?: change.position.y
                            val dy = curWinY - lastWinY
                            lastWinY = curWinY
                            if (abs(dy) > 0.01f) {
                                latestOnDragDeltaY(dy)
                            }
                        }
                    }

                    if (mode == 1) {
                        val finalDx = curDx
                        val startSnap = finalDx
                        if (!cancelled && finalDx <= -thresholdPx) {
                            liveDx = Float.NaN
                            latestOnSwipeLeft()
                        } else {
                            scope.launch {
                                offsetX.snapTo(startSnap)
                                liveDx = Float.NaN
                                offsetX.animateTo(0f, spring(dampingRatio = 0.80f, stiffness = Spring.StiffnessMedium))
                            }
                            if (!cancelled && finalDx >= thresholdPx) {
                                latestOnSwipeRight()
                            }
                        }
                    } else if (mode == 2) {
                        if (cancelled) latestOnDragCancel() else latestOnDragEnd()
                    }
                }
            },
    ) {
        if (!isDragging && abs(dx) > 4f) {
            val isRight = dx > 0f
            val progress = (abs(dx) / thresholdPx).coerceIn(0f, 1f)
            val ease = progress * progress * (3f - 2f * progress)
            val armed = abs(dx) >= thresholdPx
            val iconScale = if (armed) 1.20f else 0.55f + 0.45f * ease
            val iconTint = when {
                armed && isRight -> colors.accent
                armed && !isRight -> Color(0xFFFF5C5C)
                else -> fg.copy(alpha = (0.65f + 0.30f * ease).coerceIn(0f, 1f))
            }
            Box(
                modifier = Modifier
                    .matchParentSize()
                    .padding(horizontal = 18.dp),
                contentAlignment = if (isRight) Alignment.CenterStart else Alignment.CenterEnd,
            ) {
                Icon(
                    imageVector = if (isRight) GlintIcons.QueueNext else GlintIcons.Trash,
                    contentDescription = null,
                    tint = iconTint,
                    modifier = Modifier
                        .size(21.dp)
                        .scale(iconScale)
                        .graphicsLayer { alpha = ease },
                )
            }
        }

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .offset { IntOffset(dx.roundToInt(), 0) },
        ) {
            QueueTrackRow(
                track = track,
                isCurrent = false,
                isPlaying = false,
                isDownloaded = isDownloaded,
                liked = liked,
                durationMs = track.durationMs,
                showGrip = true,
                isDragging = isDragging,
                fg = fg,
                onClick = onClick,
                onToggleLike = onToggleLike,
                onMoreClick = onMoreClick,
                onOpenArtist = onOpenArtist,
            )
        }
    }
}

@Composable
private fun QueueTrackRow(
    track: FfiTrack,
    isCurrent: Boolean,
    isPlaying: Boolean,
    isDownloaded: Boolean,
    showGrip: Boolean,
    isDragging: Boolean,
    fg: Color,
    onClick: () -> Unit,
    onMoreClick: () -> Unit,
    onOpenArtist: (String) -> Unit,
    liked: Boolean = false,
    durationMs: ULong = 0u,
    onToggleLike: () -> Unit = {},
    gripModifier: Modifier = Modifier,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(62.dp)
            .clip(RoundedCornerShape(15.dp))
            .background(Color.Transparent)
            .clickable(enabled = !isDragging, onClick = onClick)
            .padding(start = 8.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(modifier = Modifier.size(46.dp)) {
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
                        .background(Color.Black.copy(alpha = 0.46f)),
                    contentAlignment = Alignment.Center,
                ) {
                    PlayingBarsIndicator(playing = isPlaying, tint = Color.White)
                }
            }
        }
        Spacer(Modifier.width(10.dp))
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(
                    text = track.fullTitle,
                    fontSize = 15.sp,
                    fontWeight = if (isCurrent) FontWeight.SemiBold else FontWeight.Medium,
                    color = if (isCurrent) fg else fg.copy(alpha = 0.94f),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                if (track.explicit) {
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(4.dp))
                            .background(fg.copy(alpha = 0.12f))
                            .padding(horizontal = 4.dp, vertical = 1.dp),
                    ) {
                        Text("E", fontSize = 9.5.sp, fontWeight = FontWeight.Bold, color = fg.copy(alpha = 0.65f))
                    }
                }
            }
            ClickableArtistsText(
                names = track.artistNames,
                ids = track.artistIds,
                fallbackText = track.artistsLine,
                color = fg.copy(alpha = 0.64f),
                style = TextStyle(fontSize = 13.sp),
                onOpenArtist = onOpenArtist,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (isDownloaded) {
            Icon(
                imageVector = GlintIcons.Check,
                contentDescription = null,
                tint = Color(0xFF3DD27F).copy(alpha = 0.85f),
                modifier = Modifier.size(14.dp),
            )
            Spacer(Modifier.width(2.dp))
        }
        if (durationMs > 0u) {
            Text(
                text = formatQueueDuration(durationMs.toLong()),
                fontSize = 12.sp,
                color = fg.copy(alpha = 0.52f),
                modifier = Modifier.padding(end = 2.dp),
            )
        }
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(CircleShape)
                .clickable(onClick = onToggleLike),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = if (liked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                contentDescription = null,
                tint = if (liked) Color(0xFFFF5C5C) else fg.copy(alpha = 0.52f),
                modifier = Modifier.size(17.dp),
            )
        }
        if (showGrip) {
            Box(
                modifier = Modifier
                    .size(26.dp)
                    .then(gripModifier),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = GlintIcons.DragHandle,
                    contentDescription = null,
                    tint = fg.copy(alpha = 0.36f),
                    modifier = Modifier.size(16.dp),
                )
            }
        } else {
            Box(
                modifier = Modifier
                    .size(34.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onMoreClick),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = GlintIcons.MoreVert,
                    contentDescription = null,
                    tint = fg.copy(alpha = 0.62f),
                    modifier = Modifier.size(18.5.dp),
                )
            }
        }
    }
}

private fun formatQueueDuration(ms: Long): String {
    val secs = (ms / 1000L).coerceAtLeast(0L)
    val mins = secs / 60L
    return if (mins >= 60L) "${mins / 60L}:${(mins % 60L).toString().padStart(2, '0')}:${(secs % 60L).toString().padStart(2, '0')}"
    else "$mins:${(secs % 60L).toString().padStart(2, '0')}"
}

private class LyricClockAnchor(var posMs: Long, var realtimeMs: Long)

@Composable
private fun rememberInterpolatedLyricMs(
    positionFlow: StateFlow<Long>,
    playing: Boolean,
    loading: Boolean,
    durationMs: Long,
): State<Long> {
    val rawPosMs by positionFlow.collectAsState()
    val state = remember { mutableLongStateOf(rawPosMs) }
    val anchor = remember { LyricClockAnchor(rawPosMs, android.os.SystemClock.elapsedRealtime()) }

    LaunchedEffect(rawPosMs) {
        val now = android.os.SystemClock.elapsedRealtime()
        if (!playing || loading) {
            anchor.posMs = rawPosMs
            anchor.realtimeMs = now
            state.longValue = rawPosMs
            return@LaunchedEffect
        }
        val est = anchor.posMs + (now - anchor.realtimeMs).coerceAtLeast(0L)
        val drift = rawPosMs - est
        when {
            abs(drift) >= 250L -> {
                anchor.posMs = rawPosMs
                anchor.realtimeMs = now
            }
            drift >= 0L -> {
                anchor.posMs = est + (drift * 0.45).toLong()
                anchor.realtimeMs = now
            }
            else -> {
                // Keep word fill monotonic when ExoPlayer reports a slightly lagged position.
                anchor.posMs = est
                anchor.realtimeMs = now
            }
        }
    }

    LaunchedEffect(playing, loading, durationMs) {
        if (!playing || loading) {
            state.longValue = anchor.posMs
            return@LaunchedEffect
        }
        while (true) {
            withFrameNanos {
                val elapsed = (android.os.SystemClock.elapsedRealtime() - anchor.realtimeMs).coerceAtLeast(0L)
                val est = anchor.posMs + elapsed
                state.longValue = if (durationMs > 0L) est.coerceAtMost(durationMs) else est
            }
        }
    }
    return state
}

private fun localizedPartName(raw: String, isEn: Boolean): String {
    val clean = raw.trim().lowercase()
    val base = clean.substringBefore(' ').trim()
    val suffix = clean.substringAfter(' ', "").trim()
    val label = when (base) {
        "verse" -> if (isEn) "Verse" else "Куплет"
        "chorus" -> if (isEn) "Chorus" else "Припев"
        "pre-chorus", "prechorus" -> if (isEn) "Pre-chorus" else "Предприпев"
        "post-chorus", "postchorus" -> if (isEn) "Post-chorus" else "Постприпев"
        "bridge" -> if (isEn) "Bridge" else "Бридж"
        "intro" -> if (isEn) "Intro" else "Интро"
        "outro" -> if (isEn) "Outro" else "Аутро"
        "hook" -> if (isEn) "Hook" else "Хук"
        "refrain" -> if (isEn) "Refrain" else "Рефрен"
        "interlude" -> if (isEn) "Interlude" else "Интерлюдия"
        "drop" -> if (isEn) "Drop" else "Дроп"
        "solo" -> if (isEn) "Solo" else "Соло"
        "breakdown" -> if (isEn) "Breakdown" else "Брейкдаун"
        else -> raw.trim().replaceFirstChar { it.uppercase() }
    }
    return if (suffix.isNotEmpty() && suffix.all { it.isDigit() }) "$label $suffix" else label
}

@Composable
private fun LyricsCountInDots(
    posMsState: State<Long>,
    firstVocalMs: Long,
    lyricAlign: Int,
    reduceMotion: Boolean,
    fg: Color,
    modifier: Modifier = Modifier,
) {
    val countMs = 3000L
    val dissolveMs = 420L
    val targetEndMs = (firstVocalMs - 250L).coerceAtLeast(countMs)
    val align = when (lyricAlign) {
        1 -> Alignment.Center
        2 -> Alignment.CenterEnd
        else -> Alignment.CenterStart
    }

    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(38.dp),
        contentAlignment = align,
    ) {
        Canvas(modifier = Modifier.size(width = 60.dp, height = 38.dp)) {
            if (firstVocalMs <= countMs) return@Canvas
            val posMs = posMsState.value
            val since = countMs - (targetEndMs - posMs)
            if (since >= countMs + dissolveMs || (reduceMotion && since >= countMs)) return@Canvas

            val w = size.width
            val cy = size.height * 0.5f
            val dp = density
            val midX = w * 0.5f
            val baseXs = floatArrayOf(12f * dp, midX, w - 12f * dp)

            if (since >= countMs) {
                val u = ((since - countMs).toFloat() / dissolveMs.toFloat()).coerceIn(0f, 1f)
                val eased = u * u * (3f - 2f * u)
                val fade = (1f - eased) * (1f - eased * 0.35f)
                if (fade > 0.008f) {
                    for (i in 0 until 3) {
                        val bx = baseXs[i] + (midX - baseXs[i]) * (0.12f + 0.24f * eased)
                        val by = cy - 6f * dp * eased
                        val r = (4.7f * (1f - 0.52f * eased)).coerceAtLeast(0.8f) * dp
                        drawCircle(
                            color = fg.copy(alpha = (0.90f * fade).coerceIn(0f, 1f)),
                            radius = r,
                            center = Offset(bx, by),
                        )
                    }
                }
            } else {
                val tSec = posMs / 1000f
                val gather = if (since > countMs - 340L) {
                    ((since - (countMs - 340L)).toFloat() / 340f).coerceIn(0f, 1f)
                } else {
                    0f
                }
                val gatherE = gather * gather * (3f - 2f * gather)

                for (i in 0 until 3) {
                    val (rDp, dyDp, alpha) = if (since < 0L) {
                        val wave = 0.5f + 0.5f * sin(tSec * 2.2f - i * 0.85f)
                        Triple(3.5f + 0.95f * wave, -1.6f * wave, 0.28f + 0.32f * wave)
                    } else {
                        val beatMs = (since.toFloat() - i * 1000f).coerceAtLeast(0f)
                        val u = (beatMs / 560f).coerceIn(0f, 1f)
                        val oneMinus = 1f - u
                        val e = 1f - oneMinus * oneMinus * oneMinus
                        val lift = if (u > 0f && u < 1f) -3.4f * sin(PI.toFloat() * u) * (1f - 0.3f * u) else 0f
                        val r = 3.65f + 1.1f * e + 0.30f * sin(PI.toFloat() * u)
                        val a = (0.26f + 0.66f * e + 0.04f * gatherE).coerceAtMost(0.94f)
                        Triple(r, lift, a)
                    }
                    val bx = baseXs[i] + (midX - baseXs[i]) * (0.12f * gatherE)
                    val by = cy + dyDp * dp
                    drawCircle(
                        color = fg.copy(alpha = alpha.coerceIn(0f, 1f)),
                        radius = rDp * dp,
                        center = Offset(bx, by),
                    )
                }
            }
        }
    }
}

@Composable
private fun ActiveKaraokeLineText(
    words: List<io.github.orphytype.glint.model.FfiLyricWord>,
    posMsState: State<Long>,
    fg: Color,
    fontFamily: androidx.compose.ui.text.font.FontFamily,
    fontSize: androidx.compose.ui.unit.TextUnit,
    fontWeight: FontWeight,
    letterSpacing: androidx.compose.ui.unit.TextUnit,
    lineHeight: androidx.compose.ui.unit.TextUnit,
    textAlign: TextAlign,
    modifier: Modifier,
) {
    val posMs = posMsState.value
    val annotated = buildAnnotatedString {
        val lastIdx = words.lastIndex
        words.forEachIndexed { wi, w ->
            val start = w.startMs.toLong()
            val end = w.endMs.toLong().coerceAtLeast(start + 1L)
            val p = ((posMs - start).toFloat() / (end - start).toFloat()).coerceIn(0f, 1f)
            val eased = p * p * (3f - 2f * p)
            val q = (eased * 48f).roundToInt() / 48f
            val wAlpha = 0.44f + 0.56f * q
            withStyle(SpanStyle(color = fg.copy(alpha = wAlpha))) {
                append(w.text)
                if (w.spaceAfter && wi < lastIdx) append(' ')
            }
        }
    }
    Text(
        text = annotated,
        fontFamily = fontFamily,
        fontSize = fontSize,
        fontWeight = fontWeight,
        letterSpacing = letterSpacing,
        lineHeight = lineHeight,
        textAlign = textAlign,
        modifier = modifier,
    )
}

@Composable
private fun LyricsPanel(
    trackId: String,
    lyrics: FfiLyrics?,
    loading: Boolean,
    playing: Boolean,
    trackLoading: Boolean,
    durationMs: Long,
    lyricSize: Int,
    lyricAlign: Int,
    lyricFont: Int,
    reduceMotion: Boolean,
    positionFlow: StateFlow<Long>,
    fg: Color,
    onSeekMs: (Long) -> Unit,
) {
    val strings = LocalStrings.current
    if (loading) {
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            LyricsBones(fg = fg)
        }
        return
    }
    if (lyrics == null || (lyrics.lines.isEmpty() && !lyrics.instrumental)) {
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(strings.noLyrics, color = fg.copy(alpha = 0.65f), style = MaterialTheme.typography.bodyLarge)
        }
        return
    }
    if (lyrics.instrumental) {
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(strings.instrumental, color = fg.copy(alpha = 0.78f), style = MaterialTheme.typography.titleMedium)
        }
        return
    }

    val posMsState = rememberInterpolatedLyricMs(
        positionFlow = positionFlow,
        playing = playing,
        loading = trackLoading,
        durationMs = durationMs,
    )
    val listState = rememberLazyListState()
    val isUserDragging by listState.interactionSource.collectIsDraggedAsState()
    var lastManualDragEndedAt by remember(trackId) { mutableLongStateOf(0L) }
    var snappedForTrack by remember(trackId) { mutableStateOf(false) }

    LaunchedEffect(isUserDragging) {
        if (isUserDragging) {
            lastManualDragEndedAt = System.currentTimeMillis()
        } else if (lastManualDragEndedAt != 0L) {
            lastManualDragEndedAt = System.currentTimeMillis()
        }
    }

    val firstVocalMs = remember(lyrics) {
        lyrics.lines.firstOrNull { it.timeMs != null && (it.text.isNotBlank() || it.words.isNotEmpty()) }?.let { first ->
            first.words.firstOrNull()?.startMs?.toLong() ?: first.timeMs?.toLong()
        } ?: 0L
    }
    val hasCountIn = lyrics.synced && firstVocalMs > 3000L

    val activeIdx by remember(lyrics) {
        derivedStateOf {
            if (!lyrics.synced) {
                -1
            } else {
                val leadPos = posMsState.value + 250L
                var idx = -1
                for (i in lyrics.lines.indices) {
                    val t = lyrics.lines[i].timeMs?.toLong() ?: continue
                    if (t <= leadPos) idx = i else break
                }
                idx
            }
        }
    }

    val textAlign = when (lyricAlign) {
        1 -> TextAlign.Center
        2 -> TextAlign.End
        else -> TextAlign.Start
    }
    val colAlign = when (lyricAlign) {
        1 -> Alignment.CenterHorizontally
        2 -> Alignment.End
        else -> Alignment.Start
    }
    val isSerif = lyricFont == 1
    val lyricFontFamily = if (isSerif) CormorantFontFamily else OnestFontFamily
    val lyricWeight = if (isSerif) FontWeight.Medium else FontWeight.SemiBold

    BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
        val density = LocalDensity.current
        val vpHeight = maxHeight
        val vpHeightPx = with(density) { vpHeight.toPx() }.coerceAtLeast(1f)
        val topPad = vpHeight * 0.38f
        val topPadPx = with(density) { topPad.toPx() }
        val restCenterY = vpHeightPx * 0.42f

        val winScale = remember(maxWidth) {
            ((maxWidth.value / 400f).coerceIn(0.86f, 1.06f) * 50f).roundToInt() / 50f
        }
        val (baseSz, baseLh) = when (lyricSize) {
            0 -> 35f to 40f
            1 -> 42f to 48f
            else -> 48f to 55f
        }
        val scaledSz = if (isSerif) (baseSz * winScale) else (baseSz * 0.80f * winScale)
        val scaledLh = if (isSerif) (baseLh * winScale) else (baseLh * 0.92f * winScale)
        val fontSizeSp = scaledSz.roundToInt().coerceAtLeast(18).sp
        val lineHeightSp = scaledLh.roundToInt().coerceAtLeast(scaledSz.roundToInt() + 5).sp
        val letterSpacingSp = (if (isSerif) -scaledSz * 0.008f else -scaledSz * 0.02f).sp
        val asideSizeSp = ((if (isSerif) 21f else 21f * 0.80f) * winScale).roundToInt().coerceAtLeast(14).sp
        val asideLhSp = ((if (isSerif) 26f else 26f * 0.92f) * winScale).roundToInt().coerceAtLeast(18).sp
        val lineGapDp = (20f * winScale).roundToInt().coerceAtLeast(14).dp

        LaunchedEffect(trackId, activeIdx, hasCountIn) {
            if (!lyrics.synced) return@LaunchedEffect
            val itemIndex = if (activeIdx < 0) 0 else (activeIdx + if (hasCountIn) 1 else 0)
            if (!snappedForTrack) {
                snappedForTrack = true
                val estOffset = (topPadPx - restCenterY + with(density) { 26.dp.toPx() }).roundToInt()
                listState.scrollToItem(itemIndex, scrollOffset = estOffset.coerceAtLeast(0))
                return@LaunchedEffect
            }
            val userPaused = isUserDragging || (lastManualDragEndedAt != 0L && System.currentTimeMillis() - lastManualDragEndedAt < 3500L)
            if (userPaused) return@LaunchedEffect

            val visible = listState.layoutInfo.visibleItemsInfo.firstOrNull { it.index == itemIndex }
            if (visible != null) {
                val itemCenterY = topPadPx + visible.offset + visible.size * 0.5f
                val deltaPx = itemCenterY - restCenterY
                if (abs(deltaPx) > 3f) {
                    if (reduceMotion) {
                        listState.scrollBy(deltaPx)
                    } else {
                        listState.animateScrollBy(
                            value = deltaPx,
                            animationSpec = spring(
                                dampingRatio = 1f,
                                stiffness = 135f,
                            ),
                        )
                    }
                }
            } else {
                val estOffset = (topPadPx - restCenterY + with(density) { 26.dp.toPx() }).roundToInt()
                listState.scrollToItem(itemIndex, scrollOffset = estOffset.coerceAtLeast(0))
            }
        }

        val showBrowseAlpha = isUserDragging || (lastManualDragEndedAt != 0L && System.currentTimeMillis() - lastManualDragEndedAt < 3500L)

        LazyColumn(
            state = listState,
            modifier = Modifier
                .fillMaxSize()
                .graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)
                .drawWithContent {
                    drawContent()
                    val fadeFrac = (56.dp.toPx() / size.height.coerceAtLeast(1f)).coerceIn(0.05f, 0.20f)
                    drawRect(
                        brush = Brush.verticalGradient(
                            0f to Color.Transparent,
                            fadeFrac to Color.Black,
                            (1f - fadeFrac) to Color.Black,
                            1f to Color.Transparent,
                        ),
                        blendMode = BlendMode.DstIn,
                    )
                },
            contentPadding = PaddingValues(top = topPad, bottom = vpHeight * 0.56f),
            verticalArrangement = Arrangement.spacedBy(lineGapDp),
        ) {
            if (hasCountIn) {
                item(key = "ly-count-in-$trackId", contentType = "count_in") {
                    LyricsCountInDots(
                        posMsState = posMsState,
                        firstVocalMs = firstVocalMs,
                        lyricAlign = lyricAlign,
                        reduceMotion = reduceMotion,
                        fg = fg,
                    )
                }
            }

            itemsIndexed(
                items = lyrics.lines,
                key = { idx, _ -> "ly-$trackId-$idx" },
                contentType = { _, _ -> "lyric_line" },
            ) { idx, line ->
                val prevPart = lyrics.lines.getOrNull(idx - 1)?.part
                val partHeader = line.part?.takeIf { it.isNotBlank() && it != prevPart }

                val delta = if (activeIdx >= 0) idx - activeIdx else idx + 1
                val isActive = lyrics.synced && idx == activeIdx
                val targetAlpha = when {
                    !lyrics.synced -> 0.95f
                    delta == 0 -> 1f
                    showBrowseAlpha -> when {
                        delta == 1 -> 0.68f
                        delta == 2 -> 0.56f
                        delta == 3 -> 0.46f
                        delta == 4 -> 0.38f
                        delta > 4 -> 0.32f
                        delta == -1 -> 0.62f
                        delta == -2 -> 0.50f
                        delta == -3 -> 0.40f
                        delta == -4 -> 0.32f
                        else -> 0.26f
                    }
                    delta > 0 -> when (delta) {
                        1 -> 0.46f
                        2 -> 0.30f
                        3 -> 0.18f
                        4 -> 0.11f
                        else -> 0.06f
                    }
                    else -> when (-delta) {
                        1 -> 0.24f
                        2 -> 0.12f
                        3 -> 0.06f
                        4 -> 0.025f
                        else -> 0.0f
                    }
                }
                val alpha by animateFloatAsState(
                    targetValue = targetAlpha,
                    animationSpec = if (reduceMotion) tween(1) else spring(dampingRatio = 1f, stiffness = 180f),
                    label = "lyricAlpha",
                )

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalAlignment = colAlign,
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    if (partHeader != null) {
                        Text(
                            text = localizedPartName(partHeader, strings.isEn).uppercase(),
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            letterSpacing = 1.1.sp,
                            color = fg.copy(alpha = (alpha * 0.54f).coerceIn(0.14f, 0.50f)),
                            textAlign = textAlign,
                            modifier = Modifier.padding(top = 8.dp, bottom = 2.dp),
                        )
                    }

                    val hasWords = isActive && !reduceMotion && line.words.isNotEmpty()
                    val lineModifier = Modifier
                        .fillMaxWidth()
                        .graphicsLayer {
                            this.alpha = alpha
                        }
                        .clip(RoundedCornerShape(10.dp))
                        .clickable(enabled = line.timeMs != null) {
                            lastManualDragEndedAt = 0L
                            line.timeMs?.let { onSeekMs(it.toLong()) }
                        }
                        .padding(vertical = 2.dp)

                    val plainText = remember(line) {
                        if (line.words.isNotEmpty()) {
                            buildString {
                                val lastIdx = line.words.lastIndex
                                line.words.forEachIndexed { wi, w ->
                                    append(w.text)
                                    if (w.spaceAfter && wi < lastIdx) append(' ')
                                }
                            }
                        } else {
                            line.text.ifBlank { "•••" }
                        }
                    }
                    if (hasWords) {
                        ActiveKaraokeLineText(
                            words = line.words,
                            posMsState = posMsState,
                            fg = fg,
                            fontFamily = lyricFontFamily,
                            fontSize = fontSizeSp,
                            fontWeight = lyricWeight,
                            letterSpacing = letterSpacingSp,
                            lineHeight = lineHeightSp,
                            textAlign = textAlign,
                            modifier = lineModifier,
                        )
                    } else {
                        Text(
                            text = plainText,
                            fontFamily = lyricFontFamily,
                            fontSize = fontSizeSp,
                            fontWeight = lyricWeight,
                            letterSpacing = letterSpacingSp,
                            lineHeight = lineHeightSp,
                            color = fg,
                            textAlign = textAlign,
                            modifier = lineModifier,
                        )
                    }

                    if (line.backingText.isNotBlank()) {
                        Text(
                            text = line.backingText,
                            fontFamily = lyricFontFamily,
                            fontSize = asideSizeSp,
                            fontWeight = FontWeight.Medium,
                            lineHeight = asideLhSp,
                            color = fg.copy(alpha = (alpha * 0.64f).coerceIn(0.04f, 0.68f)),
                            textAlign = textAlign,
                        )
                    }
                }
            }

            if (lyrics.writers.isNotEmpty() || !lyrics.provider.isNullOrBlank()) {
                item(key = "lyrics-credits", contentType = "credits") {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 22.dp),
                        horizontalAlignment = colAlign,
                        verticalArrangement = Arrangement.spacedBy(5.dp),
                    ) {
                        if (lyrics.writers.isNotEmpty()) {
                            Text(
                                text = "${strings.lyricsWriters}: ${lyrics.writers.joinToString(", ")}",
                                fontSize = 13.sp,
                                fontWeight = FontWeight.Medium,
                                lineHeight = 18.5.sp,
                                color = fg.copy(alpha = 0.48f),
                                textAlign = textAlign,
                            )
                        }
                        lyrics.provider?.takeIf { it.isNotBlank() }?.let { provider ->
                            Text(
                                text = "${strings.lyricsSource}: $provider",
                                fontSize = 13.sp,
                                fontWeight = FontWeight.Medium,
                                lineHeight = 18.5.sp,
                                color = fg.copy(alpha = 0.44f),
                                textAlign = textAlign,
                            )
                        }
                    }
                }
            }
        }
    }
}
