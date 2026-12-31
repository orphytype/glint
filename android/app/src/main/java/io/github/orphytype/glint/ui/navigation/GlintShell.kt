package io.github.orphytype.glint.ui.navigation

import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.StateFlow
import androidx.navigation3.runtime.entryProvider
import androidx.navigation3.ui.NavDisplay
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.hazeSource
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.core.SessionState
import io.github.orphytype.glint.core.ToastKind
import io.github.orphytype.glint.core.ToastMessage
import io.github.orphytype.glint.ui.components.AddToPlaylistBottomSheet
import io.github.orphytype.glint.ui.components.CoverImage
import io.github.orphytype.glint.ui.components.DownloadProgressRing
import io.github.orphytype.glint.ui.components.DownloadQualityBottomSheet
import io.github.orphytype.glint.ui.components.FpsOverlay
import io.github.orphytype.glint.ui.components.GlintGlassSurface
import io.github.orphytype.glint.ui.components.GlintInputModal
import io.github.orphytype.glint.ui.components.MiniPlayerCarousel
import io.github.orphytype.glint.ui.components.MorphPlayPauseIcon
import io.github.orphytype.glint.ui.components.QualityBottomSheet
import io.github.orphytype.glint.ui.components.TrackActionsBottomSheet
import io.github.orphytype.glint.ui.components.WaveBottomSheet
import io.github.orphytype.glint.ui.components.wavePresetLabel
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.screens.detail.AlbumDetailScreen
import io.github.orphytype.glint.ui.screens.detail.ArtistDetailScreen
import io.github.orphytype.glint.ui.screens.detail.ImageLightboxOverlay
import io.github.orphytype.glint.ui.screens.detail.MixCollectionScreen
import io.github.orphytype.glint.ui.screens.detail.PlaylistDetailScreen
import io.github.orphytype.glint.ui.screens.downloads.DownloadsScreen
import io.github.orphytype.glint.ui.screens.explore.ExploreScreen
import io.github.orphytype.glint.ui.screens.home.HomeScreen
import io.github.orphytype.glint.ui.screens.library.LibraryScreen
import io.github.orphytype.glint.ui.screens.login.LoginScreen
import io.github.orphytype.glint.ui.screens.player.NowPlayingScreen
import io.github.orphytype.glint.ui.screens.search.SearchScreen
import io.github.orphytype.glint.ui.screens.settings.SettingsScreen
import io.github.orphytype.glint.ui.screens.splash.LaunchSplashOverlay
import io.github.orphytype.glint.ui.shaders.WinterSnowOverlay
import io.github.orphytype.glint.ui.theme.GlintTheme
import kotlinx.coroutines.launch
import io.github.orphytype.glint.model.FfiDownloadStatus
import io.github.orphytype.glint.model.FfiPlaylist
import io.github.orphytype.glint.model.FfiTrack
import kotlin.math.abs
import kotlin.math.roundToInt

sealed interface GlintRoute {
    data object Home : GlintRoute
    data object Explore : GlintRoute
    data object Search : GlintRoute
    data object Library : GlintRoute
    data object Settings : GlintRoute
    data object Downloads : GlintRoute
    data class Album(val id: String) : GlintRoute
    data class Artist(val id: String) : GlintRoute
    data class Playlist(val uid: Long, val kind: Long) : GlintRoute
    data class MixCollection(val target: String, val title: String) : GlintRoute
}

@Composable
fun GlintShell(controller: GlintController) {
    val colors = GlintTheme.colors
    val session by controller.session.collectAsState()
    val settings by controller.settings.collectAsState()

    var splashActive by remember { mutableStateOf(true) }

    Box(modifier = Modifier.fillMaxSize().background(colors.bg)) {
        when (val s = session) {
            is SessionState.Checking -> {

            }
            is SessionState.LoggedOut -> {
                LoginScreen(
                    checking = false,
                    errorMessage = s.error,
                    onLoginWithToken = { controller.loginWithToken(it) },
                    onToggleLang = {
                        val next = if (settings.lang.equals("en", ignoreCase = true)) "ru" else "en"
                        controller.updateSettings { it.copy(lang = next) }
                    },
                )
            }
            is SessionState.LoggedIn -> {
                GlintMainShellContent(
                    controller = controller,
                    session = s,
                )
            }
        }

        if (splashActive || session is SessionState.Checking) {
            LaunchSplashOverlay(
                ready = session !is SessionState.Checking,
                winterFx = settings.winterFx,
                reduceMotion = settings.reduceMotion,
                onFinished = { splashActive = false },
            )
        }

        FpsOverlay(
            enabled = settings.showFps,
            modifier = Modifier
                .align(Alignment.TopEnd)
                .statusBarsPadding()
                .padding(top = 56.dp, end = 12.dp),
        )
    }
}

@Composable
private fun GlintMainShellContent(
    controller: GlintController,
    session: SessionState.LoggedIn,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val context = LocalContext.current
    val scope = rememberCoroutineScope()

    val playback by controller.playback.collectAsState()
    val queue by controller.queue.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val dislikedTracks by controller.dislikedTracks.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val playlistTrackIds by controller.playlistTrackIds.collectAsState()
    val ownPlaylistsState by controller.ownPlaylistsList.collectAsState()
    val settings by controller.settings.collectAsState()
    val deepLink by controller.pendingDeepLink.collectAsState()
    val pendingDownloadTracks by controller.pendingDownloadPrompt.collectAsState()
    val pendingSettingsUpdates by controller.openSettingsToUpdates.collectAsState()

    val backStack = remember { mutableStateListOf<GlintRoute>(GlintRoute.Home) }
    val hazeState = remember { HazeState() }

    var nowPlayingOpen by remember { mutableStateOf(false) }
    var nowPlayingDragging by remember { mutableStateOf(false) }
    var liveNpDrag by remember { mutableFloatStateOf(Float.NaN) }
    val nowPlayingProgress = remember { Animatable(0f) }
    var trackMenuTarget by remember { mutableStateOf<FfiTrack?>(null) }
    var trackMenuQueueIndex by remember { mutableIntStateOf(-1) }
    var waveSheetOpen by remember { mutableStateOf(false) }
    var qualitySheetOpen by remember { mutableStateOf(false) }
    var playlistPickerTrack by remember { mutableStateOf<FfiTrack?>(null) }
    var userPlaylists by remember { mutableStateOf<List<FfiPlaylist>>(emptyList()) }
    var playlistMembershipLoading by remember { mutableStateOf(false) }
    var playlistBusyKinds by remember { mutableStateOf<Set<Long>>(emptySet()) }
    var showCreatePlaylistModal by remember { mutableStateOf(false) }
    var newPlaylistTitle by remember { mutableStateOf("") }
    var lightboxUrl by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(trackMenuTarget?.id) {
        if (trackMenuTarget != null) {
            val cached = ownPlaylistsState
            if (cached.isNotEmpty() && userPlaylists.isEmpty()) {
                userPlaylists = cached
            }
            playlistMembershipLoading = true
            val fetched = runCatching { controller.fetchUserPlaylists() }.getOrDefault(cached)
            userPlaylists = fetched
            runCatching { controller.refreshPlaylistMembership(fetched) }
            playlistMembershipLoading = false
        }
    }

    var navDir by remember { mutableStateOf(0) }

    fun openNowPlaying(initialVelocityProgress: Float = 0f) {
        if (playback.current == null) return
        val start = if (!liveNpDrag.isNaN()) liveNpDrag else nowPlayingProgress.value
        liveNpDrag = Float.NaN
        nowPlayingOpen = true
        nowPlayingDragging = false
        scope.launch {
            nowPlayingProgress.snapTo(start)
            if (settings.reduceMotion) {
                nowPlayingProgress.snapTo(1f)
            } else {
                nowPlayingProgress.animateTo(
                    targetValue = 1f,
                    initialVelocity = initialVelocityProgress,
                    animationSpec = spring(dampingRatio = 0.88f, stiffness = Spring.StiffnessMediumLow),
                )
            }
        }
    }

    fun closeNowPlaying(initialVelocityProgress: Float = 0f) {
        val start = if (!liveNpDrag.isNaN()) liveNpDrag else nowPlayingProgress.value
        liveNpDrag = Float.NaN
        nowPlayingOpen = false
        nowPlayingDragging = false
        scope.launch {
            nowPlayingProgress.snapTo(start)
            if (settings.reduceMotion) {
                nowPlayingProgress.snapTo(0f)
            } else {
                nowPlayingProgress.animateTo(
                    targetValue = 0f,
                    initialVelocity = initialVelocityProgress,
                    animationSpec = spring(dampingRatio = 0.92f, stiffness = Spring.StiffnessMedium),
                )
            }
        }
    }

    LaunchedEffect(playback.current == null) {
        if (playback.current == null) {
            liveNpDrag = Float.NaN
            nowPlayingOpen = false
            nowPlayingDragging = false
            nowPlayingProgress.snapTo(0f)
        }
    }

    fun navigate(route: GlintRoute) {
        if (backStack.lastOrNull() != route) {
            navDir = 1
            backStack.add(route)
        }
    }

    fun switchTab(tab: GlintRoute) {
        Haptics.tick()
        closeNowPlaying()
        navDir = 0
        backStack.clear()
        backStack.add(tab)
    }

    fun popBack() {
        if (backStack.size > 1) {
            navDir = -1
            backStack.removeAt(backStack.lastIndex)
        }
    }

    fun shareTrack(track: FfiTrack) {
        Haptics.light()
        val albumPart = track.albumId?.takeIf { it.isNotBlank() }?.let { "/album/$it" }.orEmpty()
        val url = "https://music.yandex.ru$albumPart/track/${track.id}"
        val intent = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_TEXT, "${track.artistsLine} — ${track.fullTitle}\n$url")
        }
        runCatching { context.startActivity(Intent.createChooser(intent, strings.share)) }
    }

    LaunchedEffect(pendingSettingsUpdates) {
        if (pendingSettingsUpdates) {
            closeNowPlaying()
            if (backStack.lastOrNull() != GlintRoute.Settings) {
                navigate(GlintRoute.Settings)
            }
        }
    }

    LaunchedEffect(deepLink) {
        val url = deepLink ?: return@LaunchedEffect
        controller.consumeDeepLink()
        val albumMatch = Regex("/album/(\\d+)").find(url)
        val artistMatch = Regex("/artist/(\\d+)").find(url)
        val playlistMatch = Regex("/users/[^/]+/playlists/(\\d+)").find(url)
        when {
            artistMatch != null -> navigate(GlintRoute.Artist(artistMatch.groupValues[1]))
            albumMatch != null -> navigate(GlintRoute.Album(albumMatch.groupValues[1]))
            playlistMatch != null -> {
                val uid = session.account.uid
                val kind = playlistMatch.groupValues[1].toLongOrNull() ?: return@LaunchedEffect
                navigate(GlintRoute.Playlist(uid, kind))
            }
        }
    }

    val activeRoute = backStack.lastOrNull() ?: GlintRoute.Home
    val isStageHome = activeRoute == GlintRoute.Home
    val showBottomNav = activeRoute != GlintRoute.Settings
    val showMiniBar = showBottomNav && !isStageHome && playback.current != null
    val bottomChromeHeight = when {
        !showBottomNav -> 0.dp
        showMiniBar -> 132.dp
        else -> 64.dp
    }
    val contentBottomPadding = PaddingValues(bottom = bottomChromeHeight)
    val density = LocalDensity.current
    val frost = if (settings.winterFx) 0.85f else 0f
    val runeEase = remember { CubicBezierEasing(0.22f, 1f, 0.36f, 1f) }
    val npT = (if (!liveNpDrag.isNaN()) liveNpDrag else nowPlayingProgress.value).coerceIn(0f, 1f)
    val bgScale = if (settings.reduceMotion) 1f else 1f - 0.055f * npT
    val bgCornerDp = if (settings.reduceMotion) 0f else 20f * npT

    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bg),
    ) {
        val screenHeightPx = constraints.maxHeight.toFloat().coerceAtLeast(1f)
        val miniDragHeightPx = (screenHeightPx * 0.72f).coerceAtLeast(with(density) { 340.dp.toPx() })
        Box(
            modifier = Modifier
                .fillMaxSize()
                .graphicsLayer {
                    scaleX = bgScale
                    scaleY = bgScale
                    if (bgCornerDp > 0.5f) {
                        shape = RoundedCornerShape(bgCornerDp.dp)
                        clip = true
                    }
                }
                .hazeSource(hazeState)
                .background(colors.bg),
        ) {
            NavDisplay(
                backStack = backStack,
                onBack = {
                    navDir = -1
                    popBack()
                },
                transitionSpec = {
                    if (settings.reduceMotion) {
                        fadeIn(tween(1)) togetherWith fadeOut(tween(1))
                    } else {
                        val enterAnim = when {
                            navDir > 0 -> fadeIn(tween(190, easing = runeEase)) +
                                slideInHorizontally(spring(dampingRatio = 1f, stiffness = 580f)) {
                                    with(density) { 20.dp.roundToPx() }
                                }
                            navDir < 0 -> fadeIn(tween(190, easing = runeEase)) +
                                slideInHorizontally(spring(dampingRatio = 1f, stiffness = 580f)) {
                                    with(density) { (-16).dp.roundToPx() }
                                }
                            else -> fadeIn(tween(180, easing = runeEase)) +
                                slideInVertically(spring(dampingRatio = 1f, stiffness = 620f)) {
                                    with(density) { 6.dp.roundToPx() }
                                }
                        }
                        enterAnim togetherWith fadeOut(tween(90, easing = runeEase))
                    }
                },
                popTransitionSpec = {
                    if (settings.reduceMotion) {
                        fadeIn(tween(1)) togetherWith fadeOut(tween(1))
                    } else {
                        (fadeIn(tween(190, easing = runeEase)) +
                            slideInHorizontally(spring(dampingRatio = 1f, stiffness = 580f)) {
                                with(density) { (-16).dp.roundToPx() }
                            }) togetherWith fadeOut(tween(90, easing = runeEase))
                    }
                },
                entryProvider = entryProvider {
                    entry<GlintRoute.Home> {
                        HomeScreen(
                            controller = controller,
                            isActiveOnScreen = activeRoute == GlintRoute.Home && npT < 0.85f,
                            onOpenSettings = { navigate(GlintRoute.Settings) },
                            onOpenWaveSheet = { waveSheetOpen = true },
                            onOpenNowPlaying = { openNowPlaying() },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
                            onOpenAlbum = { navigate(GlintRoute.Album(it)) },
                            onOpenPlaylist = { u, k -> navigate(GlintRoute.Playlist(u, k)) },
                            onOpenLibrary = { switchTab(GlintRoute.Library) },
                        )
                    }
                    entry<GlintRoute.Explore> {
                        ExploreScreen(
                            controller = controller,
                            hazeState = hazeState,
                            bottomPadding = contentBottomPadding,
                            onOpenSettings = { navigate(GlintRoute.Settings) },
                            onOpenAlbum = { navigate(GlintRoute.Album(it)) },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
                            onOpenPlaylist = { u, k -> navigate(GlintRoute.Playlist(u, k)) },
                            onOpenMixCollection = { target, title -> navigate(GlintRoute.MixCollection(target, title)) },
                            onOpenTrackMenu = { trackMenuTarget = it },
                        )
                    }
                    entry<GlintRoute.Search> {
                        SearchScreen(
                            controller = controller,
                            bottomPadding = contentBottomPadding,
                            onOpenAlbum = { navigate(GlintRoute.Album(it)) },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
                            onOpenPlaylist = { u, k -> navigate(GlintRoute.Playlist(u, k)) },
                            onOpenMixCollection = { target, title -> navigate(GlintRoute.MixCollection(target, title)) },
                            onOpenTrackMenu = { trackMenuTarget = it },
                        )
                    }
                    entry<GlintRoute.Library> {
                        LibraryScreen(
                            controller = controller,
                            hazeState = hazeState,
                            bottomPadding = contentBottomPadding,
                            onOpenDownloads = { navigate(GlintRoute.Downloads) },
                            onOpenSettings = { navigate(GlintRoute.Settings) },
                            onOpenAlbum = { navigate(GlintRoute.Album(it)) },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
                            onOpenPlaylist = { u, k -> navigate(GlintRoute.Playlist(u, k)) },
                            onOpenTrackMenu = { trackMenuTarget = it },
                            onOpenLightbox = { lightboxUrl = it },
                        )
                    }
                    entry<GlintRoute.Downloads> {
                        DownloadsScreen(
                            controller = controller,
                            hazeState = hazeState,
                            bottomPadding = contentBottomPadding,
                            onBack = { popBack() },
                            onOpenAlbum = { navigate(GlintRoute.Album(it)) },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
                            onOpenTrackMenu = { trackMenuTarget = it },
                        )
                    }
                    entry<GlintRoute.Settings> {
                        SettingsScreen(
                            controller = controller,
                            hazeState = hazeState,
                            bottomPadding = contentBottomPadding,
                            scrollToUpdates = pendingSettingsUpdates,
                            onScrolledToUpdates = { controller.consumeOpenSettingsUpdates() },
                            onBack = { popBack() },
                        )
                    }
                    entry<GlintRoute.Album> { route ->
                        AlbumDetailScreen(
                            albumId = route.id,
                            controller = controller,
                            hazeState = hazeState,
                            bottomPadding = contentBottomPadding,
                            onBack = { popBack() },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
                            onOpenTrackMenu = { trackMenuTarget = it },
                            onOpenLightbox = { lightboxUrl = it },
                        )
                    }
                    entry<GlintRoute.Playlist> { route ->
                        PlaylistDetailScreen(
                            uid = route.uid,
                            kind = route.kind,
                            controller = controller,
                            hazeState = hazeState,
                            bottomPadding = contentBottomPadding,
                            onBack = { popBack() },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
                            onOpenTrackMenu = { trackMenuTarget = it },
                            onOpenLightbox = { lightboxUrl = it },
                        )
                    }
                    entry<GlintRoute.Artist> { route ->
                        ArtistDetailScreen(
                            artistId = route.id,
                            controller = controller,
                            hazeState = hazeState,
                            bottomPadding = contentBottomPadding,
                            onBack = { popBack() },
                            onOpenAlbum = { navigate(GlintRoute.Album(it)) },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
                            onOpenTrackMenu = { trackMenuTarget = it },
                            onOpenLightbox = { lightboxUrl = it },
                        )
                    }
                    entry<GlintRoute.MixCollection> { route ->
                        MixCollectionScreen(
                            target = route.target,
                            title = route.title,
                            controller = controller,
                            hazeState = hazeState,
                            bottomPadding = contentBottomPadding,
                            onBack = { popBack() },
                            onOpenAlbum = { navigate(GlintRoute.Album(it)) },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
                            onOpenPlaylist = { u, k -> navigate(GlintRoute.Playlist(u, k)) },
                            onOpenMixCollection = { target, title -> navigate(GlintRoute.MixCollection(target, title)) },
                            onOpenTrackMenu = { trackMenuTarget = it },
                        )
                    }
                },
            )
        }

        if (showBottomNav) {
            val chromeOut = ((npT / 0.55f).coerceIn(0f, 1f)).let { x -> x * x * (3f - 2f * x) }
            val chromeAlpha = (1f - chromeOut).coerceIn(0f, 1f)
            val chromeShiftY = with(density) { (44.dp.toPx()) } * chromeOut

            Column(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .fillMaxWidth()
                    .graphicsLayer {
                        alpha = chromeAlpha
                        translationY = chromeShiftY
                    }
                    .background(
                        Brush.verticalGradient(
                            0f to Color.Transparent,
                            0.42f to colors.bg.copy(alpha = if (isStageHome) 0.52f else 0.86f),
                            1f to colors.bg.copy(alpha = if (isStageHome) 0.88f else 0.98f),
                        ),
                    )
                    .navigationBarsPadding(),
            ) {
                val curTrack = playback.current
                if (showMiniBar && curTrack != null) {
                    val curIdx = playback.queueIndex?.toInt()
                    val (prevTrack, nextTrack) = remember(queue, curIdx, playback.repeat, dislikedTracks) {
                        controller.adjacentTracks(queue, curIdx, playback.repeat, dislikedTracks)
                    }

                    MiniPlayerCarousel(
                        currentTrack = curTrack,
                        prevTrack = prevTrack,
                        nextTrack = nextTrack,
                        playing = playback.playing,
                        loading = playback.loading,
                        likedTracks = likedTracks,
                        positionFlow = controller.positionMs,
                        durationMs = playback.durationMs.toLong(),
                        paletteFor = { url -> controller.paletteFor(url) },
                        hazeState = hazeState,
                        frost = frost,
                        inNowPlayingTab = false,
                        verticalDragHeightPx = miniDragHeightPx,
                        onTap = { openNowPlaying() },
                        onNext = { controller.next() },
                        onPrev = { controller.prevTrackForced() },
                        onToggleLike = { t -> controller.toggleLikeTrack(t) },
                        onTogglePlay = { controller.togglePlay() },
                        onVerticalDragStart = {
                            nowPlayingDragging = true
                            liveNpDrag = nowPlayingProgress.value
                            scope.launch { nowPlayingProgress.stop() }
                        },
                        onVerticalDragProgress = { progress ->
                            liveNpDrag = progress
                        },
                        onVerticalDragEnd = { progress, velocityYPx ->
                            val vProgress = (-velocityYPx / miniDragHeightPx).coerceIn(-12f, 12f)
                            if (progress > 0.16f || velocityYPx < -600f) {
                                Haptics.light()
                                openNowPlaying(vProgress.coerceAtLeast(0f))
                            } else {
                                closeNowPlaying(vProgress.coerceAtMost(0f))
                            }
                        },
                        onVerticalDragCancel = {
                            closeNowPlaying()
                        },
                    )
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(54.dp)
                        .padding(horizontal = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    val tabs = listOf(
                        Triple(GlintRoute.Home, GlintIcons.Home to GlintIcons.HomeOn, strings.navHome),
                        Triple(GlintRoute.Explore, GlintIcons.Explore to GlintIcons.ExploreOn, if (strings.isEn) "Explore" else "Обзор"),
                        Triple(GlintRoute.Search, GlintIcons.Search to GlintIcons.SearchOn, strings.navSearch),
                        Triple(GlintRoute.Library, GlintIcons.Library to GlintIcons.LibraryOn, strings.navLibrary),
                    )
                    tabs.forEach { (route, icons, label) ->
                        val selected = activeRoute == route
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .height(48.dp)
                                .clip(RoundedCornerShape(13.dp))
                                .clickable { switchTab(route) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = if (selected) icons.second else icons.first,
                                contentDescription = label,
                                tint = if (selected) colors.text else colors.text.copy(alpha = 0.56f),
                                modifier = Modifier.size(24.dp),
                            )
                        }
                    }
                }
            }
        }

        if ((nowPlayingOpen || nowPlayingDragging || npT > 0.001f) && playback.current != null) {
            NowPlayingScreen(
                controller = controller,
                openProgress = npT,
                screenHeightPx = screenHeightPx,
                onDragProgress = { next ->
                    if (!nowPlayingDragging) {
                        nowPlayingDragging = true
                        scope.launch { nowPlayingProgress.stop() }
                    }
                    liveNpDrag = next
                },
                onSettleOpen = { v -> openNowPlaying(v) },
                onSettleClose = { v -> closeNowPlaying(v) },
                onDismiss = { closeNowPlaying() },
                onOpenTrackMenu = { trackMenuQueueIndex = -1; trackMenuTarget = it },
                onOpenQueueTrackMenu = { t, i -> trackMenuQueueIndex = i; trackMenuTarget = t },
                onOpenWaveSheet = { waveSheetOpen = true },
                onOpenQualitySheet = { qualitySheetOpen = true },
                onShareTrack = ::shareTrack,
                onOpenArtist = { id ->
                    closeNowPlaying()
                    navigate(GlintRoute.Artist(id))
                },
                onOpenAlbum = { id ->
                    closeNowPlaying()
                    navigate(GlintRoute.Album(id))
                },
            )
        }

        WinterSnowOverlay(
            enabled = settings.winterFx && !settings.reduceMotion,
            style = settings.snowStyle,
            density = settings.snowDensity,
            isLight = colors.isLight,
            modifier = Modifier.fillMaxSize(),
        )

        lightboxUrl?.let { url ->
            ImageLightboxOverlay(url = url, onDismiss = { lightboxUrl = null })
        }

        BackHandler(enabled = lightboxUrl != null || nowPlayingOpen) {
            when {
                lightboxUrl != null -> lightboxUrl = null
                nowPlayingOpen -> closeNowPlaying()
            }
        }

        GlintDynamicIslandHost(
            controller = controller,
            hazeState = hazeState,
            frost = frost,
            reduceMotion = settings.reduceMotion,
            modifier = Modifier
                .align(Alignment.TopCenter)
                .statusBarsPadding()
                .padding(top = 6.dp),
        )
    }

    trackMenuTarget?.let { track ->
        val isTrackDone = downloads[track.id]?.status == FfiDownloadStatus.DONE
        val inPlaylistCount = playlistTrackIds.values.count { track.id in it }
        TrackActionsBottomSheet(
            track = track,
            isLiked = likedTracks.contains(track.id),
            isDownloaded = isTrackDone,
            inPlaylistCount = inPlaylistCount,
            onDismiss = { trackMenuTarget = null; trackMenuQueueIndex = -1 },
            queueIndex = trackMenuQueueIndex,
            isCurrentQueueTrack = trackMenuQueueIndex == (playback.queueIndex?.toInt() ?: -1),
            onQueuePlayNext = { controller.moveInQueueNext(it) },
            onQueueRemove = { controller.removeFromQueue(it, strings.undo, strings.removedFromQueue) },
            onPlayNext = { controller.queueInsertNext(track) },
            onAddToQueue = { controller.queuePushLast(track) },
            onToggleLike = { controller.toggleLikeTrack(track) },
            onDislike = { controller.dislikeTrack(track) },
            onToggleDownload = {
                if (isTrackDone) {
                    controller.deleteDownload(track.id)
                } else {
                    controller.askDownload(listOf(track))
                }
            },
            onStartTrackWave = { controller.startWave("track:${track.id}", emptyList(), track.fullTitle) },
            onAddToPlaylist = {
                playlistPickerTrack = track
                scope.launch {
                    playlistMembershipLoading = true
                    val fetched = runCatching { controller.fetchUserPlaylists() }.getOrDefault(userPlaylists)
                    userPlaylists = fetched
                    runCatching { controller.refreshPlaylistMembership(fetched) }
                    playlistMembershipLoading = false
                }
            },
            onGoToArtist = track.artistIds.firstOrNull { it.isNotBlank() }?.let { id ->
                {
                    closeNowPlaying()
                    navigate(GlintRoute.Artist(id))
                }
            },
            onOpenArtist = { id ->
                closeNowPlaying()
                navigate(GlintRoute.Artist(id))
            },
            onGoToAlbum = track.albumId?.takeIf { it.isNotBlank() }?.let { id ->
                {
                    closeNowPlaying()
                    navigate(GlintRoute.Album(id))
                }
            },
            onShare = { shareTrack(track) },
        )
    }

    if (waveSheetOpen) {
        WaveBottomSheet(
            currentTrack = playback.current,
            activeWavePreset = playback.wavePreset.ifBlank { settings.wave },
            presets = controller.allWavePresets,
            onStartStation = { preset, seeds, title ->
                controller.startWave(preset, seeds, title)
            },
            onSelectWavePreset = { preset ->
                controller.updateSettings { it.copy(wave = preset.id) }
                controller.startWave(preset.id, preset.seeds, wavePresetLabel(preset.id, strings.isEn))
            },
            onDismiss = { waveSheetOpen = false },
        )
    }

    if (qualitySheetOpen) {
        QualityBottomSheet(
            currentQuality = playback.quality,
            onSelectQuality = { q ->
                controller.setQuality(q)
                controller.updateSettings { it.copy(quality = q.name.lowercase().replaceFirstChar(Char::uppercase)) }
            },
            onDismiss = { qualitySheetOpen = false },
        )
    }

    pendingDownloadTracks?.let { dlTracks ->
        DownloadQualityBottomSheet(
            tracks = dlTracks,
            defaultQuality = playback.quality,
            onConfirm = { quality -> controller.confirmDownload(quality) },
            onDismiss = { controller.cancelDownloadPrompt() },
        )
    }

    playlistPickerTrack?.let { track ->
        val containedKinds = remember(playlistTrackIds, track.id) {
            playlistTrackIds.filterValues { track.id in it }.keys
        }
        val displayedPlaylists = ownPlaylistsState.ifEmpty { userPlaylists }
        AddToPlaylistBottomSheet(
            playlists = displayedPlaylists,
            containedKinds = containedKinds,
            loadingMembership = playlistMembershipLoading,
            busyKinds = playlistBusyKinds,
            onCreatePlaylist = {
                newPlaylistTitle = ""
                showCreatePlaylistModal = true
            },
            onSelect = { pl ->
                if (pl.kind in playlistBusyKinds) return@AddToPlaylistBottomSheet
                val wasIn = pl.kind in containedKinds
                playlistBusyKinds = playlistBusyKinds + pl.kind
                scope.launch {
                    try {
                        if (wasIn) {
                            val removed = runCatching { controller.removeTrackFromPlaylist(pl.kind, track) }.getOrNull()
                            when (removed) {
                                true -> {
                                    Haptics.tick()
                                    controller.emitToast(
                                        if (strings.isEn) "Removed from «${pl.title}»" else "Удалено из «${pl.title}»",
                                        kind = ToastKind.INFO,
                                    )
                                }
                                false -> {
                                    Haptics.tick()
                                }
                                null -> {
                                    Haptics.heavy()
                                    controller.emitToast(
                                        if (strings.isEn) "Failed to remove track" else "Не удалось удалить трек",
                                        isError = true,
                                    )
                                }
                            }
                        } else {
                            val added = runCatching { controller.addTrackToPlaylist(pl.kind, track) }.getOrNull()
                            when (added) {
                                true -> {
                                    Haptics.success()
                                    controller.emitToast(
                                        if (strings.isEn) "Added to «${pl.title}»" else "Добавлено в «${pl.title}»",
                                        kind = ToastKind.SUCCESS,
                                    )
                                }
                                false -> {
                                    Haptics.tick()
                                }
                                null -> {
                                    Haptics.heavy()
                                    controller.emitToast(
                                        if (strings.isEn) "Failed to add track" else "Не удалось добавить трек",
                                        isError = true,
                                    )
                                }
                            }
                        }
                    } finally {
                        playlistBusyKinds = playlistBusyKinds - pl.kind
                    }
                }
            },
            onDismiss = { playlistPickerTrack = null },
        )
    }

    if (showCreatePlaylistModal) {
        val targetTrack = playlistPickerTrack
        GlintInputModal(
            title = strings.createPlaylist,
            subtitle = if (strings.isEn) "Enter a name for your new playlist" else "Придумайте название для нового плейлиста",
            value = newPlaylistTitle,
            onValueChange = { newPlaylistTitle = it },
            placeholder = strings.playlistNameHint,
            confirmLabel = strings.create,
            cancelLabel = strings.cancel,
            onConfirm = {
                val title = newPlaylistTitle.trim()
                if (title.isNotEmpty()) {
                    showCreatePlaylistModal = false
                    newPlaylistTitle = ""
                    scope.launch {
                        runCatching { controller.createPlaylist(title) }
                            .onSuccess { created ->
                                controller.prependCreatedPlaylist(created)
                                if (targetTrack != null) {
                                    runCatching { controller.addTrackToPlaylist(created.kind, targetTrack) }
                                        .onSuccess {
                                            Haptics.success()
                                            controller.emitToast(
                                                if (strings.isEn) "Created «${created.title}» and added track"
                                                else "Создан «${created.title}» и трек добавлен",
                                                kind = ToastKind.SUCCESS,
                                            )
                                        }
                                        .onFailure {
                                            Haptics.success()
                                            controller.emitToast(
                                                if (strings.isEn) "Playlist created" else "Плейлист создан",
                                                kind = ToastKind.SUCCESS,
                                            )
                                        }
                                } else {
                                    Haptics.success()
                                    controller.emitToast(
                                        if (strings.isEn) "Playlist created" else "Плейлист создан",
                                        kind = ToastKind.SUCCESS,
                                    )
                                }
                            }
                            .onFailure {
                                Haptics.heavy()
                                controller.emitToast(
                                    if (strings.isEn) "Failed to create playlist" else "Не удалось создать плейлист",
                                    isError = true,
                                )
                            }
                    }
                }
            },
            onDismiss = { showCreatePlaylistModal = false },
        )
    }
}

@Composable
private fun GlintDynamicIslandHost(
    controller: GlintController,
    hazeState: HazeState,
    frost: Float,
    reduceMotion: Boolean,
    modifier: Modifier = Modifier,
) {
    val colors = GlintTheme.colors
    val strings = LocalStrings.current
    val density = LocalDensity.current
    val scope = rememberCoroutineScope()
    val activeDlCount by controller.activeDownloadsCount.collectAsState()
    val dlDone by controller.downloadProgressDone.collectAsState()
    val dlTotal by controller.downloadProgressTotal.collectAsState()

    var activeToast by remember { mutableStateOf<ToastMessage?>(null) }
    var lastRenderedToast by remember { mutableStateOf<ToastMessage?>(null) }
    var toastEpoch by remember { mutableIntStateOf(0) }
    var dupShakeCounter by remember { mutableIntStateOf(0) }
    var isDragging by remember { mutableStateOf(false) }
    var dragOffsetY by remember { mutableFloatStateOf(0f) }
    var dragOffsetX by remember { mutableFloatStateOf(0f) }
    var dismissedDownloadKey by remember { mutableStateOf<String?>(null) }

    val pop = remember { Animatable(0f) }
    val dragY = remember { Animatable(0f) }
    val dragX = remember { Animatable(0f) }
    val shakeX = remember { Animatable(0f) }
    val nudgeScale = remember { Animatable(1f) }

    LaunchedEffect(controller) {
        controller.toasts.collect { msg ->
            val cur = activeToast
            if (cur != null && cur.text == msg.text) {
                activeToast = msg
                lastRenderedToast = msg
                toastEpoch++
                dupShakeCounter++
            } else {
                activeToast = msg
                lastRenderedToast = msg
                toastEpoch++
            }
        }
    }

    LaunchedEffect(dupShakeCounter) {
        if (dupShakeCounter == 0 || reduceMotion) return@LaunchedEffect
        Haptics.tick()
        launch {
            nudgeScale.animateTo(1.045f, spring(dampingRatio = 0.65f, stiffness = 620f))
            nudgeScale.animateTo(1f, spring(dampingRatio = 0.72f, stiffness = 420f))
        }
        val keyFrames = listOf(7.5f, -6.2f, 4.4f, -2.6f, 1.2f, 0f)
        for (dpVal in keyFrames) {
            shakeX.animateTo(with(density) { dpVal.dp.toPx() }, tween(48))
        }
    }

    LaunchedEffect(toastEpoch, activeToast?.id, isDragging) {
        val current = activeToast ?: return@LaunchedEffect
        if (isDragging) return@LaunchedEffect
        val holdMs = if (current.undoLabel != null || current.onTap != null) 4600L else if (current.isError) 3600L else 2800L
        delay(holdMs)
        if (activeToast?.id == current.id) {
            activeToast = null
        }
    }

    val dlBatchActive = activeDlCount > 0 && dlTotal > 0
    LaunchedEffect(dlBatchActive) {
        if (!dlBatchActive) {
            dismissedDownloadKey = null
        }
    }
    val showingDownload = activeToast == null && dlBatchActive && dismissedDownloadKey != "$dlTotal"
    val visible = activeToast != null || showingDownload

    val currentActiveToast by rememberUpdatedState(activeToast)
    val currentShowingDownload by rememberUpdatedState(showingDownload)
    val currentDlTotal by rememberUpdatedState(dlTotal)

    LaunchedEffect(visible, reduceMotion) {
        if (visible) {
            isDragging = false
            dragOffsetY = 0f
            dragOffsetX = 0f
            dragY.snapTo(0f)
            dragX.snapTo(0f)
            if (reduceMotion) {
                pop.snapTo(1f)
            } else {
                pop.animateTo(1f, spring(dampingRatio = 0.76f, stiffness = 360f))
            }
        } else {
            if (reduceMotion) {
                pop.snapTo(0f)
            } else {
                pop.animateTo(0f, spring(dampingRatio = 0.92f, stiffness = 440f))
            }
            isDragging = false
            dragOffsetY = 0f
            dragOffsetX = 0f
            dragY.snapTo(0f)
            dragX.snapTo(0f)
        }
    }

    val p = pop.value
    if (p <= 0.005f) return

    val curDragY = if (isDragging) dragOffsetY else dragY.value
    val curDragX = if (isDragging) dragOffsetX else dragX.value
    val shownToast = activeToast ?: lastRenderedToast
    val dragYFade = (1f - (-curDragY / with(density) { 46.dp.toPx() }).coerceIn(0f, 1f)).coerceIn(0.18f, 1f)
    val dragXFade = (1f - (abs(curDragX) / with(density) { 96.dp.toPx() }).coerceIn(0f, 1f)).coerceIn(0.18f, 1f)
    val finalAlpha = (p.coerceIn(0f, 1f) * dragYFade * dragXFade).coerceIn(0f, 1f)
    val enterYPx = with(density) { (-28).dp.toPx() } * (1f - p)
    val scale = (0.72f + 0.28f * p).coerceIn(0.70f, 1.08f) * nudgeScale.value
    val dismissUpPx = with(density) { (-20).dp.toPx() }
    val dismissSidePx = with(density) { 64.dp.toPx() }
    val maxDragUpPx = with(density) { (-72).dp.toPx() }

    Box(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 14.dp),
        contentAlignment = Alignment.TopCenter,
    ) {
        Box(
            modifier = Modifier
                .widthIn(min = 120.dp, max = 360.dp)
                .pointerInput(Unit) {
                    val slop = viewConfiguration.touchSlop
                    awaitEachGesture {
                        val down = awaitFirstDown(requireUnconsumed = false)
                        val pointerId = down.id
                        val startPos = down.position
                        var axis = 0
                        var curDx = 0f
                        var curDy = 0f
                        var completed = false
                        try {
                            while (true) {
                                val event = awaitPointerEvent()
                                val change = event.changes.firstOrNull { it.id == pointerId } ?: break
                                if (!change.pressed) {
                                    completed = true
                                    break
                                }
                                val dx = change.position.x - startPos.x
                                val dy = change.position.y - startPos.y
                                if (axis == 0 && (abs(dx) > slop || abs(dy) > slop)) {
                                    axis = if (abs(dy) >= abs(dx)) 1 else 2
                                    isDragging = true
                                    dragOffsetX = 0f
                                    dragOffsetY = 0f
                                    scope.launch {
                                        dragX.stop()
                                        dragY.stop()
                                    }
                                }
                                if (axis == 1) {
                                    change.consume()
                                    curDy = if (dy > 0f) dy * 0.22f else dy.coerceIn(maxDragUpPx, 0f)
                                    dragOffsetY = curDy
                                } else if (axis == 2) {
                                    change.consume()
                                    curDx = dx.coerceIn(-dismissSidePx * 1.8f, dismissSidePx * 1.8f)
                                    dragOffsetX = curDx
                                }
                            }
                        } finally {
                            if (axis != 0) {
                                val finalX = curDx
                                val finalY = curDy
                                val shouldDismiss = completed && (
                                    (axis == 1 && finalY <= dismissUpPx) ||
                                        (axis == 2 && abs(finalX) >= dismissSidePx)
                                    )
                                scope.launch {
                                    dragX.snapTo(finalX)
                                    dragY.snapTo(finalY)
                                    isDragging = false
                                    if (shouldDismiss) {
                                        Haptics.tick()
                                        if (currentActiveToast != null) {
                                            activeToast = null
                                        } else if (currentShowingDownload) {
                                            dismissedDownloadKey = "$currentDlTotal"
                                        }
                                    } else {
                                        launch { dragY.animateTo(0f, spring(dampingRatio = 0.78f, stiffness = 420f)) }
                                        launch { dragX.animateTo(0f, spring(dampingRatio = 0.78f, stiffness = 420f)) }
                                    }
                                }
                            }
                        }
                    }
                },
        ) {
            GlintGlassSurface(
                hazeState = hazeState,
                shape = RoundedCornerShape(22.dp),
                cornerRadius = 22.dp,
                frostStrength = frost * 0.55f,
                seed = 95f,
                tintOverride = if (colors.isLight) {
                    Color(0xF2FFFFFF)
                } else {
                    Color(0xE816181F)
                },
                modifier = Modifier
                    .widthIn(min = 120.dp, max = 360.dp)
                    .defaultMinSize(minHeight = 42.dp)
                    .graphicsLayer {
                        translationX = shakeX.value + curDragX
                        translationY = enterYPx + curDragY
                        scaleX = scale
                        scaleY = scale
                        alpha = finalAlpha
                    }
                    .shadow(
                        elevation = 16.dp,
                        shape = RoundedCornerShape(22.dp),
                        ambientColor = Color.Black.copy(alpha = if (colors.isLight) 0.16f else 0.48f),
                        spotColor = Color.Black.copy(alpha = if (colors.isLight) 0.16f else 0.48f),
                    )
                    .animateContentSize(spring(dampingRatio = 0.78f, stiffness = 360f))
                    .then(
                        if (!showingDownload && shownToast?.onTap != null) {
                            Modifier.clickable {
                                Haptics.light()
                                val cb = shownToast.onTap
                                activeToast = null
                                cb?.invoke()
                            }
                        } else {
                            Modifier
                        },
                    ),
            ) {
            if (showingDownload) {
                val frac = (dlDone.toFloat() / dlTotal.coerceAtLeast(1).toFloat()).coerceIn(0.04f, 1f)
                val dlLabel = if (strings.isEn) "Downloading $dlDone/$dlTotal" else "Загрузка $dlDone/$dlTotal"
                Row(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(9.dp),
                ) {
                    Box(modifier = Modifier.size(18.dp), contentAlignment = Alignment.Center) {
                        DownloadProgressRing(fraction = frac, active = true, size = 18.dp)
                    }
                    Text(
                        text = dlLabel,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Medium,
                        color = colors.text,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            } else if (shownToast != null) {
                val (glyph, iconTint) = when (shownToast.kind) {
                    ToastKind.SUCCESS -> GlintIcons.Check to Color(0xFF4BE38A)
                    ToastKind.DISLIKE -> GlintIcons.Dislike to Color(0xFFFF9F5A)
                    ToastKind.ERROR -> GlintIcons.Close to Color(0xFFFF6B72)
                    ToastKind.INFO -> GlintIcons.Info to (if (colors.isLight) colors.text2 else Color.White.copy(alpha = 0.86f))
                }
                val textColor = if (shownToast.isError) {
                    if (colors.isLight) Color(0xFFC62828) else Color(0xFFFFB4B8)
                } else {
                    colors.text
                }
                Row(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(9.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(22.dp)
                            .clip(CircleShape)
                            .background(iconTint.copy(alpha = 0.16f)),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(glyph, null, tint = iconTint, modifier = Modifier.size(13.5.dp))
                    }
                    Text(
                        text = shownToast.text,
                        fontSize = 13.5.sp,
                        fontWeight = FontWeight.Medium,
                        lineHeight = 17.5.sp,
                        color = textColor,
                        maxLines = 3,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false),
                    )
                    shownToast.undoLabel?.let { undoLbl ->
                        Box(
                            modifier = Modifier
                                .height(26.dp)
                                .clip(CircleShape)
                                .background(if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.16f))
                                .clickable {
                                    Haptics.light()
                                    val cb = shownToast.onUndo
                                    activeToast = null
                                    cb?.invoke()
                                }
                                .padding(horizontal = 11.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = undoLbl,
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = colors.text,
                            )
                        }
                    }
                }
            }
            }
        }
    }
}


