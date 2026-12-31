package io.github.orphytype.glint.ui.screens.library

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil3.compose.AsyncImage
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.hazeSource
import io.github.orphytype.glint.core.CoverPalette
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.model.FfiAlbum
import io.github.orphytype.glint.model.FfiArtist
import io.github.orphytype.glint.model.FfiDownloadItem
import io.github.orphytype.glint.model.FfiDownloadStatus
import io.github.orphytype.glint.model.FfiPlaylist
import io.github.orphytype.glint.model.FfiTopArtist
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.ui.components.ArtistRowBones
import io.github.orphytype.glint.ui.components.CardShelfBones
import io.github.orphytype.glint.ui.components.CoverImage
import io.github.orphytype.glint.ui.components.GlintGlassIconButton
import io.github.orphytype.glint.ui.components.DownloadProgressRing
import io.github.orphytype.glint.ui.components.GlintBottomSheet
import io.github.orphytype.glint.ui.components.GlintGenres
import io.github.orphytype.glint.ui.components.GlintInputModal
import io.github.orphytype.glint.ui.components.GlintSheetDivider
import io.github.orphytype.glint.ui.components.GlintSheetGroup
import io.github.orphytype.glint.ui.components.GlintSheetHeader
import io.github.orphytype.glint.ui.components.GlintSheetRow
import io.github.orphytype.glint.ui.components.GlintSortBottomSheet
import io.github.orphytype.glint.ui.components.MediaCard
import io.github.orphytype.glint.ui.components.PlayingBarsIndicator
import io.github.orphytype.glint.ui.components.SortChoice
import io.github.orphytype.glint.ui.components.TrackBones
import io.github.orphytype.glint.ui.components.ClickableArtistsText
import io.github.orphytype.glint.ui.components.TrackRow
import io.github.orphytype.glint.ui.components.WaveBannerMobile
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.theme.GlintTheme
import kotlinx.coroutines.launch
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.sin

private enum class LibraryTab {
    Overview,
    Liked,
    Playlists,
    Albums,
    Artists,
    Presaves,
    Dislikes,
}

private enum class PlaylistFilter {
    Own,
    Liked,
}

private enum class DislikeFilter {
    Tracks,
    Artists,
}

@Composable
fun LibraryScreen(
    controller: GlintController,
    hazeState: HazeState,
    bottomPadding: PaddingValues,
    onOpenDownloads: () -> Unit,
    onOpenSettings: () -> Unit,
    onOpenAlbum: (String) -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenPlaylist: (Long, Long) -> Unit,
    onOpenTrackMenu: (FfiTrack) -> Unit,
    onOpenLightbox: (String) -> Unit = {},
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val playback by controller.playback.collectAsState()
    val settings by controller.settings.collectAsState()
    val likedIds by controller.likedTracks.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val activeDlCount by controller.activeDownloadsCount.collectAsState()
    val paletteMap by controller.paletteMap.collectAsState()

    val loading by controller.libraryLoading.collectAsState()
    val loaded by controller.libraryLoaded.collectAsState()
    val likedTracks by controller.likedTracksList.collectAsState()
    val likedCoverUrl by controller.likedCoverUrl.collectAsState()
    val topArtists by controller.topArtistsList.collectAsState()
    val ownPlaylists by controller.ownPlaylistsList.collectAsState()
    val likedPlaylists by controller.likedPlaylistsList.collectAsState()
    val albums by controller.likedAlbumsList.collectAsState()
    val artists by controller.likedArtistsList.collectAsState()
    val presaves by controller.presavesList.collectAsState()
    val dislikedTracks by controller.dislikedTracksList.collectAsState()
    val dislikedArtists by controller.dislikedArtistsList.collectAsState()

    val scope = rememberCoroutineScope()
    var tab by remember { mutableStateOf(LibraryTab.Overview) }
    var playlistFilter by remember { mutableStateOf(PlaylistFilter.Own) }
    var dislikeFilter by remember { mutableStateOf(DislikeFilter.Tracks) }
    var showCreatePlaylist by remember { mutableStateOf(false) }
    var newPlaylistTitle by remember { mutableStateOf("") }

    val downloadedList = remember(downloads) { controller.downloadedTracks() }
    val activePresaves = remember(presaves) { presaves.filter { !it.alreadyReleased } }
    val frost = if (settings.winterFx) 0.85f else 0f

    val wavePalette = remember(likedTracks.firstOrNull()?.coverUrl, paletteMap) {
        val cover = likedTracks.firstOrNull()?.coverUrl
        if (cover != null) controller.paletteFor(cover) else CoverPalette.Default
    }

    LaunchedEffect(Unit) {
        controller.refreshLibrary(force = true)
    }

    LaunchedEffect(likedTracks) {
        likedTracks.take(6).forEach { t ->
            t.coverUrl?.let { controller.ensurePalette(it) }
        }
    }

    BackHandler(enabled = tab != LibraryTab.Overview) {
        tab = LibraryTab.Overview
    }

    if (showCreatePlaylist) {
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
                    showCreatePlaylist = false
                    newPlaylistTitle = ""
                    scope.launch {
                        runCatching { controller.createPlaylist(title) }.onSuccess { created ->
                            Haptics.success()
                            controller.prependCreatedPlaylist(created)
                        }
                    }
                }
            },
            onDismiss = { showCreatePlaylist = false },
        )
    }

    when (tab) {
        LibraryTab.Overview -> {
            LibraryOverviewContent(
                controller = controller,
                hazeState = hazeState,
                frost = frost,
                bottomPadding = bottomPadding,
                showSkeletons = !loaded && loading,
                likedTracks = likedTracks,
                likedCoverUrl = likedCoverUrl,
                ownPlaylists = ownPlaylists,
                likedPlaylists = likedPlaylists,
                playlistFilter = playlistFilter,
                onPlaylistFilterChange = { playlistFilter = it },
                albums = albums,
                artists = artists,
                topArtists = topArtists,
                presaves = activePresaves,
                dislikedCount = dislikedTracks.size + dislikedArtists.size,
                downloadedTracks = downloadedList,
                activeDlCount = activeDlCount,
                likedIds = likedIds,
                downloadedIds = remember(downloads) {
                    downloads.values.filter { it.status == FfiDownloadStatus.DONE }.mapTo(HashSet()) { it.trackId }
                },
                currentTrackId = playback.current?.id,
                isPlaying = playback.playing,
                isWaveCollectionPlaying = playback.isWave && playback.wavePreset == "collection" && playback.current != null,
                isLoadingTrack = playback.loading,
                wavePalette = wavePalette,
                reduceMotion = settings.reduceMotion,
                onOpenTab = {
                    Haptics.tick()
                    tab = it
                },
                onOpenDownloads = onOpenDownloads,
                onOpenSettings = onOpenSettings,
                onCreatePlaylist = {
                    Haptics.light()
                    showCreatePlaylist = true
                },
                onOpenAlbum = onOpenAlbum,
                onOpenArtist = onOpenArtist,
                onOpenPlaylist = onOpenPlaylist,
                onOpenTrackMenu = onOpenTrackMenu,
            )
        }

        LibraryTab.Liked -> {
            LikedTracksSubView(
                controller = controller,
                bottomPadding = bottomPadding,
                tracks = likedTracks,
                likedCoverUrl = likedCoverUrl,
                likedIds = likedIds,
                downloads = downloads,
                currentTrackId = playback.current?.id,
                isPlaying = playback.playing,
                isPlayingFromLiked = !playback.isWave && playback.sourceTitle == strings.likedTracks && playback.current != null,
                isWaveCollectionPlaying = playback.isWave && playback.wavePreset == "collection" && playback.current != null,
                isLoadingTrack = playback.loading,
                shuffle = playback.shuffle,
                reduceMotion = settings.reduceMotion,
                onBack = {
                    Haptics.tick()
                    tab = LibraryTab.Overview
                },
                onOpenTrackMenu = onOpenTrackMenu,
                onOpenLightbox = onOpenLightbox,
                onOpenArtist = onOpenArtist,
            )
        }

        LibraryTab.Dislikes -> {
            DislikesSubView(
                controller = controller,
                bottomPadding = bottomPadding,
                filter = dislikeFilter,
                onFilterChange = { dislikeFilter = it },
                tracks = dislikedTracks,
                artists = dislikedArtists,
                currentTrackId = playback.current?.id,
                downloadedIds = remember(downloads) {
                    downloads.values.filter { it.status == FfiDownloadStatus.DONE }.mapTo(HashSet()) { it.trackId }
                },
                onBack = {
                    Haptics.tick()
                    tab = LibraryTab.Overview
                },
                onOpenArtist = onOpenArtist,
            )
        }

        LibraryTab.Playlists, LibraryTab.Albums, LibraryTab.Artists, LibraryTab.Presaves -> {
            LibraryDetailListView(
                tab = tab,
                bottomPadding = bottomPadding,
                ownPlaylists = ownPlaylists,
                likedPlaylists = likedPlaylists,
                playlistFilter = playlistFilter,
                onPlaylistFilterChange = { playlistFilter = it },
                albums = albums,
                artists = artists,
                topArtists = topArtists,
                presaves = activePresaves,
                onBack = {
                    Haptics.tick()
                    tab = LibraryTab.Overview
                },
                onCreatePlaylist = {
                    Haptics.light()
                    showCreatePlaylist = true
                },
                onOpenAlbum = onOpenAlbum,
                onOpenArtist = onOpenArtist,
                onOpenPlaylist = onOpenPlaylist,
            )
        }
    }
}

@Composable
private fun LibraryOverviewContent(
    controller: GlintController,
    hazeState: HazeState,
    frost: Float,
    bottomPadding: PaddingValues,
    showSkeletons: Boolean,
    likedTracks: List<FfiTrack>,
    likedCoverUrl: String?,
    ownPlaylists: List<FfiPlaylist>,
    likedPlaylists: List<FfiPlaylist>,
    playlistFilter: PlaylistFilter,
    onPlaylistFilterChange: (PlaylistFilter) -> Unit,
    albums: List<FfiAlbum>,
    artists: List<FfiArtist>,
    topArtists: List<FfiTopArtist>,
    presaves: List<FfiAlbum>,
    dislikedCount: Int,
    downloadedTracks: List<FfiTrack>,
    activeDlCount: Int,
    likedIds: Set<String>,
    downloadedIds: Set<String>,
    currentTrackId: String?,
    isPlaying: Boolean,
    isWaveCollectionPlaying: Boolean,
    isLoadingTrack: Boolean,
    wavePalette: CoverPalette,
    reduceMotion: Boolean,
    onOpenTab: (LibraryTab) -> Unit,
    onOpenDownloads: () -> Unit,
    onOpenSettings: () -> Unit,
    onCreatePlaylist: () -> Unit,
    onOpenAlbum: (String) -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenPlaylist: (Long, Long) -> Unit,
    onOpenTrackMenu: (FfiTrack) -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    var pinnedLiked by remember { mutableStateOf(likedTracks.take(4)) }
    LaunchedEffect(likedTracks) {
        if (pinnedLiked.isEmpty() && likedTracks.isNotEmpty()) {
            pinnedLiked = likedTracks.take(4)
        }
    }
    val likedPlayList = remember(pinnedLiked, likedTracks) {
        val pinnedIds = pinnedLiked.mapTo(HashSet()) { it.id }
        pinnedLiked + likedTracks.filterNot { it.id in pinnedIds }
    }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding(),
        contentPadding = PaddingValues(top = 4.dp, bottom = bottomPadding.calculateBottomPadding() + 28.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {

        item(key = "lib-top-bar") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(52.dp)
                    .padding(horizontal = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(
                    text = strings.navLibrary,
                    fontSize = 26.sp,
                    fontWeight = FontWeight.ExtraBold,
                    letterSpacing = (-0.5).sp,
                    color = colors.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(colors.chipFill)
                            .clickable {
                                Haptics.tick()
                                onOpenDownloads()
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(GlintIcons.Download, strings.navDownloads, tint = colors.text.copy(alpha = 0.90f), modifier = Modifier.size(18.dp))
                        if (activeDlCount > 0) {
                            Box(
                                modifier = Modifier
                                    .align(Alignment.TopEnd)
                                    .padding(top = 6.dp, end = 6.dp)
                                    .size(7.dp)
                                    .clip(CircleShape)
                                    .background(Color(0xFF3DD27F)),
                            )
                        }
                    }
                    Box(
                        modifier = Modifier
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(colors.chipFill)
                            .clickable {
                                Haptics.tick()
                                onOpenSettings()
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(GlintIcons.Settings, strings.navSettings, tint = colors.text.copy(alpha = 0.90f), modifier = Modifier.size(18.dp))
                    }
                }
            }
        }

        item(key = "lib-ov-wave") {
            val waveHsl = remember(likedTracks, wavePalette) {
                computeCollectionWaveHsl(likedTracks, controller, wavePalette)
            }
            WaveBannerMobile(
                caption = if (strings.isEn) "My Wave by collection" else "Моя волна по коллекции",
                title = strings.navLibrary,
                playing = isWaveCollectionPlaying && isPlaying,
                loading = isWaveCollectionPlaying && isLoadingTrack,
                waveHsl = waveHsl,
                animate = !reduceMotion,
                seed = 19.41f,
                onClick = {
                    Haptics.heavy()
                    if (isWaveCollectionPlaying) {
                        controller.togglePlay()
                    } else {
                        controller.startWave("collection", listOf("settingDiversity:favorite"), strings.waveByCollection)
                    }
                },
                modifier = Modifier.padding(horizontal = 16.dp),
            )
        }

        item(key = "lib-ov-liked-sec") {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp)
                        .clip(RoundedCornerShape(14.dp))
                        .clickable { onOpenTab(LibraryTab.Liked) }
                        .padding(vertical = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    LikedCollageCover(likedCoverUrl = likedCoverUrl, tracks = likedTracks, size = 50.dp, radius = 12.dp)
                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        Text(
                            text = strings.likedTracks,
                            fontSize = 20.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = (-0.3).sp,
                            color = colors.text,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        if (likedTracks.isNotEmpty()) {
                            Text(
                                text = strings.tracksCount(likedTracks.size),
                                fontSize = 13.sp,
                                color = colors.text3,
                            )
                        }
                    }
                    Icon(GlintIcons.ChevronRight, null, tint = colors.text3, modifier = Modifier.size(19.dp))
                }

                if (showSkeletons && pinnedLiked.isEmpty()) {
                    TrackBones(count = 4, compact = true)
                } else if (pinnedLiked.isNotEmpty()) {
                    Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        pinnedLiked.forEachIndexed { idx, track ->
                            CompactOverviewTrackRow(
                                track = track,
                                isCurrent = currentTrackId == track.id,
                                isPlaying = isPlaying,
                                isLiked = likedIds.contains(track.id),
                                isDownloaded = downloadedIds.contains(track.id),
                                onPlay = { controller.playQueue(likedPlayList, idx, strings.likedTracks) },
                                onMoreClick = { onOpenTrackMenu(track) },
                                onOpenArtist = onOpenArtist,
                            )
                        }
                    }
                }

                LazyRow(
                    contentPadding = PaddingValues(horizontal = 16.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    modifier = Modifier.padding(top = 2.dp),
                ) {
                    val plCount = ownPlaylists.size + likedPlaylists.size
                    item(key = "pill-pl") {
                        BentoNavPill(strings.playlists, plCount.takeIf { it > 0 }) { onOpenTab(LibraryTab.Playlists) }
                    }
                    item(key = "pill-al") {
                        BentoNavPill(strings.albums, albums.size.takeIf { it > 0 }) { onOpenTab(LibraryTab.Albums) }
                    }
                    item(key = "pill-ar") {
                        BentoNavPill(strings.artists, artists.size.takeIf { it > 0 }) { onOpenTab(LibraryTab.Artists) }
                    }
                    item(key = "pill-dl") {
                        BentoNavPill(
                            title = if (strings.isEn) "Downloaded" else "Скачанные",
                            count = downloadedTracks.size.takeIf { it > 0 },
                        ) {
                            Haptics.tick()
                            onOpenDownloads()
                        }
                    }
                    if (presaves.isNotEmpty()) {
                        item(key = "pill-pre") {
                            BentoNavPill(strings.presaves, presaves.size) { onOpenTab(LibraryTab.Presaves) }
                        }
                    }
                    item(key = "pill-dis") {
                        BentoNavPill(
                            title = if (strings.isEn) "My dislikes" else "Мои дизлайки",
                            count = dislikedCount.takeIf { it > 0 },
                        ) { onOpenTab(LibraryTab.Dislikes) }
                    }
                }
            }
        }

        if (showSkeletons && topArtists.isEmpty() && artists.isEmpty()) {
            item(key = "lib-ov-artists-bones") {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    SectionLinkHeader(
                        title = if (strings.isEn) "Favorite artists" else "Любимые исполнители",
                        onClick = { onOpenTab(LibraryTab.Artists) },
                    )
                    ArtistRowBones(count = 5, cardSize = 114.dp)
                }
            }
        } else if (topArtists.isNotEmpty() || artists.isNotEmpty()) {
            item(key = "lib-ov-artists") {
                val extraArtists = remember(topArtists, artists) {
                    val topIds = topArtists.mapTo(HashSet()) { it.artist.id }
                    artists.filterNot { it.id in topIds }.take(16)
                }
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    SectionLinkHeader(
                        title = if (strings.isEn) "Favorite artists" else "Любимые исполнители",
                        onClick = { onOpenTab(LibraryTab.Artists) },
                    )
                    LazyRow(
                        contentPadding = PaddingValues(horizontal = 16.dp),
                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        items(topArtists, key = { "top-${it.artist.id}" }) { ta ->
                            TopArtistCard(
                                topArtist = ta,
                                isEn = strings.isEn,
                                onClick = {
                                    Haptics.tick()
                                    onOpenArtist(ta.artist.id)
                                },
                            )
                        }
                        items(extraArtists, key = { "ar-${it.id}" }) { artist ->
                            MediaCard(
                                title = artist.name,
                                subtitle = null,
                                coverUrl = artist.coverUrl,
                                round = true,
                                width = 114.dp,
                                onClick = {
                                    Haptics.tick()
                                    onOpenArtist(artist.id)
                                },
                            )
                        }
                    }
                }
            }
        }

        item(key = "lib-ov-playlists") {
            val activeList = if (playlistFilter == PlaylistFilter.Own) ownPlaylists else likedPlaylists
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                SectionLinkHeader(
                    title = if (strings.isEn) "My playlists" else "Мои плейлисты",
                    onClick = { onOpenTab(LibraryTab.Playlists) },
                )
                Row(
                    modifier = Modifier
                        .padding(horizontal = 16.dp)
                        .clip(CircleShape)
                        .background(colors.chipFill)
                        .padding(3.dp),
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    CompactSegmentChip(
                        label = if (strings.isEn) "Created" else "Созданные",
                        selected = playlistFilter == PlaylistFilter.Own,
                        onClick = {
                            Haptics.tick()
                            onPlaylistFilterChange(PlaylistFilter.Own)
                        },
                    )
                    CompactSegmentChip(
                        label = if (strings.isEn) "Liked" else "Понравившиеся",
                        selected = playlistFilter == PlaylistFilter.Liked,
                        onClick = {
                            Haptics.tick()
                            onPlaylistFilterChange(PlaylistFilter.Liked)
                        },
                    )
                }
                if (showSkeletons && activeList.isEmpty()) {
                    CardShelfBones(cardCount = 3, cardSize = 144.dp, showHeader = false)
                } else {
                    LazyRow(
                        contentPadding = PaddingValues(horizontal = 16.dp),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        if (playlistFilter == PlaylistFilter.Own) {
                            item(key = "new-pl-card") {
                                NewPlaylistCard(onClick = onCreatePlaylist)
                            }
                        }
                        items(activeList, key = { "pl-${it.key}" }) { pl ->
                            MediaCard(
                                title = pl.title,
                                subtitle = pl.trackCount?.let { strings.tracksCount(it.toInt()) } ?: pl.ownerName,
                                coverUrl = pl.coverUrl,
                                width = 144.dp,
                                onClick = {
                                    Haptics.tick()
                                    onOpenPlaylist(pl.uid, pl.kind)
                                },
                            )
                        }
                    }
                }
            }
        }

        if (presaves.isNotEmpty()) {
            item(key = "lib-ov-presaves") {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    SectionLinkHeader(
                        title = strings.presaves,
                        onClick = { onOpenTab(LibraryTab.Presaves) },
                    )
                    LazyRow(
                        contentPadding = PaddingValues(horizontal = 16.dp),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        items(presaves, key = { "pre-${it.id}" }) { album ->
                            MediaCard(
                                title = album.title,
                                subtitle = album.artistsLine,
                                coverUrl = album.coverUrl,
                                width = 144.dp,
                                onClick = {
                                    Haptics.tick()
                                    onOpenAlbum(album.id)
                                },
                            )
                        }
                    }
                }
            }
        }

        if (albums.isNotEmpty()) {
            item(key = "lib-ov-albums") {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    SectionLinkHeader(
                        title = if (strings.isEn) "Favorite albums" else "Любимые альбомы",
                        onClick = { onOpenTab(LibraryTab.Albums) },
                    )
                    LazyRow(
                        contentPadding = PaddingValues(horizontal = 16.dp),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        items(albums, key = { "al-${it.id}" }) { album ->
                            MediaCard(
                                title = album.title,
                                subtitle = album.artistsLine,
                                coverUrl = album.coverUrl,
                                width = 144.dp,
                                onClick = {
                                    Haptics.tick()
                                    onOpenAlbum(album.id)
                                },
                            )
                        }
                    }
                }
            }
        }

        item(key = "lib-ov-downloads") {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                SectionLinkHeader(
                    title = if (strings.isEn) "Downloaded tracks" else "Скачанные треки",
                    onClick = {
                        Haptics.tick()
                        onOpenDownloads()
                    },
                )
                if (downloadedTracks.isNotEmpty()) {
                    Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        downloadedTracks.take(4).forEachIndexed { idx, track ->
                            CompactOverviewTrackRow(
                                track = track,
                                isCurrent = currentTrackId == track.id,
                                isPlaying = isPlaying,
                                isLiked = likedIds.contains(track.id),
                                isDownloaded = true,
                                onPlay = { controller.playQueue(downloadedTracks, idx, strings.navDownloads) },
                                onToggleLike = { controller.toggleLikeTrack(track) },
                                onOpenArtist = onOpenArtist,
                            )
                        }
                    }
                } else {
                    val title = if (activeDlCount > 0) {
                        if (strings.isEn) "Downloading: $activeDlCount" else "Скачивается: $activeDlCount"
                    } else {
                        if (strings.isEn) "No downloaded tracks" else "Нет скачанных треков"
                    }
                    val subtitle = if (activeDlCount > 0) {
                        if (strings.isEn) "Tap to view progress" else "Нажмите, чтобы посмотреть прогресс"
                    } else {
                        if (strings.isEn) "Download tracks and albums to listen offline" else "Скачивайте треки и альбомы, чтобы слушать без интернета"
                    }
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp)
                            .clip(RoundedCornerShape(16.dp))
                            .background(colors.chipFill)
                            .clickable {
                                Haptics.tick()
                                onOpenDownloads()
                            }
                            .padding(horizontal = 14.dp, vertical = 13.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(40.dp)
                                .clip(RoundedCornerShape(12.dp))
                                .background(Color(0xFF3DD27F).copy(alpha = 0.14f)),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(GlintIcons.Download, null, tint = Color(0xFF3DD27F), modifier = Modifier.size(19.dp))
                        }
                        Column(modifier = Modifier.weight(1f)) {
                            Text(title, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = colors.text)
                            Text(subtitle, fontSize = 12.5.sp, color = colors.text2, lineHeight = 16.5.sp)
                        }
                        Icon(GlintIcons.ChevronRight, null, tint = colors.text3, modifier = Modifier.size(18.dp))
                    }
                }
            }
        }
    }
}

private fun rgbToHsl(c: Color): FloatArray {
    val r = c.red
    val g = c.green
    val b = c.blue
    val max = maxOf(r, g, b)
    val min = minOf(r, g, b)
    val l = (max + min) * 0.5f
    val d = max - min
    if (d < 1e-4f) return floatArrayOf(0f, 0f, l)
    val s = if (l > 0.5f) d / (2f - max - min) else d / (max + min)
    val h = when (max) {
        r -> ((g - b) / d + if (g < b) 6f else 0f) * 60f
        g -> ((b - r) / d + 2f) * 60f
        else -> ((r - g) / d + 4f) * 60f
    }
    return floatArrayOf(((h % 360f) + 360f) % 360f, s, l)
}

private fun computeCollectionWaveHsl(
    likedTracks: List<FfiTrack>,
    controller: GlintController,
    fallback: CoverPalette,
): FloatArray {
    var sinSum = 0f
    var cosSum = 0f
    var satSum = 0f
    var litSum = 0f
    var count = 0
    for (t in likedTracks.take(20)) {
        val url = t.coverUrl ?: continue
        val pal = controller.paletteFor(url)
        val hsl = rgbToHsl(pal.accent)
        if (hsl[1] > 0.14f) {
            val rad = (hsl[0] * kotlin.math.PI / 180.0).toFloat()
            sinSum += sin(rad) * hsl[1]
            cosSum += cos(rad) * hsl[1]
            satSum += hsl[1]
            litSum += hsl[2]
            count++
        }
    }
    if (count > 0) {
        val hue = (((kotlin.math.atan2(sinSum, cosSum) * 180.0 / kotlin.math.PI).toFloat() % 360f) + 360f) % 360f
        val sat = (satSum / count).coerceIn(0.58f, 0.92f)
        val lit = (litSum / count).coerceIn(0.46f, 0.62f)
        return floatArrayOf(hue, sat, lit)
    }
    val fb = rgbToHsl(fallback.accent)
    return if (fb[1] > 0.14f) {
        floatArrayOf(fb[0], fb[1].coerceIn(0.58f, 0.92f), fb[2].coerceIn(0.46f, 0.62f))
    } else {
        floatArrayOf(145f, 0.78f, 0.52f)
    }
}

@Composable
private fun CompactOverviewTrackRow(
    track: FfiTrack,
    isCurrent: Boolean,
    isPlaying: Boolean,
    isLiked: Boolean,
    isDownloaded: Boolean,
    onPlay: () -> Unit,
    onToggleLike: (() -> Unit)? = null,
    onMoreClick: (() -> Unit)? = null,
    onOpenArtist: ((String) -> Unit)? = null,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 8.dp)
            .height(52.dp)
            .clip(RoundedCornerShape(12.dp))
            .background(if (isCurrent) colors.chipFill else Color.Transparent)
            .clickable(onClick = onPlay)
            .padding(start = 8.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(modifier = Modifier.size(40.dp)) {
            CoverImage(
                url = track.coverUrl,
                contentDescription = track.fullTitle,
                shape = RoundedCornerShape(8.dp),
                decodePx = 128,
                modifier = Modifier.fillMaxSize(),
            )
            if (isCurrent) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .clip(RoundedCornerShape(8.dp))
                        .background(Color.Black.copy(alpha = 0.46f)),
                    contentAlignment = Alignment.Center,
                ) {
                    PlayingBarsIndicator(playing = isPlaying, tint = Color.White)
                }
            }
        }
        Spacer(Modifier.width(12.dp))
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(1.dp),
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                Text(
                    text = track.fullTitle,
                    fontSize = 14.5.sp,
                    fontWeight = FontWeight.Medium,
                    lineHeight = 19.sp,
                    color = if (isCurrent) colors.accent else colors.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                if (track.explicit) {
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(4.dp))
                            .background(colors.chipFill)
                            .padding(horizontal = 4.dp, vertical = 1.dp),
                    ) {
                        Text("E", fontSize = 9.5.sp, fontWeight = FontWeight.Bold, color = colors.text3)
                    }
                }
            }
            ClickableArtistsText(
                names = track.artistNames,
                ids = track.artistIds,
                fallbackText = track.artistsLine,
                color = colors.text2,
                style = TextStyle(fontSize = 12.5.sp, lineHeight = 16.sp),
                onOpenArtist = onOpenArtist,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (onMoreClick != null) {
            Box(
                modifier = Modifier
                    .size(36.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onMoreClick),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = GlintIcons.MoreVert,
                    contentDescription = null,
                    tint = colors.text3,
                    modifier = Modifier.size(18.dp),
                )
            }
        } else if (onToggleLike != null) {
            Box(
                modifier = Modifier
                    .size(36.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onToggleLike),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = if (isLiked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                    contentDescription = null,
                    tint = if (isLiked) colors.likeRed else colors.text3,
                    modifier = Modifier.size(18.dp),
                )
            }
        }
    }
}

private enum class LikedSort {
    Original,
    Title,
    Artist,
    Duration,
}

@Composable
private fun LikedTracksSubView(
    controller: GlintController,
    bottomPadding: PaddingValues,
    tracks: List<FfiTrack>,
    likedCoverUrl: String?,
    likedIds: Set<String>,
    downloads: Map<String, FfiDownloadItem>,
    currentTrackId: String?,
    isPlaying: Boolean,
    isPlayingFromLiked: Boolean,
    isWaveCollectionPlaying: Boolean,
    isLoadingTrack: Boolean,
    shuffle: Boolean,
    reduceMotion: Boolean,
    onBack: () -> Unit,
    onOpenTrackMenu: (FfiTrack) -> Unit,
    onOpenLightbox: (String) -> Unit,
    onOpenArtist: ((String) -> Unit)? = null,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val config = LocalConfiguration.current
    val statusTop = WindowInsets.statusBars.asPaddingValues().calculateTopPadding()
    val heroH = ((config.screenWidthDp * 1.12f).coerceIn(404f, 488f)).dp + statusTop

    var searchOpen by remember { mutableStateOf(false) }
    var searchQuery by remember { mutableStateOf("") }
    var activeFilter by remember { mutableStateOf("") }
    var sortMode by remember { mutableStateOf(LikedSort.Original) }
    var moreSheetOpen by remember { mutableStateOf(false) }

    val filterChips = remember(tracks, strings.isEn) { GlintGenres.filterChips(tracks, strings.isEn) }
    val filteredTracks = remember(tracks, searchQuery, activeFilter, sortMode) {
        val q = searchQuery.trim().lowercase()
        val base = tracks.filter { t ->
            (activeFilter.isEmpty() || GlintGenres.trackMatchesFilter(t, activeFilter)) &&
                (q.isEmpty() || t.fullTitle.lowercase().contains(q) || t.artistsLine.lowercase().contains(q))
        }
        when (sortMode) {
            LikedSort.Original -> base
            LikedSort.Title -> base.sortedBy { it.fullTitle.lowercase() }
            LikedSort.Artist -> base.sortedBy { it.artistsLine.lowercase() }
            LikedSort.Duration -> base.sortedByDescending { it.durationMs }
        }
    }

    val (dlDone, dlActive, dlTotal) = remember(tracks, downloads) {
        var done = 0
        var active = 0
        var total = 0
        for (t in tracks.distinctBy { it.id }) {
            val st = downloads[t.id]?.status
            if (t.available || st == FfiDownloadStatus.DONE) {
                total++
            }
            when (st) {
                FfiDownloadStatus.DONE -> done++
                FfiDownloadStatus.QUEUED, FfiDownloadStatus.DOWNLOADING -> active++
                else -> {}
            }
        }
        Triple(done, active, total)
    }
    val allDownloaded = dlTotal > 0 && dlDone >= dlTotal && dlActive == 0 &&
        tracks.distinctBy { controller.trackDownloadKey(it) }.all { controller.isDownloaded(it) }
    val dlFrac = if (dlTotal > 0) dlDone.toFloat() / dlTotal.toFloat() else 0f
    val circleBg = if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.14f)

    if (moreSheetOpen) {
        GlintBottomSheet(onDismiss = { moreSheetOpen = false }) {
            GlintSheetHeader(
                title = strings.likedTracks,
                subtitle = strings.tracksCount(tracks.size),
                coverUrl = likedCoverUrl,
            )
            GlintSheetGroup {
                GlintSheetRow(
                    icon = GlintIcons.Shuffle,
                    label = strings.shufflePlay,
                    onClick = {
                        moreSheetOpen = false
                        if (filteredTracks.isNotEmpty()) {
                            if (!shuffle) controller.toggleShuffle()
                            controller.playQueue(filteredTracks, 0, strings.likedTracks)
                        }
                    },
                )
                GlintSheetDivider()
                GlintSheetRow(
                    icon = if (allDownloaded) GlintIcons.Delete else GlintIcons.Download,
                    label = if (allDownloaded) {
                        if (strings.isEn) "Remove downloads" else "Удалить скачанные"
                    } else {
                        if (strings.isEn) "Download all" else "Скачать все"
                    },
                    destructive = allDownloaded,
                    onClick = {
                        moreSheetOpen = false
                        if (allDownloaded) controller.deleteDownloads(tracks) else controller.askDownload(tracks)
                    },
                )
            }
            GlintSheetRow(
                icon = GlintIcons.UpdateRing,
                label = if (strings.isEn) "Refresh library" else "Обновить медиатеку",
                onClick = {
                    moreSheetOpen = false
                    controller.refreshLibrary(force = true)
                },
            )
            GlintSheetGroup(title = if (strings.isEn) "Sort" else "Сортировка") {
                val sortItems = listOf(
                    LikedSort.Original to (if (strings.isEn) "Default" else "По умолчанию"),
                    LikedSort.Title to (if (strings.isEn) "By title" else "По названию"),
                    LikedSort.Artist to (if (strings.isEn) "By artist" else "По исполнителю"),
                    LikedSort.Duration to (if (strings.isEn) "By duration" else "По длительности"),
                )
                sortItems.forEachIndexed { idx, (mode, lbl) ->
                    if (idx > 0) GlintSheetDivider()
                    GlintSheetRow(
                        icon = GlintIcons.Sort,
                        label = lbl,
                        selected = sortMode == mode,
                        onClick = {
                            sortMode = mode
                            moreSheetOpen = false
                        },
                    )
                }
            }
        }
    }

    val likedHaze = remember { HazeState() }
    val frost = if (controller.settings.collectAsState().value.winterFx) 0.72f else 0f
    Box(modifier = Modifier.fillMaxSize()) {
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .hazeSource(likedHaze)
                .background(colors.bg),
            contentPadding = PaddingValues(bottom = bottomPadding.calculateBottomPadding() + 28.dp),
            verticalArrangement = Arrangement.spacedBy(0.dp),
        ) {

            item(key = "liked-hero") {
                val topCol = if (colors.isLight) Color(0xFFE39C98) else Color(0xFF6E1819)
                val midCol = if (colors.isLight) Color(0xFFF1C9C6) else Color(0xFF803734)
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(heroH)
                        .background(
                            Brush.verticalGradient(
                                0.0f to topCol,
                                0.56f to midCol,
                                1.0f to colors.bg,
                            ),
                        ),
                ) {
                    if (!likedCoverUrl.isNullOrBlank()) {
                        AsyncImage(
                            model = likedCoverUrl,
                            contentDescription = strings.likedTracks,
                            contentScale = ContentScale.Crop,
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(heroH - 12.dp),
                        )
                    } else {

                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(heroH - 40.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Canvas(modifier = Modifier.fillMaxSize()) {
                                drawCircle(
                                    brush = Brush.radialGradient(
                                        colors = listOf(Color(0xFFFF7A6B).copy(alpha = 0.45f), Color.Transparent),
                                        center = Offset(size.width * 0.52f, size.height * 0.42f),
                                        radius = size.minDimension * 0.55f,
                                    ),
                                )
                            }
                            Icon(
                                imageVector = GlintIcons.HeartFilled,
                                contentDescription = null,
                                tint = Color(0xFFFF6D63).copy(alpha = 0.85f),
                                modifier = Modifier.size(168.dp),
                            )
                        }
                    }

                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .background(
                                Brush.verticalGradient(
                                    0.0f to colors.bg.copy(alpha = if (colors.isLight) 0.10f else 0.24f),
                                    0.22f to Color.Transparent,
                                    0.54f to Color.Transparent,
                                    0.80f to colors.bg.copy(alpha = 0.80f),
                                    1.0f to colors.bg,
                                ),
                            ),
                    )

                    Column(
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp)
                            .padding(bottom = 6.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(16.dp),
                    ) {
                        Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Text(
                                text = strings.likedTracks,
                                fontSize = 30.sp,
                                fontWeight = FontWeight.ExtraBold,
                                letterSpacing = (-0.6).sp,
                                lineHeight = 34.sp,
                                color = colors.text,
                                textAlign = TextAlign.Center,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            if (tracks.isNotEmpty()) {
                                val totalSecs = tracks.sumOf { it.durationMs.toLong() } / 1000L
                                val summary = if (totalSecs >= 60L) {
                                    "${strings.tracksCount(tracks.size)} · ${formatListenHours(totalSecs, strings.isEn)}"
                                } else {
                                    strings.tracksCount(tracks.size)
                                }
                                Text(
                                    text = summary,
                                    fontSize = 14.sp,
                                    fontWeight = FontWeight.Medium,
                                    color = colors.text2,
                                    textAlign = TextAlign.Center,
                                )
                            }
                        }

                        if (tracks.isNotEmpty()) {
                            Row(
                                horizontalArrangement = Arrangement.spacedBy(20.dp),
                                verticalAlignment = Alignment.Top,
                            ) {

                                val (dlIcon, dlTint, dlCap, showRing, dlClick) = when {
                                    dlActive > 0 -> Quint(
                                        GlintIcons.Close,
                                        colors.text,
                                        strings.cancel,
                                        true,
                                        { controller.cancelDownloads() },
                                    )
                                    allDownloaded -> Quint(
                                        GlintIcons.Check,
                                        Color(0xFF3DD27F),
                                        if (strings.isEn) "Downloaded" else "Скачано",
                                        false,
                                        { controller.deleteDownloads(tracks) },
                                    )
                                    dlDone > 0 -> {
                                        val pct = floor(dlFrac * 100f).toInt().coerceIn(1, 99)
                                        Quint(
                                            GlintIcons.Download,
                                            colors.text,
                                            "$pct%",
                                            true,
                                            { controller.askDownload(tracks) },
                                        )
                                    }
                                    else -> Quint(
                                        GlintIcons.Download,
                                        colors.text,
                                        strings.download,
                                        false,
                                        { controller.askDownload(tracks) },
                                    )
                                }
                                Column(
                                    modifier = Modifier
                                        .width(88.dp)
                                        .clip(RoundedCornerShape(14.dp))
                                        .clickable {
                                            Haptics.light()
                                            dlClick()
                                        }
                                        .padding(vertical = 2.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                    verticalArrangement = Arrangement.spacedBy(7.dp),
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .size(58.dp)
                                            .clip(CircleShape)
                                            .background(circleBg),
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        if (showRing) {
                                            DownloadProgressRing(
                                                fraction = dlFrac,
                                                active = dlActive > 0,
                                                size = 58.dp,
                                            )
                                        }
                                        Icon(dlIcon, dlCap, tint = dlTint, modifier = Modifier.size(23.dp))
                                    }
                                    Text(
                                        text = dlCap,
                                        fontSize = 12.sp,
                                        fontWeight = FontWeight.Medium,
                                        color = colors.text2,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                        textAlign = TextAlign.Center,
                                    )
                                }

                                val playingHere = isPlayingFromLiked && isPlaying
                                Column(
                                    modifier = Modifier
                                        .width(88.dp)
                                        .clip(RoundedCornerShape(14.dp))
                                        .clickable {
                                            Haptics.light()
                                            if (isPlayingFromLiked) {
                                                controller.togglePlay()
                                            } else {
                                                controller.playQueue(filteredTracks.ifEmpty { tracks }, 0, strings.likedTracks)
                                            }
                                        }
                                        .padding(vertical = 2.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                    verticalArrangement = Arrangement.spacedBy(7.dp),
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .size(58.dp)
                                            .clip(CircleShape)
                                            .background(colors.solid),
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        Icon(
                                            imageVector = if (playingHere) GlintIcons.Pause else GlintIcons.Play,
                                            contentDescription = if (playingHere) strings.pause else strings.playAll,
                                            tint = colors.onSolid,
                                            modifier = Modifier.size(23.dp),
                                        )
                                    }
                                    Text(
                                        text = if (playingHere) strings.pause else strings.playAll,
                                        fontSize = 12.sp,
                                        fontWeight = FontWeight.Medium,
                                        color = colors.text2,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                        textAlign = TextAlign.Center,
                                    )
                                }
                            }
                        }
                    }
                }
            }

            if (searchOpen) {
                item(key = "liked-search-bar") {
                    LibraryInlineSearchField(
                        query = searchQuery,
                        onQueryChange = { searchQuery = it },
                        placeholder = if (strings.isEn) "Search tracks..." else "Поиск трека",
                        modifier = Modifier
                            .padding(horizontal = 16.dp)
                            .padding(top = 12.dp),
                    )
                }
            }

            if (filterChips.size > 1) {
                item(key = "liked-filter-chips") {
                    val activePillBg = if (colors.isLight) Color(0xFFE3E4EA) else Color(0xFF282A30)
                    LazyRow(
                        modifier = Modifier.padding(top = 12.dp),
                        contentPadding = PaddingValues(horizontal = 16.dp),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        items(filterChips, key = { (id, _) -> "flt-$id" }) { (id, lbl) ->
                            val on = activeFilter == id
                            Box(
                                modifier = Modifier
                                    .height(34.dp)
                                    .clip(CircleShape)
                                    .background(if (on) activePillBg else colors.chipFill)
                                    .clickable {
                                        Haptics.tick()
                                        activeFilter = if (id.isNotEmpty() && activeFilter == id) "" else id
                                    }
                                    .padding(horizontal = 15.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = lbl,
                                    fontSize = 13.5.sp,
                                    fontWeight = FontWeight.Medium,
                                    color = if (on) colors.text else colors.text.copy(alpha = 0.88f),
                                    maxLines = 1,
                                )
                            }
                        }
                    }
                }
            }

            if (searchQuery.isBlank() && activeFilter.isEmpty() && tracks.isNotEmpty()) {
                item(key = "liked-wave-banner") {
                    WaveBannerMobile(
                        caption = if (strings.isEn) "My Wave by playlist" else "Моя волна по плейлисту",
                        title = strings.likedTracks,
                        playing = isWaveCollectionPlaying && isPlaying,
                        loading = isWaveCollectionPlaying && isLoadingTrack,
                        waveHsl = floatArrayOf(6f, 0.56f, 0.50f),
                        animate = !reduceMotion,
                        seed = 41.41f,
                        onClick = {
                            Haptics.heavy()
                            if (isWaveCollectionPlaying) {
                                controller.togglePlay()
                            } else {
                                controller.startWave("collection", listOf("settingDiversity:favorite"), strings.waveByCollection)
                            }
                        },
                        modifier = Modifier
                            .padding(horizontal = 16.dp)
                            .padding(top = 14.dp, bottom = 10.dp),
                    )
                }
            } else {
                item(key = "liked-list-sp") {
                    Spacer(Modifier.height(10.dp))
                }
            }

            if (filteredTracks.isEmpty()) {
                item(key = "liked-empty") {
                    Box(Modifier.fillMaxWidth().padding(48.dp), contentAlignment = Alignment.Center) {
                        Text(strings.nothingFound, color = colors.text3)
                    }
                }
            } else {
                items(filteredTracks.withIndex().toList(), key = { (i, t) -> "lt-$i-${t.id}" }) { (idx, track) ->
                    TrackRow(
                        track = track,
                        isCurrent = currentTrackId == track.id,
                        isPlaying = isPlaying,
                        isLiked = likedIds.contains(track.id),
                        isDownloaded = downloads[track.id]?.status == FfiDownloadStatus.DONE,
                        showLikeIcon = false,
                        onClick = { controller.playQueue(filteredTracks, idx, strings.likedTracks) },
                        onMoreClick = { onOpenTrackMenu(track) },
                        onOpenArtist = onOpenArtist,
                        modifier = Modifier.padding(horizontal = 6.dp),
                    )
                }
            }
        }

        val likedBtnTint = Color.Black.copy(alpha = if (colors.isLight) 0.18f else 0.32f)
        Row(
            modifier = Modifier
                .align(Alignment.TopCenter)
                .fillMaxWidth()
                .statusBarsPadding()
                .padding(horizontal = 16.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlintGlassIconButton(
                icon = GlintIcons.Back,
                contentDescription = null,
                onClick = onBack,
                hazeState = likedHaze,
                size = 38.dp,
                iconSize = 19.dp,
                tint = Color.White,
                tintOverride = likedBtnTint,
                frostStrength = frost,
                seed = 51f,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                GlintGlassIconButton(
                    icon = GlintIcons.Search,
                    contentDescription = strings.navSearch,
                    onClick = {
                        searchOpen = !searchOpen
                        if (!searchOpen) searchQuery = ""
                    },
                    hazeState = likedHaze,
                    size = 38.dp,
                    iconSize = 18.dp,
                    tint = Color.White,
                    tintOverride = if (searchOpen) Color.White.copy(alpha = 0.28f) else likedBtnTint,
                    frostStrength = frost,
                    seed = 52f,
                )
                GlintGlassIconButton(
                    icon = GlintIcons.MoreHoriz,
                    contentDescription = null,
                    onClick = { moreSheetOpen = true },
                    hazeState = likedHaze,
                    size = 38.dp,
                    iconSize = 19.dp,
                    tint = Color.White,
                    tintOverride = likedBtnTint,
                    frostStrength = frost,
                    seed = 53f,
                )
            }
        }
    }
}

private data class Quint<A, B, C, D, E>(val first: A, val second: B, val third: C, val fourth: D, val fifth: E)

private enum class SubSortMode {
    Default,
    Title,
    Secondary,
}

@Composable
private fun LibraryInlineSearchField(
    query: String,
    onQueryChange: (String) -> Unit,
    placeholder: String,
    modifier: Modifier = Modifier,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = modifier
            .fillMaxWidth()
            .height(42.dp)
            .clip(CircleShape)
            .background(colors.chipFill)
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Icon(GlintIcons.Search, null, tint = colors.text3, modifier = Modifier.size(17.dp))
        Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
            if (query.isEmpty()) {
                Text(placeholder, fontSize = 14.sp, color = colors.text3, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            BasicTextField(
                value = query,
                onValueChange = onQueryChange,
                singleLine = true,
                textStyle = TextStyle(color = colors.text, fontSize = 14.sp),
                cursorBrush = SolidColor(colors.accent),
                modifier = Modifier.fillMaxWidth(),
            )
        }
        if (query.isNotEmpty()) {
            Box(
                modifier = Modifier
                    .size(24.dp)
                    .clip(CircleShape)
                    .clickable {
                        Haptics.tick()
                        onQueryChange("")
                    },
                contentAlignment = Alignment.Center,
            ) {
                Icon(GlintIcons.Close, null, tint = colors.text3, modifier = Modifier.size(15.dp))
            }
        }
    }
}

@Composable
private fun DislikesSubView(
    controller: GlintController,
    bottomPadding: PaddingValues,
    filter: DislikeFilter,
    onFilterChange: (DislikeFilter) -> Unit,
    tracks: List<FfiTrack>,
    artists: List<FfiArtist>,
    currentTrackId: String?,
    downloadedIds: Set<String>,
    onBack: () -> Unit,
    onOpenArtist: (String) -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val title = if (strings.isEn) "My dislikes" else "Мои дизлайки"
    val note = if (strings.isEn) "Excluded from recommendations and My Wave" else "Не попадаются в рекомендациях и Моей волне"
    val tLabel = if (tracks.isNotEmpty()) "${strings.tabTracks} · ${tracks.size}" else strings.tabTracks
    val aLabel = if (artists.isNotEmpty()) "${strings.tabArtists} · ${artists.size}" else strings.tabArtists

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding(),
        contentPadding = PaddingValues(top = 12.dp, bottom = bottomPadding.calculateBottomPadding() + 28.dp),
        verticalArrangement = Arrangement.spacedBy(0.dp),
    ) {
        item(key = "dis-header") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .padding(bottom = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(38.dp)
                        .clip(CircleShape)
                        .background(colors.chipFill)
                        .clickable(onClick = onBack),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(GlintIcons.Back, null, tint = colors.text, modifier = Modifier.size(19.dp))
                }
                Text(title, fontSize = 22.sp, fontWeight = FontWeight.Bold, color = colors.text)
            }
        }

        item(key = "dis-seg") {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .padding(bottom = 10.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                MobileSegmentedSwitch(
                    leftLabel = tLabel,
                    rightLabel = aLabel,
                    leftSelected = filter == DislikeFilter.Tracks,
                    onLeft = {
                        Haptics.tick()
                        onFilterChange(DislikeFilter.Tracks)
                    },
                    onRight = {
                        Haptics.tick()
                        onFilterChange(DislikeFilter.Artists)
                    },
                )
                Text(note, fontSize = 12.5.sp, color = colors.text3)
            }
        }

        if (filter == DislikeFilter.Tracks) {
            if (tracks.isEmpty()) {
                item(key = "dis-t-empty") {
                    Box(Modifier.fillMaxWidth().padding(48.dp), contentAlignment = Alignment.Center) {
                        Text(strings.nothingFound, color = colors.text3)
                    }
                }
            } else {
                items(tracks.withIndex().toList(), key = { (i, t) -> "dis-t-$i-${t.id}" }) { (idx, track) ->
                    val playing = currentTrackId == track.id
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 10.dp)
                            .height(60.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .background(if (playing) colors.chipFill else Color.Transparent)
                            .clickable { controller.playQueue(tracks, idx, title) }
                            .padding(horizontal = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CoverImage(track.coverUrl, track.fullTitle, RoundedCornerShape(10.dp), Modifier.size(46.dp), decodePx = 128)
                        Spacer(Modifier.width(12.dp))
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                            Text(
                                text = track.fullTitle,
                                fontSize = 15.sp,
                                fontWeight = FontWeight.Medium,
                                color = if (playing) colors.accent else colors.text,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            ClickableArtistsText(
                                names = track.artistNames,
                                ids = track.artistIds,
                                fallbackText = track.artistsLine,
                                color = colors.text2,
                                style = TextStyle(fontSize = 13.sp),
                                onOpenArtist = onOpenArtist,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        if (downloadedIds.contains(track.id)) {
                            Icon(GlintIcons.Download, null, tint = Color(0xFF4BD27E), modifier = Modifier.padding(end = 6.dp).size(14.dp))
                        }
                        Box(
                            modifier = Modifier
                                .size(36.dp)
                                .clip(CircleShape)
                                .background(colors.chipFill)
                                .clickable { controller.undislikeTrack(track) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(GlintIcons.Close, null, tint = colors.text2, modifier = Modifier.size(15.dp))
                        }
                    }
                }
            }
        } else {
            if (artists.isEmpty()) {
                item(key = "dis-a-empty") {
                    Box(Modifier.fillMaxWidth().padding(48.dp), contentAlignment = Alignment.Center) {
                        Text(strings.nothingFound, color = colors.text3)
                    }
                }
            } else {
                items(artists, key = { "dis-a-${it.id}" }) { artist ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 10.dp)
                            .height(64.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .clickable {
                                Haptics.tick()
                                onOpenArtist(artist.id)
                            }
                            .padding(horizontal = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CoverImage(artist.coverUrl, artist.name, CircleShape, Modifier.size(48.dp), decodePx = 128)
                        Spacer(Modifier.width(12.dp))
                        Text(
                            text = artist.name,
                            fontSize = 15.5.sp,
                            fontWeight = FontWeight.Medium,
                            color = colors.text,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        Box(
                            modifier = Modifier
                                .size(36.dp)
                                .clip(CircleShape)
                                .background(colors.chipFill)
                                .clickable { controller.undislikeArtist(artist) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(GlintIcons.Close, null, tint = colors.text2, modifier = Modifier.size(15.dp))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun LibraryDetailListView(
    tab: LibraryTab,
    bottomPadding: PaddingValues,
    ownPlaylists: List<FfiPlaylist>,
    likedPlaylists: List<FfiPlaylist>,
    playlistFilter: PlaylistFilter,
    onPlaylistFilterChange: (PlaylistFilter) -> Unit,
    albums: List<FfiAlbum>,
    artists: List<FfiArtist>,
    topArtists: List<FfiTopArtist>,
    presaves: List<FfiAlbum>,
    onBack: () -> Unit,
    onCreatePlaylist: () -> Unit,
    onOpenAlbum: (String) -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenPlaylist: (Long, Long) -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    var query by remember(tab) { mutableStateOf("") }
    var albumKind by remember(tab) { mutableStateOf("all") }
    var sortMode by remember(tab) { mutableStateOf(SubSortMode.Default) }
    var sortSheetOpen by remember(tab) { mutableStateOf(false) }

    val title = when (tab) {
        LibraryTab.Playlists -> strings.playlists
        LibraryTab.Albums -> strings.albums
        LibraryTab.Artists -> strings.artists
        LibraryTab.Presaves -> strings.presaves
        else -> strings.navLibrary
    }

    val q = query.trim().lowercase()

    if (sortSheetOpen) {
        val sortOptions = when (tab) {
            LibraryTab.Playlists -> listOf(
                SortChoice(SubSortMode.Default, if (strings.isEn) "Recent" else "По умолчанию"),
                SortChoice(SubSortMode.Title, if (strings.isEn) "By title (A–Z)" else "По названию"),
                SortChoice(SubSortMode.Secondary, if (strings.isEn) "By track count" else "По количеству треков"),
            )
            LibraryTab.Albums -> listOf(
                SortChoice(SubSortMode.Default, if (strings.isEn) "Recent" else "По умолчанию"),
                SortChoice(SubSortMode.Title, if (strings.isEn) "By title (A–Z)" else "По названию"),
                SortChoice(SubSortMode.Secondary, if (strings.isEn) "By year (newest)" else "По году (сначала новые)"),
            )
            else -> listOf(
                SortChoice(SubSortMode.Default, if (strings.isEn) "Recent" else "По умолчанию"),
                SortChoice(SubSortMode.Title, if (strings.isEn) "By name (A–Z)" else "По имени (А–Я)"),
            )
        }
        GlintSortBottomSheet(
            title = if (strings.isEn) "Sort" else "Сортировка",
            options = sortOptions,
            selected = sortMode,
            onSelect = { sortMode = it },
            onDismiss = { sortSheetOpen = false },
        )
    }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding(),
        contentPadding = PaddingValues(top = 12.dp, bottom = bottomPadding.calculateBottomPadding() + 28.dp),
        verticalArrangement = Arrangement.spacedBy(0.dp),
    ) {
        item(key = "sub-header") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .padding(bottom = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(colors.chipFill)
                            .clickable(onClick = onBack),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(GlintIcons.Back, null, tint = colors.text, modifier = Modifier.size(19.dp))
                    }
                    Text(title, fontSize = 22.sp, fontWeight = FontWeight.Bold, color = colors.text)
                }
                if (tab == LibraryTab.Playlists) {
                    Box(
                        modifier = Modifier
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(colors.chipFill)
                            .clickable(onClick = onCreatePlaylist),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(GlintIcons.Add, strings.createPlaylist, tint = colors.text, modifier = Modifier.size(19.dp))
                    }
                }
            }
        }

        if (tab == LibraryTab.Playlists) {
            item(key = "pl-seg") {
                Box(modifier = Modifier.padding(horizontal = 16.dp).padding(bottom = 10.dp)) {
                    MobileSegmentedSwitch(
                        leftLabel = if (strings.isEn) "Created" else "Созданные",
                        rightLabel = if (strings.isEn) "Liked" else "Понравившиеся",
                        leftSelected = playlistFilter == PlaylistFilter.Own,
                        onLeft = {
                            Haptics.tick()
                            onPlaylistFilterChange(PlaylistFilter.Own)
                        },
                        onRight = {
                            Haptics.tick()
                            onPlaylistFilterChange(PlaylistFilter.Liked)
                        },
                    )
                }
            }
        }

        if (tab != LibraryTab.Presaves) {
            item(key = "sub-search-bar") {
                val sortActive = sortMode != SubSortMode.Default
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp)
                        .padding(bottom = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    LibraryInlineSearchField(
                        query = query,
                        onQueryChange = { query = it },
                        placeholder = if (strings.isEn) "Search collection" else "Поиск в коллекции",
                        modifier = Modifier.weight(1f),
                    )
                    Box(
                        modifier = Modifier
                            .size(42.dp)
                            .clip(CircleShape)
                            .background(if (sortActive) colors.solid else colors.chipFill)
                            .clickable {
                                Haptics.tick()
                                sortSheetOpen = true
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = GlintIcons.Sort,
                            contentDescription = null,
                            tint = if (sortActive) colors.onSolid else colors.text2,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            }
        }

        if (tab == LibraryTab.Albums) {

            item(key = "al-kind-pills") {
                val kinds = listOf(
                    "all" to (if (strings.isEn) "All" else "Все"),
                    "album" to (if (strings.isEn) "Albums" else "Альбомы"),
                    "single" to (if (strings.isEn) "Singles" else "Синглы"),
                    "compilation" to (if (strings.isEn) "Compilations" else "Сборники"),
                )
                val activeBg = if (colors.isLight) Color(0xFFE3E4EA) else Color(0xFF282A30)
                LazyRow(
                    modifier = Modifier.padding(bottom = 12.dp),
                    contentPadding = PaddingValues(horizontal = 16.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    items(kinds, key = { (k, _) -> "alk-$k" }) { (k, lbl) ->
                        val on = albumKind == k
                        Box(
                            modifier = Modifier
                                .height(34.dp)
                                .clip(CircleShape)
                                .background(if (on) activeBg else colors.chipFill)
                                .clickable {
                                    Haptics.tick()
                                    albumKind = k
                                }
                                .padding(horizontal = 15.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(lbl, fontSize = 13.5.sp, fontWeight = FontWeight.Medium, color = if (on) colors.text else colors.text2)
                        }
                    }
                }
            }
            if (q.isEmpty() && presaves.isNotEmpty()) {
                item(key = "al-sub-presaves") {
                    Column(
                        modifier = Modifier.padding(bottom = 14.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Text(
                            text = strings.presaves,
                            fontSize = 17.sp,
                            fontWeight = FontWeight.Bold,
                            color = colors.text,
                            modifier = Modifier.padding(horizontal = 16.dp),
                        )
                        LazyRow(
                            contentPadding = PaddingValues(horizontal = 16.dp),
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            items(presaves, key = { "sub-pre-${it.id}" }) { album ->
                                MediaCard(
                                    title = album.title,
                                    subtitle = album.artistsLine,
                                    coverUrl = album.coverUrl,
                                    width = 132.dp,
                                    onClick = {
                                        Haptics.tick()
                                        onOpenAlbum(album.id)
                                    },
                                )
                            }
                        }
                    }
                }
            }
        }

        if (tab == LibraryTab.Artists && q.isEmpty() && topArtists.isNotEmpty()) {
            item(key = "ar-sub-top") {
                Column(
                    modifier = Modifier.padding(bottom = 14.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Text(
                        text = if (strings.isEn) "Top this month" else "Топ за месяц",
                        fontSize = 13.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = colors.text3,
                        modifier = Modifier.padding(horizontal = 16.dp),
                    )
                    LazyRow(
                        contentPadding = PaddingValues(horizontal = 16.dp),
                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        items(topArtists, key = { "sub-top-${it.artist.id}" }) { ta ->
                            TopArtistCard(
                                topArtist = ta,
                                isEn = strings.isEn,
                                onClick = {
                                    Haptics.tick()
                                    onOpenArtist(ta.artist.id)
                                },
                            )
                        }
                    }
                }
            }
        }

        if (tab == LibraryTab.Playlists) {
            if (playlistFilter == PlaylistFilter.Own && q.isEmpty()) {
                item(key = "m-new-pl-row") {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp)
                            .padding(bottom = 8.dp)
                            .height(68.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .background(colors.chipFill.copy(alpha = 0.55f))
                            .clickable(onClick = onCreatePlaylist)
                            .padding(horizontal = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(
                            modifier = Modifier
                                .size(50.dp)
                                .clip(RoundedCornerShape(12.dp))
                                .background(colors.chipFill),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(GlintIcons.Add, null, tint = colors.text, modifier = Modifier.size(22.dp))
                        }
                        Spacer(Modifier.width(12.dp))
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(strings.createPlaylist, fontSize = 15.5.sp, fontWeight = FontWeight.SemiBold, color = colors.text)
                            Text(
                                text = if (strings.isEn) "Create your own mix" else "Соберите свою подборку треков",
                                fontSize = 13.sp,
                                color = colors.text2,
                            )
                        }
                        Icon(GlintIcons.ChevronRight, null, tint = colors.text3, modifier = Modifier.size(16.dp))
                    }
                }
            }
            val rawList = if (playlistFilter == PlaylistFilter.Own) ownPlaylists else likedPlaylists
            val filtered = rawList.filter { q.isEmpty() || it.title.lowercase().contains(q) }.let { list ->
                when (sortMode) {
                    SubSortMode.Title -> list.sortedBy { it.title.lowercase() }
                    SubSortMode.Secondary -> list.sortedByDescending { it.trackCount ?: 0u }
                    SubSortMode.Default -> list
                }
            }
            items(filtered, key = { it.key }) { pl ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 8.dp)
                        .height(66.dp)
                        .clip(RoundedCornerShape(12.dp))
                        .clickable {
                            Haptics.tick()
                            onOpenPlaylist(pl.uid, pl.kind)
                        }
                        .padding(horizontal = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CoverImage(pl.coverUrl, pl.title, RoundedCornerShape(10.dp), Modifier.size(50.dp), decodePx = 160)
                    Spacer(Modifier.width(12.dp))
                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(pl.title, fontSize = 15.5.sp, fontWeight = FontWeight.SemiBold, color = colors.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        val sub = pl.trackCount?.let { strings.tracksCount(it.toInt()) } ?: pl.ownerName.orEmpty()
                        if (sub.isNotBlank()) {
                            Text(sub, fontSize = 13.sp, color = colors.text2, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                    Icon(GlintIcons.ChevronRight, null, tint = colors.text3, modifier = Modifier.size(16.dp))
                }
            }
        } else if (tab == LibraryTab.Albums || tab == LibraryTab.Presaves) {
            val rawList = if (tab == LibraryTab.Albums) albums else presaves
            val filtered = rawList.filter { al ->
                val matchesQ = q.isEmpty() || al.title.lowercase().contains(q) || al.artistsLine.lowercase().contains(q)
                val matchesKind = tab != LibraryTab.Albums || when (albumKind) {
                    "single" -> al.kind.equals("single", ignoreCase = true)
                    "compilation" -> al.kind.equals("compilation", ignoreCase = true)
                    "album" -> al.kind.isNullOrBlank() || al.kind.equals("album", ignoreCase = true)
                    else -> true
                }
                matchesQ && matchesKind
            }.let { list ->
                when (sortMode) {
                    SubSortMode.Title -> list.sortedBy { it.title.lowercase() }
                    SubSortMode.Secondary -> list.sortedByDescending { it.year ?: 0 }
                    SubSortMode.Default -> list
                }
            }
            val rows = filtered.chunked(2)
            items(rows.withIndex().toList(), key = { (i, r) -> "al-row-$i-${r.first().id}" }) { (_, pair) ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 6.dp),
                    horizontalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    pair.forEach { album ->
                        MobileAlbumGridTile(
                            album = album,
                            upcomingLabel = strings.upcomingRelease,
                            onClick = {
                                Haptics.tick()
                                onOpenAlbum(album.id)
                            },
                            modifier = Modifier.weight(1f),
                        )
                    }
                    if (pair.size == 1) {
                        Spacer(Modifier.weight(1f))
                    }
                }
            }
        } else if (tab == LibraryTab.Artists) {
            val filtered = artists.filter { q.isEmpty() || it.name.lowercase().contains(q) }.let { list ->
                if (sortMode == SubSortMode.Title) list.sortedBy { it.name.lowercase() } else list
            }
            item(key = "ar-all-hdr") {
                val hdr = if (strings.isEn) "All artists · ${filtered.size}" else "Все исполнители · ${filtered.size}"
                Text(
                    text = hdr,
                    fontSize = 13.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = colors.text3,
                    modifier = Modifier.padding(horizontal = 16.dp).padding(bottom = 6.dp),
                )
            }
            items(filtered, key = { it.id }) { artist ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 8.dp)
                        .height(64.dp)
                        .clip(RoundedCornerShape(12.dp))
                        .clickable {
                            Haptics.tick()
                            onOpenArtist(artist.id)
                        }
                        .padding(horizontal = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CoverImage(artist.coverUrl, artist.name, CircleShape, Modifier.size(48.dp), decodePx = 160)
                    Spacer(Modifier.width(12.dp))
                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(artist.name, fontSize = 15.5.sp, fontWeight = FontWeight.SemiBold, color = colors.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(
                            text = if (strings.isEn) "Artist" else "Исполнитель",
                            fontSize = 13.sp,
                            color = colors.text3,
                        )
                    }
                    Icon(GlintIcons.ChevronRight, null, tint = colors.text3, modifier = Modifier.size(16.dp))
                }
            }
        }
    }
}

@Composable
private fun MobileSegmentedSwitch(
    leftLabel: String,
    rightLabel: String,
    leftSelected: Boolean,
    onLeft: () -> Unit,
    onRight: () -> Unit,
) {
    val colors = GlintTheme.colors
    val activeBg = if (colors.isLight) Color.White else Color.White.copy(alpha = 0.14f)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(22.dp))
            .background(colors.chipFill)
            .padding(4.dp),
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        listOf(Triple(leftLabel, leftSelected, onLeft), Triple(rightLabel, !leftSelected, onRight)).forEach { (lbl, on, click) ->
            Box(
                modifier = Modifier
                    .weight(1f)
                    .height(36.dp)
                    .clip(RoundedCornerShape(18.dp))
                    .background(if (on) activeBg else Color.Transparent)
                    .clickable(onClick = click),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = lbl,
                    fontSize = 13.5.sp,
                    fontWeight = if (on) FontWeight.SemiBold else FontWeight.Medium,
                    color = if (on) colors.text else colors.text2,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
private fun MobileAlbumGridTile(
    album: FfiAlbum,
    upcomingLabel: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = GlintTheme.colors
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(14.dp))
            .clickable(onClick = onClick),
        verticalArrangement = Arrangement.spacedBy(7.dp),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .aspectRatio(1f),
        ) {
            CoverImage(
                url = album.coverUrl,
                contentDescription = album.title,
                shape = RoundedCornerShape(14.dp),
                decodePx = 360,
                modifier = Modifier.fillMaxSize(),
            )
            album.year?.let { y ->
                Box(
                    modifier = Modifier
                        .align(Alignment.TopEnd)
                        .padding(8.dp)
                        .height(20.dp)
                        .clip(CircleShape)
                        .background(Color(0xB80B0C10))
                        .padding(horizontal = 7.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(y.toString(), fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold, color = Color.White)
                }
            }
        }
        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                Text(
                    text = album.title,
                    fontSize = 14.5.sp,
                    fontWeight = FontWeight.SemiBold,
                    lineHeight = 19.sp,
                    color = colors.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                if (album.explicit) {
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(4.dp))
                            .background(colors.chipFill)
                            .padding(horizontal = 4.dp, vertical = 1.dp),
                    ) {
                        Text("E", fontSize = 9.5.sp, fontWeight = FontWeight.Bold, color = colors.text3)
                    }
                }
            }
            Text(
                text = if (album.upcoming && !album.alreadyReleased) upcomingLabel else album.artistsLine,
                fontSize = 12.5.sp,
                lineHeight = 16.5.sp,
                color = colors.text2,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun LikedCollageCover(
    likedCoverUrl: String?,
    tracks: List<FfiTrack>,
    size: Dp,
    radius: Dp,
) {
    val colors = GlintTheme.colors
    val shape = RoundedCornerShape(radius)
    if (!likedCoverUrl.isNullOrBlank()) {
        CoverImage(
            url = likedCoverUrl,
            contentDescription = null,
            shape = shape,
            decodePx = 160,
            modifier = Modifier.size(size),
        )
        return
    }
    val covers = remember(tracks) { tracks.mapNotNull { it.coverUrl }.distinct().take(4) }
    if (covers.size >= 4) {
        Column(
            modifier = Modifier
                .size(size)
                .clip(shape),
        ) {
            Row(modifier = Modifier.weight(1f).fillMaxWidth()) {
                CoverImage(covers[0], null, RoundedCornerShape(0.dp), Modifier.weight(1f).fillMaxHeight(), decodePx = 96)
                CoverImage(covers[1], null, RoundedCornerShape(0.dp), Modifier.weight(1f).fillMaxHeight(), decodePx = 96)
            }
            Row(modifier = Modifier.weight(1f).fillMaxWidth()) {
                CoverImage(covers[2], null, RoundedCornerShape(0.dp), Modifier.weight(1f).fillMaxHeight(), decodePx = 96)
                CoverImage(covers[3], null, RoundedCornerShape(0.dp), Modifier.weight(1f).fillMaxHeight(), decodePx = 96)
            }
        }
    } else {
        Box(
            modifier = Modifier
                .size(size)
                .clip(shape)
                .background(
                    Brush.linearGradient(
                        listOf(Color(0xFFDF5C55), Color(0xFF7A181C)),
                    ),
                ),
            contentAlignment = Alignment.Center,
        ) {
            Icon(GlintIcons.HeartFilled, null, tint = Color(0xFFFFB2A6), modifier = Modifier.size(size * 0.50f))
        }
    }
}

@Composable
private fun SectionLinkHeader(
    title: String,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = Modifier
            .padding(horizontal = 16.dp)
            .clip(RoundedCornerShape(10.dp))
            .clickable(onClick = onClick)
            .padding(vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Text(
            text = title,
            fontSize = 19.sp,
            fontWeight = FontWeight.Bold,
            letterSpacing = (-0.25).sp,
            color = colors.text,
        )
        Icon(GlintIcons.ChevronRight, null, tint = colors.text3, modifier = Modifier.size(18.dp))
    }
}

@Composable
private fun BentoNavPill(
    title: String,
    count: Int?,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = Modifier
            .height(36.dp)
            .clip(CircleShape)
            .background(colors.chipFill)
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Text(title, fontSize = 13.5.sp, fontWeight = FontWeight.Medium, color = colors.text)
        if (count != null && count > 0) {
            Text(count.toString(), fontSize = 12.sp, color = colors.text3)
        }
    }
}

@Composable
private fun CompactSegmentChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    val activeBg = if (colors.isLight) Color.White else Color.White.copy(alpha = 0.14f)
    Box(
        modifier = Modifier
            .height(30.dp)
            .clip(CircleShape)
            .background(if (selected) activeBg else Color.Transparent)
            .clickable(onClick = onClick)
            .padding(horizontal = 13.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            fontSize = 13.sp,
            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
            color = if (selected) colors.text else colors.text2,
        )
    }
}

@Composable
private fun TopArtistCard(
    topArtist: FfiTopArtist,
    isEn: Boolean,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    val size = 114.dp
    Column(
        modifier = Modifier
            .width(size)
            .clip(RoundedCornerShape(14.dp))
            .clickable(onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(modifier = Modifier.size(size)) {
            CoverImage(
                url = topArtist.artist.coverUrl,
                contentDescription = topArtist.artist.name,
                shape = CircleShape,
                decodePx = 256,
                modifier = Modifier
                    .fillMaxSize()
                    .border(0.8.dp, Color.White.copy(alpha = 0.10f), CircleShape),
            )
            Row(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .padding(bottom = 5.dp)
                    .height(21.dp)
                    .clip(CircleShape)
                    .background(Color(0xD60B0C10))
                    .border(0.7.dp, Color.White.copy(alpha = 0.16f), CircleShape)
                    .padding(horizontal = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                Text(
                    text = "#${topArtist.position}",
                    fontSize = 10.5.sp,
                    fontWeight = FontWeight.Bold,
                    color = Color.White,
                )
                val (mark, tint) = when {
                    topArtist.position == 1u -> "★" to Color(0xFFFFDC4E)
                    topArtist.progress == "up" -> "▲" to Color(0xFF36C770)
                    topArtist.progress == "down" -> "▼" to Color(0xFFF05252)
                    else -> "·" to Color.White.copy(alpha = 0.55f)
                }
                Text(mark, fontSize = 9.sp, fontWeight = FontWeight.Bold, color = tint)
            }
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                text = topArtist.artist.name,
                fontSize = 14.sp,
                fontWeight = FontWeight.SemiBold,
                color = colors.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                textAlign = TextAlign.Center,
            )
            Text(
                text = formatListenHours(topArtist.seconds.toLong(), isEn),
                fontSize = 12.sp,
                color = colors.text3,
                maxLines = 1,
                textAlign = TextAlign.Center,
            )
        }
    }
}

@Composable
private fun NewPlaylistCard(onClick: () -> Unit) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    Column(
        modifier = Modifier
            .width(144.dp)
            .height(144.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(colors.chipFill)
            .clickable(onClick = onClick)
            .padding(14.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Box(
            modifier = Modifier
                .size(40.dp)
                .clip(CircleShape)
                .background(Color.White.copy(alpha = if (colors.isLight) 0.55f else 0.10f)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(GlintIcons.Add, null, tint = colors.text, modifier = Modifier.size(20.dp))
        }
        Spacer(Modifier.height(10.dp))
        Text(
            text = strings.createPlaylist,
            fontSize = 13.5.sp,
            fontWeight = FontWeight.SemiBold,
            color = colors.text2,
            textAlign = TextAlign.Center,
            maxLines = 2,
        )
    }
}

@Composable
private fun LikedHeroActionButton(
    icon: ImageVector,
    label: String,
    filled: Boolean,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(7.dp),
        modifier = Modifier
            .width(82.dp)
            .clickable {
                Haptics.light()
                onClick()
            },
    ) {
        Box(
            modifier = Modifier
                .size(56.dp)
                .clip(CircleShape)
                .background(if (filled) colors.solid else Color.White.copy(alpha = if (colors.isLight) 0.12f else 0.16f)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = icon,
                contentDescription = label,
                tint = if (filled) colors.onSolid else colors.text,
                modifier = Modifier.size(22.dp),
            )
        }
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall,
            color = colors.text.copy(alpha = 0.85f),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

private fun formatListenHours(seconds: Long, isEn: Boolean): String {
    val mins = (seconds / 60L).coerceAtLeast(1L)
    if (mins < 60L) {
        return if (isEn) "${mins}m" else "$mins мин"
    }
    val halfHours = ((seconds.toDouble() / 1800.0) + 0.5).toInt()
    val whole = halfHours / 2
    val hasHalf = (halfHours % 2) == 1 && whole < 10
    if (isEn) {
        return if (hasHalf) "$whole.5 h" else "$whole h"
    }
    if (hasHalf) {
        return "$whole,5 часа"
    }
    val mod10 = whole % 10
    val mod100 = whole % 100
    val unit = when {
        mod10 == 1 && mod100 != 11 -> "час"
        mod10 in 2..4 && mod100 !in 12..14 -> "часа"
        else -> "часов"
    }
    return "$whole $unit"
}
