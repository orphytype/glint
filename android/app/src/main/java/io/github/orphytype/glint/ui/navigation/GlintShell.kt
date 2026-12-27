package io.github.orphytype.glint.ui.navigation

import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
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
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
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
import kotlinx.coroutines.flow.StateFlow
import androidx.navigation3.runtime.entryProvider
import androidx.navigation3.ui.NavDisplay
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.hazeSource
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.core.SessionState
import io.github.orphytype.glint.ui.components.AddToPlaylistBottomSheet
import io.github.orphytype.glint.ui.components.CoverImage
import io.github.orphytype.glint.ui.components.DownloadQualityBottomSheet
import io.github.orphytype.glint.ui.components.GlintGlassSurface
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

    val snackbarHostState = remember { SnackbarHostState() }
    LaunchedEffect(Unit) {
        controller.toasts.collect { msg ->
            val res = snackbarHostState.showSnackbar(
                message = msg.text,
                actionLabel = msg.undoLabel,
                duration = if (msg.undoLabel != null) SnackbarDuration.Long else SnackbarDuration.Short,
            )
            if (res == SnackbarResult.ActionPerformed) {
                msg.onUndo?.invoke()
            }
        }
    }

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
                    snackbarHostState = snackbarHostState,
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
    }
}

@Composable
private fun GlintMainShellContent(
    controller: GlintController,
    session: SessionState.LoggedIn,
    snackbarHostState: SnackbarHostState,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val context = LocalContext.current
    val scope = rememberCoroutineScope()

    val playback by controller.playback.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val settings by controller.settings.collectAsState()
    val deepLink by controller.pendingDeepLink.collectAsState()
    val pendingDownloadTracks by controller.pendingDownloadPrompt.collectAsState()

    val backStack = remember { mutableStateListOf<GlintRoute>(GlintRoute.Home) }
    val hazeState = remember { HazeState() }

    var nowPlayingOpen by remember { mutableStateOf(false) }
    var trackMenuTarget by remember { mutableStateOf<FfiTrack?>(null) }
    var waveSheetOpen by remember { mutableStateOf(false) }
    var qualitySheetOpen by remember { mutableStateOf(false) }
    var playlistPickerTrack by remember { mutableStateOf<FfiTrack?>(null) }
    var userPlaylists by remember { mutableStateOf<List<FfiPlaylist>>(emptyList()) }
    var lightboxUrl by remember { mutableStateOf<String?>(null) }

    var navDir by remember { mutableStateOf(0) }

    fun navigate(route: GlintRoute) {
        if (backStack.lastOrNull() != route) {
            navDir = 1
            backStack.add(route)
        }
    }

    fun switchTab(tab: GlintRoute) {
        Haptics.tick()
        nowPlayingOpen = false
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
    val bgScale by animateFloatAsState(
        targetValue = if (nowPlayingOpen && !settings.reduceMotion) 0.945f else 1f,
        animationSpec = spring(dampingRatio = 1f, stiffness = Spring.StiffnessMediumLow),
        label = "bg_scale",
    )
    val bgCornerDp by animateFloatAsState(
        targetValue = if (nowPlayingOpen && !settings.reduceMotion) 20f else 0f,
        animationSpec = spring(dampingRatio = 1f, stiffness = Spring.StiffnessMediumLow),
        label = "bg_corner",
    )

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bg),
    ) {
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
                            isActiveOnScreen = activeRoute == GlintRoute.Home && (!nowPlayingOpen || bgScale > 0.955f),
                            onOpenSettings = { navigate(GlintRoute.Settings) },
                            onOpenWaveSheet = { waveSheetOpen = true },
                            onOpenNowPlaying = { nowPlayingOpen = true },
                            onOpenArtist = { navigate(GlintRoute.Artist(it)) },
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
            Column(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .fillMaxWidth()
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
                    val liked = likedTracks.contains(curTrack.id)
                    val curPal = remember(curTrack.coverUrl) { controller.paletteFor(curTrack.coverUrl) }
                    val swipeX = remember(curTrack.id) { Animatable(0f) }
                    val swipeY = remember(curTrack.id) { Animatable(0f) }
                    val hThresholdPx = with(density) { 56.dp.toPx() }
                    val hMaxPx = with(density) { 128.dp.toPx() }
                    val vThresholdPx = with(density) { 28.dp.toPx() }
                    val vMaxPx = with(density) { 54.dp.toPx() }

                    GlintGlassSurface(
                        hazeState = hazeState,
                        shape = RoundedCornerShape(16.dp),
                        cornerRadius = 16.dp,
                        frostStrength = frost,
                        seed = 81f,
                        tintOverride = if (colors.isLight) {
                            Color(0xFFF7F7FA).copy(alpha = 0.62f)
                        } else {
                            Color(
                                red = (0.067f + curPal.mid.red * 0.14f).coerceIn(0f, 1f),
                                green = (0.071f + curPal.mid.green * 0.14f).coerceIn(0f, 1f),
                                blue = (0.090f + curPal.mid.blue * 0.14f).coerceIn(0f, 1f),
                                alpha = 0.48f,
                            )
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 6.dp)
                            .offset { IntOffset(swipeX.value.roundToInt(), swipeY.value.roundToInt()) }
                            .pointerInput(curTrack.id) {
                                val slop = viewConfiguration.touchSlop
                                awaitEachGesture {
                                    val down = awaitFirstDown(requireUnconsumed = false)
                                    val pointerId = down.id
                                    val startPos = down.position
                                    var axis = 0
                                    var armedDir = 0
                                    var curDx = 0f
                                    var curDy = 0f
                                    var cancelled = false
                                    while (true) {
                                        val event = awaitPointerEvent()
                                        val change = event.changes.firstOrNull { it.id == pointerId } ?: break
                                        if (!change.pressed) {
                                            if (axis == 0 && !change.isConsumed) {
                                                change.consume()
                                                Haptics.light()
                                                nowPlayingOpen = true
                                            }
                                            break
                                        }
                                        val totalDx = change.position.x - startPos.x
                                        val totalDy = change.position.y - startPos.y
                                        if (axis == 0) {
                                            if (abs(totalDx) > slop && abs(totalDx) >= abs(totalDy)) {
                                                axis = 1
                                            } else if (totalDy < -slop && abs(totalDy) > abs(totalDx)) {
                                                axis = 2
                                            } else if (totalDy > slop * 1.4f && abs(totalDy) > abs(totalDx)) {
                                                cancelled = true
                                                break
                                            }
                                        }
                                        if (axis == 1) {
                                            change.consume()
                                            curDx = totalDx.coerceIn(-hMaxPx, hMaxPx)
                                            val nextArmed = when {
                                                curDx <= -hThresholdPx -> -1
                                                curDx >= hThresholdPx -> 1
                                                else -> 0
                                            }
                                            if (nextArmed != armedDir) {
                                                armedDir = nextArmed
                                                Haptics.tick()
                                            }
                                            scope.launch { swipeX.snapTo(curDx) }
                                        } else if (axis == 2) {
                                            change.consume()
                                            curDy = totalDy.coerceIn(-vMaxPx, 0f)
                                            scope.launch { swipeY.snapTo(curDy) }
                                        }
                                    }
                                    if (!cancelled) {
                                        when (axis) {
                                            1 -> {
                                                if (curDx <= -hThresholdPx) {
                                                    controller.next()
                                                } else if (curDx >= hThresholdPx) {
                                                    controller.prev()
                                                }
                                            }
                                            2 -> {
                                                if (curDy <= -vThresholdPx) {
                                                    Haptics.light()
                                                    nowPlayingOpen = true
                                                }
                                            }
                                        }
                                    }
                                    scope.launch {
                                        swipeX.animateTo(0f, spring(dampingRatio = 0.80f, stiffness = Spring.StiffnessMedium))
                                    }
                                    scope.launch {
                                        swipeY.animateTo(0f, spring(dampingRatio = 0.80f, stiffness = Spring.StiffnessMedium))
                                    }
                                }
                            },
                    ) {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(62.dp),
                        ) {
                            ShellMiniProgressSweep(
                                positionFlow = controller.positionMs,
                                durationMs = playback.durationMs.toLong(),
                                tint = colors.text.copy(alpha = 0.08f),
                            )
                            Row(
                                modifier = Modifier
                                    .fillMaxSize()
                                    .padding(start = 9.dp, end = 10.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                CoverImage(
                                    url = curTrack.coverUrl,
                                    contentDescription = curTrack.fullTitle,
                                    shape = RoundedCornerShape(10.dp),
                                    decodePx = 128,
                                    modifier = Modifier.size(44.dp),
                                )
                                Spacer(Modifier.width(10.dp))
                                Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.5.dp)) {
                                    Text(
                                        text = curTrack.fullTitle,
                                        fontSize = 14.5.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        color = colors.text,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    Text(
                                        text = curTrack.artistsLine,
                                        fontSize = 12.5.sp,
                                        color = colors.text2,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                                Box(
                                    modifier = Modifier
                                        .size(42.dp)
                                        .clip(CircleShape)
                                        .clickable { controller.toggleLikeTrack(curTrack) },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Icon(
                                        imageVector = if (liked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                                        contentDescription = strings.like,
                                        tint = if (liked) colors.likeRed else colors.text2,
                                        modifier = Modifier.size(20.5.dp),
                                    )
                                }
                                Spacer(Modifier.width(2.dp))
                                Box(
                                    modifier = Modifier
                                        .size(42.dp)
                                        .clip(CircleShape)
                                        .background(colors.solid)
                                        .clickable { controller.togglePlay() },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    MorphPlayPauseIcon(
                                        playing = playback.playing,
                                        tint = colors.onSolid,
                                        modifier = Modifier.size(19.dp),
                                    )
                                }
                            }
                        }
                    }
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

        AnimatedVisibility(
            visible = nowPlayingOpen && playback.current != null,
            enter = slideInVertically(
                initialOffsetY = { it },
                animationSpec = spring(dampingRatio = 0.86f, stiffness = Spring.StiffnessMediumLow),
            ) + fadeIn(),
            exit = slideOutVertically(
                targetOffsetY = { it },
                animationSpec = spring(dampingRatio = 0.90f, stiffness = Spring.StiffnessMedium),
            ) + fadeOut(),
        ) {
            NowPlayingScreen(
                controller = controller,
                onDismiss = { nowPlayingOpen = false },
                onOpenTrackMenu = { trackMenuTarget = it },
                onOpenWaveSheet = { waveSheetOpen = true },
                onOpenQualitySheet = { qualitySheetOpen = true },
                onShareTrack = ::shareTrack,
                onOpenArtist = { id -> navigate(GlintRoute.Artist(id)) },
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
            Haptics.tick()
            when {
                lightboxUrl != null -> lightboxUrl = null
                nowPlayingOpen -> nowPlayingOpen = false
            }
        }

        SnackbarHost(
            hostState = snackbarHostState,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .navigationBarsPadding()
                .padding(horizontal = 16.dp, vertical = 0.dp)
                .padding(bottom = if (nowPlayingOpen) 84.dp else bottomChromeHeight + 10.dp),
        ) { data ->
            GlintGlassSurface(
                hazeState = hazeState,
                shape = RoundedCornerShape(16.dp),
                cornerRadius = 16.dp,
                frostStrength = frost * 0.6f,
                seed = 95f,
                tintOverride = Color(0xEB15171D),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = data.visuals.message,
                        style = MaterialTheme.typography.bodyMedium,
                        color = Color.White.copy(alpha = 0.94f),
                        modifier = Modifier.weight(1f),
                    )
                    data.visuals.actionLabel?.let { action ->
                        Spacer(Modifier.width(12.dp))
                        Text(
                            text = action,
                            style = MaterialTheme.typography.labelLarge,
                            color = colors.accent,
                            modifier = Modifier
                                .clip(RoundedCornerShape(8.dp))
                                .clickable { data.performAction() }
                                .padding(horizontal = 8.dp, vertical = 4.dp),
                        )
                    }
                }
            }
        }
    }

    trackMenuTarget?.let { track ->
        TrackActionsBottomSheet(
            track = track,
            isLiked = likedTracks.contains(track.id),
            isDownloaded = downloads.containsKey(track.id),
            onDismiss = { trackMenuTarget = null },
            onPlayNext = { controller.queueInsertNext(track) },
            onAddToQueue = { controller.queuePushLast(track) },
            onToggleLike = { controller.toggleLikeTrack(track) },
            onDislike = { controller.dislikeTrack(track) },
            onToggleDownload = {
                if (downloads.containsKey(track.id)) {
                    controller.deleteDownload(track.id)
                } else {
                    controller.askDownload(listOf(track))
                }
            },
            onStartTrackWave = { controller.startWave("track:${track.id}", emptyList(), track.fullTitle) },
            onAddToPlaylist = {
                playlistPickerTrack = track
                scope.launch {
                    userPlaylists = runCatching { controller.fetchUserPlaylists() }.getOrDefault(emptyList())
                }
            },
            onGoToArtist = track.artistIds.firstOrNull()?.let { id ->
                {
                    nowPlayingOpen = false
                    navigate(GlintRoute.Artist(id))
                }
            },
            onGoToAlbum = track.albumId?.takeIf { it.isNotBlank() }?.let { id ->
                {
                    nowPlayingOpen = false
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
        AddToPlaylistBottomSheet(
            playlists = userPlaylists,
            onSelect = { pl ->
                scope.launch {
                    val added = runCatching { controller.addTrackToPlaylist(pl.kind, track) }.getOrNull()
                    when (added) {
                        true -> {
                            Haptics.success()
                            controller.emitToast(
                                if (strings.isEn) "Added to «${pl.title}»" else "Добавлено в «${pl.title}»",
                            )
                        }
                        false -> {
                            Haptics.tick()
                            controller.emitToast(
                                if (strings.isEn) "Already in «${pl.title}»" else "Трек уже есть в «${pl.title}»",
                            )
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
            },
            onDismiss = { playlistPickerTrack = null },
        )
    }
}

@Composable
private fun ShellMiniProgressSweep(
    positionFlow: StateFlow<Long>,
    durationMs: Long,
    tint: Color,
) {
    val posMs by positionFlow.collectAsState()
    val progress = if (durationMs > 0L) (posMs.toFloat() / durationMs.toFloat()).coerceIn(0f, 1f) else 0f
    if (progress > 0.002f) {
        Box(
            modifier = Modifier
                .fillMaxWidth(progress)
                .height(62.dp)
                .background(tint),
        )
    }
}
