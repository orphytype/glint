package io.github.orphytype.glint.ui.screens.home

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.interaction.collectIsDraggedAsState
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
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.hazeSource
import io.github.orphytype.glint.core.DevicePerf
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.core.SessionState
import io.github.orphytype.glint.ui.components.ClickableArtistsText
import io.github.orphytype.glint.ui.components.CoverImage
import io.github.orphytype.glint.ui.components.GlintGlassIconButton
import io.github.orphytype.glint.ui.components.GlintGlassSurface
import io.github.orphytype.glint.ui.components.MorphPlayPauseIcon
import io.github.orphytype.glint.ui.components.RuneSpinner
import io.github.orphytype.glint.ui.components.wavePresetLabel
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.shaders.FlutedWaveStageBackground
import io.github.orphytype.glint.ui.theme.GlintTheme
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.model.FfiWheelItem
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.pow
import kotlin.math.roundToInt

private object HomeAudioSmoothState {
    var bass: Float = 0.36f
    var mids: Float = 0.42f
    var highs: Float = 0.35f
    var energy: Float = 0.38f
}

@Composable
fun HomeScreen(
    controller: GlintController,
    isActiveOnScreen: Boolean = true,
    onOpenSettings: () -> Unit,
    onOpenWaveSheet: () -> Unit,
    onOpenNowPlaying: () -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenAlbum: (String) -> Unit = {},
    onOpenPlaylist: (Long, Long) -> Unit = { _, _ -> },
    onOpenLibrary: () -> Unit = {},
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val session by controller.session.collectAsState()
    val playback by controller.playback.collectAsState()
    val queue by controller.queue.collectAsState()
    val wheelItems by controller.wheelItems.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val settings by controller.settings.collectAsState()
    val paletteMap by controller.paletteMap.collectAsState()

    val account = (session as? SessionState.LoggedIn)?.account
    val frost = if (settings.winterFx) 0.85f else 0f
    val stageHaze = remember { HazeState() }

    val currentTrack = playback.current
    val currentIndex = (playback.queueIndex?.toInt() ?: 0).coerceIn(0, (queue.size - 1).coerceAtLeast(0))

    var audioBass by remember { mutableFloatStateOf(HomeAudioSmoothState.bass) }
    var audioMids by remember { mutableFloatStateOf(HomeAudioSmoothState.mids) }
    var audioHighs by remember { mutableFloatStateOf(HomeAudioSmoothState.highs) }
    var audioEnergy by remember { mutableFloatStateOf(HomeAudioSmoothState.energy) }
    LaunchedEffect(playback.playing, settings.reduceMotion, isActiveOnScreen) {
        if (!isActiveOnScreen || settings.reduceMotion) {

            return@LaunchedEffect
        }
        val pollMs = DevicePerf.audioSignalPollMs
        while (true) {
            if (playback.playing) {
                val sig = controller.audioSignal()
                audioBass = audioBass * 0.62f + (0.28f + sig.kick * 0.72f) * 0.38f
                audioMids = audioMids * 0.65f + (0.30f + sig.level * 0.65f) * 0.35f
                audioHighs = audioHighs * 0.65f + (0.25f + sig.energy * 0.70f) * 0.35f
                audioEnergy = audioEnergy * 0.68f + (0.28f + sig.energy * 0.72f) * 0.32f
            } else {

                audioBass = audioBass * 0.85f + 0.36f * 0.15f
                audioMids = audioMids * 0.85f + 0.42f * 0.15f
                audioHighs = audioHighs * 0.85f + 0.35f * 0.15f
                audioEnergy = audioEnergy * 0.85f + 0.38f * 0.15f
            }
            HomeAudioSmoothState.bass = audioBass
            HomeAudioSmoothState.mids = audioMids
            HomeAudioSmoothState.highs = audioHighs
            HomeAudioSmoothState.energy = audioEnergy
            delay(pollMs)
        }
    }

    val pagerCount = queue.size.coerceAtLeast(1)
    val pagerState = rememberPagerState(
        initialPage = currentIndex,
        pageCount = { pagerCount },
    )
    val isUserDragging by pagerState.interactionSource.collectIsDraggedAsState()
    var userSwipeActive by remember { mutableStateOf(false) }
    var wasActiveOnScreen by remember { mutableStateOf(isActiveOnScreen) }
    val latestIndex by rememberUpdatedState(currentIndex)
    val latestQueue by rememberUpdatedState(queue)
    val latestIsUserDragging by rememberUpdatedState(isUserDragging)

    LaunchedEffect(isUserDragging) {
        if (isUserDragging) {
            userSwipeActive = true
        }
    }
    LaunchedEffect(currentTrack?.id, currentIndex, pagerCount, isActiveOnScreen) {
        if (!isActiveOnScreen) {
            wasActiveOnScreen = false
            return@LaunchedEffect
        }
        val justBecameActive = !wasActiveOnScreen
        wasActiveOnScreen = true
        if (latestIsUserDragging) return@LaunchedEffect
        val target = currentIndex.coerceIn(0, (pagerCount - 1).coerceAtLeast(0))
        val pageMismatch = pagerState.currentPage != target
        val offsetStuck = abs(pagerState.currentPageOffsetFraction) > 0.002f
        if (pageMismatch || offsetStuck) {
            if (!justBecameActive && abs(pagerState.currentPage - target) == 1 && !offsetStuck) {
                pagerState.animateScrollToPage(target)
                if (abs(pagerState.currentPageOffsetFraction) > 0.001f) {
                    pagerState.scrollToPage(target, 0f)
                }
            } else {
                pagerState.scrollToPage(target, 0f)
            }
        }
    }
    LaunchedEffect(pagerState, isActiveOnScreen) {
        if (!isActiveOnScreen) return@LaunchedEffect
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
                    if (q.isNotEmpty() && settled != latestIndex && settled in q.indices) {
                        Haptics.medium()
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

    val pageOffset = if (currentTrack != null) pagerState.currentPageOffsetFraction else 0f
    val baseTrack = queue.getOrNull(pagerState.currentPage) ?: currentTrack
    val targetIdx = (pagerState.currentPage + if (pageOffset >= 0f) 1 else -1).coerceIn(0, (queue.size - 1).coerceAtLeast(0))
    val targetTrack = queue.getOrNull(targetIdx) ?: baseTrack
    val palA = remember(baseTrack?.coverUrl, paletteMap) { controller.paletteFor(baseTrack?.coverUrl) }
    val palB = remember(targetTrack?.coverUrl, paletteMap) { controller.paletteFor(targetTrack?.coverUrl) }

    val yellowInk = if (colors.isLight) Color(0xFF9E6300) else Color(0xFFFFDC4E)
    val closeInk = if (colors.isLight) Color.White else Color(0xFF141414)
    val activeWaveKey = remember(playback.isWave, playback.wavePreset, settings.wave) {
        if (playback.isWave && playback.wavePreset.isNotBlank()) playback.wavePreset else settings.wave
    }
    val waveDisplay = playback.isWave || currentTrack == null
    val isCustomWave = waveDisplay && activeWaveKey.isNotBlank() && activeWaveKey != "onyourwave" && activeWaveKey != "user:onyourwave"
    val waveTarget = remember(isCustomWave, activeWaveKey, queue, currentTrack?.id, likedTracks) {
        if (isCustomWave) controller.waveSourceTarget(activeWaveKey) else null
    }
    val pillLabel = remember(waveDisplay, activeWaveKey, playback.sourceTitle, wheelItems, strings.isEn, currentTrack?.albumTitle) {
        if (waveDisplay) {
            when (activeWaveKey) {
                "", "onyourwave", "user:onyourwave", "collection", "user:collection" -> wavePresetLabel(activeWaveKey, strings.isEn)
                else -> wheelItems.firstOrNull { it.key == activeWaveKey }?.name
                    ?: playback.sourceTitle.takeIf { it.isNotBlank() && !it.contains(':') }
                    ?: wavePresetLabel(activeWaveKey, strings.isEn)
            }
        } else {
            playback.sourceTitle.takeIf { it.isNotBlank() && !it.contains(':') }
                ?: currentTrack?.albumTitle?.takeIf { it.isNotBlank() }
                ?: strings.nowPlaying
        }
    }

    Box(modifier = Modifier.fillMaxSize()) {

        FlutedWaveStageBackground(
            hasCover = currentTrack != null,
            colorA = palA.mid,
            colorB = palA.accent,
            colorC = palA.hi,
            deepA = palA.deep,
            nextA = palB.mid,
            nextB = palB.accent,
            nextC = palB.hi,
            deepB = palB.deep,
            morphProgress = pageOffset,
            bass = audioBass,
            mids = audioMids,
            highs = audioHighs,
            energy = audioEnergy,
            active = if (playback.playing) 1f else 0.72f,
            presetHue = 216f,
            isLight = colors.isLight,
            animate = isActiveOnScreen && !settings.reduceMotion,
            modifier = Modifier
                .fillMaxSize()
                .hazeSource(stageHaze),
        )

        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .navigationBarsPadding()
                .padding(bottom = 58.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(52.dp)
                    .padding(horizontal = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                GlintGlassSurface(
                    hazeState = stageHaze,
                    shape = CircleShape,
                    cornerRadius = 19.dp,
                    frostStrength = frost,
                    seed = 101f,
                    modifier = Modifier
                        .size(38.dp)
                        .clickable {
                            Haptics.light()
                            onOpenSettings()
                        },
                ) {
                    CoverImage(
                        url = account?.avatarUrl,
                        contentDescription = account?.displayName,
                        shape = CircleShape,
                        decodePx = 128,
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(2.dp),
                    )
                }

                Box(
                    modifier = Modifier.weight(1f),
                    contentAlignment = Alignment.Center,
                ) {
                    GlintGlassSurface(
                        hazeState = stageHaze,
                        shape = CircleShape,
                        cornerRadius = 19.dp,
                        frostStrength = frost,
                        seed = 102f,
                        modifier = Modifier.height(38.dp),
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxHeight()
                                .padding(end = if (isCustomWave) 9.dp else 0.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxHeight()
                                    .weight(1f, fill = false)
                                    .clip(CircleShape)
                                    .clickable {
                                        Haptics.light()
                                        when (val target = waveTarget) {
                                            is GlintController.WaveSourceTarget.Artist -> onOpenArtist(target.id)
                                            is GlintController.WaveSourceTarget.Album -> onOpenAlbum(target.id)
                                            is GlintController.WaveSourceTarget.Playlist -> onOpenPlaylist(target.uid, target.kind)
                                            GlintController.WaveSourceTarget.Library -> onOpenLibrary()
                                            null -> onOpenWaveSheet()
                                        }
                                    }
                                    .padding(start = 13.dp, end = if (isCustomWave) 7.dp else 13.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(7.dp),
                            ) {
                                if (!isCustomWave) {
                                    Icon(
                                        imageVector = if (waveDisplay) GlintIcons.Wave else GlintIcons.Disc,
                                        contentDescription = null,
                                        tint = colors.text.copy(alpha = 0.86f),
                                        modifier = Modifier.size(14.dp),
                                    )
                                }
                                Text(
                                    text = pillLabel,
                                    fontSize = 13.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = colors.text.copy(alpha = 0.94f),
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(1f, fill = false),
                                )
                            }
                            if (isCustomWave) {
                                Box(
                                    modifier = Modifier
                                        .size(18.dp)
                                        .clip(CircleShape)
                                        .background(colors.text.copy(alpha = 0.18f))
                                        .clickable {
                                            Haptics.light()
                                            controller.updateSettings { it.copy(wave = "onyourwave") }
                                            controller.startWave("onyourwave", emptyList(), strings.myWave)
                                        },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Icon(
                                        imageVector = GlintIcons.Close,
                                        contentDescription = strings.waveReset,
                                        tint = colors.text.copy(alpha = 0.92f),
                                        modifier = Modifier.size(10.5.dp),
                                    )
                                }
                            }
                        }
                    }
                }

                GlintGlassIconButton(
                    icon = GlintIcons.Settings,
                    contentDescription = strings.navSettings,
                    onClick = onOpenSettings,
                    hazeState = stageHaze,
                    size = 38.dp,
                    iconSize = 18.dp,
                    frostStrength = frost,
                    seed = 103f,
                )
            }

            Box(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth(),
                contentAlignment = Alignment.Center,
            ) {
                if (currentTrack != null && queue.isNotEmpty()) {
                    BoxWithConstraints(modifier = Modifier.fillMaxWidth()) {
                        val density = LocalDensity.current
                        val pageW = maxWidth
                        val slotW = (pageW - 48.dp).coerceIn(240.dp, 356.dp)
                        val coverBase = (pageW * 0.50f).coerceIn(164.dp, 214.dp)
                        val coverMult = when (settings.homeCoverSize) {
                            0 -> 0.72f
                            2 -> 1.08f
                            else -> 0.88f
                        }
                        val coverSide = (coverBase * coverMult).coerceIn(118.dp, 214.dp)
                        val coverR = (coverSide * 0.13f).coerceIn(16.dp, 24.dp)
                        val peekStep = (pageW * 0.5f + coverSide * 0.5f - 22.dp).coerceAtLeast(coverSide + 24.dp)
                        val coverInwardPx = with(density) { (pageW - peekStep).coerceAtLeast(0.dp).toPx() }
                        val baseSp = (pageW.value * 0.082f).coerceIn(28f, 35f)

                        HorizontalPager(
                            state = pagerState,
                            beyondViewportPageCount = 1,
                            modifier = Modifier.fillMaxWidth(),
                        ) { page ->
                            val track = queue.getOrNull(page) ?: currentTrack
                            val isCur = page == pagerState.currentPage
                            val signedRel = (page - pagerState.currentPage) - pagerState.currentPageOffsetFraction
                            val u = signedRel.coerceIn(-1f, 1f)
                            val dist = abs(u)
                            val slideAlpha = (1f - 0.78f * dist).coerceIn(0.22f, 1f)
                            val ctlAlpha = (1f - dist * 1.35f).coerceIn(0f, 1f)

                            Box(
                                modifier = Modifier.fillMaxWidth(),
                                contentAlignment = Alignment.Center,
                            ) {
                                Column(
                                    modifier = Modifier.width(slotW),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                ) {
                                    val artistName = track.artistsLine
                                    val fontSp = when {
                                        artistName.length > 28 -> (baseSp * 0.68f).coerceAtLeast(19f).sp
                                        artistName.length > 17 -> (baseSp * 0.82f).coerceAtLeast(22f).sp
                                        else -> baseSp.sp
                                    }
                                    Box(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .height(72.dp)
                                            .graphicsLayer { alpha = slideAlpha }
                                            .clip(RoundedCornerShape(12.dp)),
                                        contentAlignment = Alignment.BottomCenter,
                                    ) {
                                        ClickableArtistsText(
                                            names = track.artistNames,
                                            ids = track.artistIds,
                                            fallbackText = artistName,
                                            color = colors.text,
                                            style = TextStyle(
                                                fontSize = fontSp,
                                                fontWeight = FontWeight.ExtraBold,
                                                letterSpacing = (-0.6).sp,
                                                lineHeight = (fontSp.value + 5f).sp,
                                            ),
                                            onOpenArtist = if (isCur) onOpenArtist else null,
                                            textAlign = TextAlign.Center,
                                            maxLines = 2,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }

                                    Spacer(Modifier.height(16.dp))

                                    Box(
                                        modifier = Modifier
                                            .size(coverSide)
                                            .graphicsLayer {
                                                translationX = -u * coverInwardPx
                                            }
                                            .shadow(
                                                elevation = if (isCur) 18.dp else 4.dp,
                                                shape = RoundedCornerShape(coverR),
                                                ambientColor = Color.Black.copy(alpha = 0.52f),
                                                spotColor = Color.Black.copy(alpha = 0.52f),
                                            )
                                            .clip(RoundedCornerShape(coverR))
                                            .clickable(enabled = isCur) {
                                                Haptics.light()
                                                onOpenNowPlaying()
                                            },
                                    ) {
                                        CoverImage(
                                            url = track.coverUrl,
                                            contentDescription = track.fullTitle,
                                            shape = RoundedCornerShape(coverR),
                                            decodePx = 420,
                                            modifier = Modifier.fillMaxSize(),
                                        )
                                        if (slideAlpha < 0.99f) {
                                            val dimColor = if (colors.isLight) Color(0xFFF7F7F5) else Color(0xFF050505)
                                            Box(
                                                modifier = Modifier
                                                    .fillMaxSize()
                                                    .background(dimColor.copy(alpha = (1f - slideAlpha) * 0.72f)),
                                            )
                                        }
                                    }

                                    Spacer(Modifier.height(18.dp))

                                    HomeTriadControls(
                                        track = track,
                                        isCur = isCur,
                                        playing = isCur && playback.playing,
                                        loading = isCur && playback.loading,
                                        positionFlow = controller.positionMs,
                                        durationMs = if (isCur) playback.durationMs.toLong() else 0L,
                                        liked = likedTracks.contains(track.id),
                                        hazeState = stageHaze,
                                        frost = frost,
                                        ctlAlpha = ctlAlpha,
                                        onTogglePlay = { controller.togglePlay() },
                                        onSeekMs = { controller.seekMs(it) },
                                        onOpenNowPlaying = onOpenNowPlaying,
                                        onToggleLike = { controller.toggleLikeTrack(track) },
                                    )
                                }
                            }
                        }
                    }
                } else {

                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(20.dp))
                            .clickable {
                                Haptics.medium()
                                controller.startWave(settings.wave, emptyList(), strings.myWave)
                            }
                            .padding(start = 12.dp, end = 20.dp, top = 10.dp, bottom = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        MorphPlayPauseIcon(
                            playing = false,
                            loading = playback.loading,
                            tint = colors.text,
                            modifier = Modifier.size(36.dp),
                        )
                        Text(
                            text = strings.myWave,
                            fontSize = 32.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = (-0.7).sp,
                            color = colors.text,
                        )
                    }
                }
            }

            WaveArcCarousel(
                items = wheelItems,
                activeKey = activeWaveKey,
                accentYellow = yellowInk,
                onSelect = { item ->
                    controller.updateSettings { it.copy(wave = item.key) }
                    controller.startWave(item.key, item.seeds, item.name)
                },
            )
        }
    }
}

@Composable
private fun HomeTriadControls(
    track: FfiTrack,
    isCur: Boolean,
    playing: Boolean,
    loading: Boolean,
    positionFlow: StateFlow<Long>,
    durationMs: Long,
    liked: Boolean,
    hazeState: HazeState,
    frost: Float,
    ctlAlpha: Float,
    onTogglePlay: () -> Unit,
    onSeekMs: (Long) -> Unit,
    onOpenNowPlaying: () -> Unit,
    onToggleLike: () -> Unit,
) {
    val colors = GlintTheme.colors
    var scrubbing by remember { mutableStateOf(false) }
    var scrubFrac by remember { mutableFloatStateOf(0f) }
    var pillWidthPx by remember { mutableIntStateOf(1) }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .graphicsLayer { alpha = ctlAlpha },
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        GlintGlassSurface(
            hazeState = hazeState,
            shape = CircleShape,
            cornerRadius = 23.dp,
            frostStrength = frost,
            seed = 111f,
            modifier = Modifier
                .size(46.dp)
                .clickable(enabled = isCur) { onTogglePlay() },
        ) {
            MorphPlayPauseIcon(
                playing = playing,
                loading = loading,
                tint = colors.text,
                modifier = Modifier
                    .size(20.dp)
                    .align(Alignment.Center),
            )
        }

        GlintGlassSurface(
            hazeState = hazeState,
            shape = CircleShape,
            cornerRadius = 23.dp,
            frostStrength = frost,
            seed = 112f,
            modifier = Modifier
                .weight(1f)
                .height(46.dp)
                .onSizeChanged { pillWidthPx = it.width.coerceAtLeast(1) }
                .clickable(enabled = isCur) {
                    Haptics.light()
                    onOpenNowPlaying()
                }
                .pointerInput(isCur, durationMs) {
                    if (!isCur || durationMs <= 0L) return@pointerInput
                    detectHorizontalDragGestures(
                        onDragStart = { offset ->
                            scrubbing = true
                            scrubFrac = (offset.x / pillWidthPx.toFloat()).coerceIn(0f, 1f)
                            Haptics.tick()
                        },
                        onDragEnd = {
                            if (scrubbing) {
                                onSeekMs((scrubFrac * durationMs).toLong())
                                Haptics.tick()
                            }
                            scrubbing = false
                        },
                        onDragCancel = { scrubbing = false },
                        onHorizontalDrag = { change, _ ->
                            change.consume()
                            scrubFrac = (change.position.x / pillWidthPx.toFloat()).coerceIn(0f, 1f)
                        },
                    )
                },
        ) {

            if (isCur) {
                HomePillProgressWall(
                    positionFlow = positionFlow,
                    durationMs = durationMs,
                    scrubbing = scrubbing,
                    scrubFrac = scrubFrac,
                    isLight = colors.isLight,
                )
            }
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.Center,
            ) {
                Text(
                    text = track.fullTitle,
                    fontSize = 14.5.sp,
                    fontWeight = FontWeight.Medium,
                    color = colors.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                if (track.explicit) {
                    Spacer(Modifier.width(6.dp))
                    Box(
                        modifier = Modifier
                            .background(colors.chipFill, RoundedCornerShape(4.dp))
                            .padding(horizontal = 4.dp, vertical = 1.dp),
                    ) {
                        Text("E", fontSize = 9.5.sp, fontWeight = FontWeight.Bold, color = colors.text2)
                    }
                }
            }
        }

        GlintGlassSurface(
            hazeState = hazeState,
            shape = CircleShape,
            cornerRadius = 23.dp,
            frostStrength = frost,
            seed = 113f,
            modifier = Modifier
                .size(46.dp)
                .clickable(enabled = isCur) { onToggleLike() },
        ) {
            Icon(
                imageVector = if (liked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                contentDescription = null,
                tint = if (liked) colors.likeRed else colors.text.copy(alpha = 0.90f),
                modifier = Modifier
                    .size(19.dp)
                    .align(Alignment.Center),
            )
        }
    }
}

@Composable
private fun HomePillProgressWall(
    positionFlow: StateFlow<Long>,
    durationMs: Long,
    scrubbing: Boolean,
    scrubFrac: Float,
    isLight: Boolean,
) {
    val posMs by positionFlow.collectAsState()
    val progress = when {
        scrubbing -> scrubFrac
        durationMs > 0L -> (posMs.toFloat() / durationMs.toFloat()).coerceIn(0f, 1f)
        else -> 0f
    }
    if (progress > 0.002f) {
        Box(
            modifier = Modifier
                .fillMaxHeight()
                .fillMaxWidth(progress)
                .background(if (isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.12f)),
        )
    }
}

@Composable
private fun WaveArcCarousel(
    items: List<FfiWheelItem>,
    activeKey: String,
    accentYellow: Color,
    onSelect: (FfiWheelItem) -> Unit,
) {
    val colors = GlintTheme.colors
    val density = LocalDensity.current
    val scope = rememberCoroutineScope()
    val arcPos = remember { Animatable(0f) }

    LaunchedEffect(items, activeKey) {
        if (items.isEmpty()) return@LaunchedEffect
        val idx = items.indexOfFirst { it.key == activeKey }
        if (idx >= 0 && abs(arcPos.value) < 0.001f) {
            arcPos.snapTo(idx.toFloat())
        }
    }

    BoxWithConstraints(
        modifier = Modifier
            .fillMaxWidth()
            .height(180.dp)
            .graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)
            .drawWithContent {
                drawContent()
                val fadeFrac = (26.dp.toPx() / size.width.coerceAtLeast(1f)).coerceIn(0.02f, 0.2f)
                drawRect(
                    brush = Brush.horizontalGradient(
                        0f to Color.Transparent,
                        fadeFrac to Color.Black,
                        (1f - fadeFrac) to Color.Black,
                        1f to Color.Transparent,
                    ),
                    blendMode = BlendMode.DstIn,
                )
            },
    ) {
        val pageWDp = maxWidth.value.coerceAtLeast(320f)
        val itemWDp = (pageWDp * 0.31f).coerceIn(112f, 132f)
        val pitchDp = itemWDp + 4f
        val pitchPx = with(density) { pitchDp.dp.toPx() }
        val centerXDp = pageWDp * 0.5f
        val halfWDp = (pageWDp * 0.5f).coerceAtLeast(150f)
        val visSpan = (pageWDp / (2f * pitchDp) + 1.35f).coerceAtLeast(2.4f)
        val baseIcDp = 52f
        val slotSizeDp = baseIcDp + 10f

        if (items.isEmpty()) {

            val boneFill = if (colors.isLight) Color.Black.copy(alpha = 0.07f) else Color.White.copy(alpha = 0.07f)
            Box(modifier = Modifier.fillMaxSize()) {
                for (offset in -2..2) {
                    val rel = offset.toFloat()
                    val nx = (rel * pitchDp) / halfWDp
                    val dyDp = (46f * nx * nx).coerceAtMost(68f)
                    val focus = (1f - abs(nx).coerceAtMost(1f)).pow(1.2f)
                    val edgeOp = (1f - (abs(rel) / visSpan).pow(2.4f)).coerceIn(0f, 1f)
                    val icS = (baseIcDp + 6f * focus).roundToInt()
                    val xDp = centerXDp + rel * pitchDp - itemWDp * 0.5f
                    Column(
                        modifier = Modifier
                            .offset {
                                IntOffset(
                                    x = with(density) { xDp.dp.roundToPx() },
                                    y = with(density) { dyDp.dp.roundToPx() },
                                )
                            }
                            .width(itemWDp.dp)
                            .graphicsLayer { alpha = edgeOp * 0.75f },
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Box(Modifier.size(icS.dp).clip(CircleShape).background(boneFill))
                        Box(Modifier.width(88.dp).height(12.dp).clip(RoundedCornerShape(6.dp)).background(boneFill))
                        Box(Modifier.width(62.dp).height(10.dp).clip(RoundedCornerShape(5.dp)).background(boneFill))
                    }
                }
            }
            return@BoxWithConstraints
        }

        Box(
            modifier = Modifier
                .fillMaxSize()
                .pointerInput(pitchPx, items.size) {
                    val tracker = VelocityTracker()
                    detectHorizontalDragGestures(
                        onDragStart = {
                            tracker.resetTracking()
                            scope.launch { arcPos.stop() }
                        },
                        onDragEnd = {
                            val vx = tracker.calculateVelocity().x
                            val projected = arcPos.value - (vx * 0.14f) / pitchPx
                            val target = projected.roundToInt().toFloat()
                            scope.launch {
                                arcPos.animateTo(
                                    targetValue = target,
                                    animationSpec = spring(dampingRatio = 0.84f, stiffness = Spring.StiffnessMediumLow),
                                )
                            }
                        },
                        onDragCancel = {
                            scope.launch {
                                arcPos.animateTo(
                                    targetValue = arcPos.value.roundToInt().toFloat(),
                                    animationSpec = spring(dampingRatio = 0.84f, stiffness = Spring.StiffnessMediumLow),
                                )
                            }
                        },
                        onHorizontalDrag = { change, dragAmount ->
                            change.consume()
                            tracker.addPosition(change.uptimeMillis, change.position)
                            scope.launch {
                                arcPos.snapTo(arcPos.value - dragAmount / pitchPx)
                            }
                        },
                    )
                },
        ) {
            val pos = arcPos.value
            val n = items.size
            val baseSlot = pos.roundToInt()
            val half = ceil(visSpan).toInt()

            for (offset in -half..half) {
                val slot = baseSlot + offset
                val rel = slot.toFloat() - pos
                if (abs(rel) > visSpan) continue

                val idx = ((slot % n) + n) % n
                val w = items[idx]
                val nx = (rel * pitchDp) / halfWDp
                val dyDp = (54f * nx * nx).coerceAtMost(78f)
                val focus = (1f - abs(nx).coerceAtMost(1f)).pow(1.30f)
                val edgeOp = (1f - (abs(rel) / visSpan).pow(2.2f)).coerceIn(0f, 1f)
                val icSizeDp = baseIcDp + 10f * focus
                val xDp = centerXDp + rel * pitchDp - itemWDp * 0.5f

                val itemAlpha = (edgeOp * (0.55f + 0.45f * focus)).coerceIn(0f, 1f)
                val isShake = w.controlAccent || w.name.contains("Встряхнуть")
                val tint = if (isShake) {
                    accentYellow
                } else {
                    w.color?.let { Color(it.r, it.g, it.b, 1f) } ?: accentYellow
                }
                val dLow = w.description.lowercase()
                val showDesc = !isShake && w.description.isNotBlank() && (dLow.contains("артист") || dLow.contains("artist"))

                Column(
                    modifier = Modifier
                        .offset {
                            IntOffset(
                                x = with(density) { xDp.dp.roundToPx() },
                                y = with(density) { dyDp.dp.roundToPx() },
                            )
                        }
                        .width(itemWDp.dp)
                        .graphicsLayer { alpha = itemAlpha }
                        .clip(RoundedCornerShape(16.dp))
                        .clickable {
                            Haptics.medium()
                            scope.launch {
                                arcPos.animateTo(
                                    slot.toFloat(),
                                    spring(dampingRatio = 0.84f, stiffness = Spring.StiffnessMediumLow),
                                )
                            }
                            onSelect(w)
                        }
                        .padding(horizontal = 4.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Box(
                        modifier = Modifier.size(slotSizeDp.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (!w.coverUrl.isNullOrBlank()) {
                            CoverImage(
                                url = w.coverUrl,
                                contentDescription = w.name,
                                shape = if (w.round) CircleShape else RoundedCornerShape(14.dp),
                                decodePx = 160,
                                backgroundColor = if (w.round) colors.surface3 else Color.Transparent,
                                modifier = Modifier.size(icSizeDp.dp),
                            )
                        } else {
                            Box(
                                modifier = Modifier.size(icSizeDp.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(
                                    imageVector = GlintIcons.Wave,
                                    contentDescription = null,
                                    tint = tint,
                                    modifier = Modifier.size((icSizeDp * 0.74f).dp),
                                )
                            }
                        }
                    }

                    Spacer(Modifier.height(6.dp))

                    if (showDesc) {
                        Text(
                            text = w.description,
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.Medium,
                            lineHeight = 14.5.sp,
                            color = colors.text.copy(alpha = 0.66f),
                            textAlign = TextAlign.Center,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }

                    Text(
                        text = w.name,
                        fontSize = 14.sp,
                        fontWeight = FontWeight.SemiBold,
                        lineHeight = 17.sp,
                        color = if (isShake) accentYellow else colors.text.copy(alpha = 0.86f + 0.14f * focus),
                        textAlign = TextAlign.Center,
                        maxLines = 3,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}
