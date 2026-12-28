package io.github.orphytype.glint.ui.screens.explore

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.chrisbanes.haze.HazeState
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.ui.components.CoverImage
import io.github.orphytype.glint.ui.components.ExploreSkeleton
import io.github.orphytype.glint.ui.components.GlintGlassIconButton
import io.github.orphytype.glint.ui.components.MediaCard
import io.github.orphytype.glint.ui.components.TrackRow
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.theme.GlintTheme
import io.github.orphytype.glint.model.FfiDownloadStatus
import io.github.orphytype.glint.model.FfiShelf
import io.github.orphytype.glint.model.FfiShelfItem
import io.github.orphytype.glint.model.FfiShelfKind
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.model.FfiWheelItem

@Composable
fun ExploreScreen(
    controller: GlintController,
    hazeState: HazeState,
    bottomPadding: PaddingValues,
    onOpenSettings: () -> Unit,
    onOpenAlbum: (String) -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenPlaylist: (Long, Long) -> Unit,
    onOpenMixCollection: (String, String) -> Unit,
    onOpenTrackMenu: (FfiTrack) -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val playback by controller.playback.collectAsState()
    val shelves by controller.homeShelves.collectAsState()
    val loading by controller.homeLoading.collectAsState()
    val wheelItems by controller.wheelItems.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val downloadedIds = remember(downloads) {
        downloads.values.filter { it.status == FfiDownloadStatus.DONE }.mapTo(HashSet()) { it.trackId }
    }
    val settings by controller.settings.collectAsState()
    val frost = if (settings.winterFx) 0.85f else 0f

    val orderedShelves = remember(shelves) {
        shelves.filter { it.items.isNotEmpty() }.sortedBy { s ->
            when (s.kind) {
                FfiShelfKind.MIXES -> 0
                FfiShelfKind.NEW_RELEASES -> 1
                FfiShelfKind.CHART -> 2
                FfiShelfKind.PERSONAL -> 3
                FfiShelfKind.EDITORIAL -> 4
                FfiShelfKind.CATALOG -> 5
            }
        }
    }

    val exploreWaves = remember(wheelItems) {
        wheelItems.filter { !it.controlAccent && !it.name.contains("Встряхнуть") }.take(14)
    }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding(),
        contentPadding = PaddingValues(top = 4.dp, bottom = bottomPadding.calculateBottomPadding() + 24.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        item(key = "ex-header") {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(52.dp)
                    .padding(horizontal = 16.dp),
                contentAlignment = Alignment.CenterStart,
            ) {
                Text(
                    text = if (strings.isEn) "Explore" else "Обзор",
                    fontSize = 26.sp,
                    fontWeight = FontWeight.ExtraBold,
                    letterSpacing = (-0.5).sp,
                    color = colors.text,
                )
            }
        }

        if (loading && orderedShelves.isEmpty()) {
            item(key = "ex-loading") {
                ExploreSkeleton()
            }
        }

        val firstEditorialIdx = orderedShelves.indexOfFirst {
            it.kind == FfiShelfKind.EDITORIAL || it.kind == FfiShelfKind.CATALOG
        }

        orderedShelves.forEachIndexed { idx, shelf ->
            if (idx == firstEditorialIdx && exploreWaves.isNotEmpty()) {
                item(key = "ex-waves", contentType = "waves") {
                    ExploreWavesShelf(
                        waves = exploreWaves,
                        title = strings.myWave,
                        onStartWave = { wv ->
                            controller.updateSettings { it.copy(wave = wv.key) }
                            controller.startWave(wv.key, wv.seeds, wv.name)
                        },
                    )
                }
            }
            item(key = "ex-sh-$idx-${shelf.kind}-${shelf.title}", contentType = shelf.kind.name) {
                ExploreShelfSection(
                    shelf = shelf,
                    isEn = strings.isEn,
                    currentTrackId = playback.current?.id,
                    isPlaying = playback.playing,
                    likedTracks = likedTracks,
                    downloads = downloadedIds,
                    onPlayTracks = { list, i, t -> controller.playQueue(list, i, t) },
                    onOpenAlbum = onOpenAlbum,
                    onOpenArtist = onOpenArtist,
                    onOpenPlaylist = onOpenPlaylist,
                    onOpenMixCollection = onOpenMixCollection,
                    onOpenTrackMenu = onOpenTrackMenu,
                )
            }
        }
        if (firstEditorialIdx < 0 && exploreWaves.isNotEmpty()) {
            item(key = "ex-waves", contentType = "waves") {
                ExploreWavesShelf(
                    waves = exploreWaves,
                    title = strings.myWave,
                    onStartWave = { wv ->
                        controller.updateSettings { it.copy(wave = wv.key) }
                        controller.startWave(wv.key, wv.seeds, wv.name)
                    },
                )
            }
        }
    }
}

@Composable
private fun ExploreWavesShelf(
    waves: List<FfiWheelItem>,
    title: String,
    onStartWave: (FfiWheelItem) -> Unit,
) {
    val colors = GlintTheme.colors
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Text(title, style = MaterialTheme.typography.headlineSmall, color = colors.text, modifier = Modifier.padding(horizontal = 16.dp))
        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            items(waves, key = { it.key }) { wv ->
                val tint = wv.color?.let { Color(it.r, it.g, it.b, 1f) } ?: colors.accent
                val topAlpha = if (colors.isLight) 0.18f else 0.26f
                val botAlpha = if (colors.isLight) 0.06f else 0.09f
                Column(
                    modifier = Modifier
                        .width(126.dp)
                        .height(102.dp)
                        .clip(RoundedCornerShape(22.dp))
                        .background(Brush.verticalGradient(listOf(tint.copy(alpha = topAlpha), tint.copy(alpha = botAlpha))))
                        .clickable {
                            Haptics.medium()
                            onStartWave(wv)
                        }
                        .padding(12.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.Center,
                ) {
                    if (!wv.coverUrl.isNullOrBlank()) {
                        CoverImage(
                            url = wv.coverUrl,
                            contentDescription = wv.name,
                            shape = if (wv.round) CircleShape else RoundedCornerShape(10.dp),
                            backgroundColor = if (wv.round) colors.surface3 else Color.Transparent,
                            modifier = Modifier.size(44.dp),
                        )
                    } else {
                        Icon(GlintIcons.Wave, null, tint = tint, modifier = Modifier.size(30.dp))
                    }
                    Spacer(Modifier.height(7.dp))
                    Text(
                        text = wv.name,
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = colors.text,
                        textAlign = TextAlign.Center,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        lineHeight = 15.sp,
                    )
                }
            }
        }
    }
}

@Composable
fun ExploreShelfSection(
    shelf: FfiShelf,
    isEn: Boolean,
    currentTrackId: String?,
    isPlaying: Boolean,
    likedTracks: Set<String>,
    downloads: Set<String>,
    onPlayTracks: (List<FfiTrack>, Int, String) -> Unit,
    onOpenAlbum: (String) -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenPlaylist: (Long, Long) -> Unit,
    onOpenMixCollection: (String, String) -> Unit,
    onOpenTrackMenu: (FfiTrack) -> Unit,
) {
    val colors = GlintTheme.colors
    if (shelf.items.isEmpty()) return

    val title = shelf.title?.takeIf { it.isNotBlank() } ?: defaultShelfTitle(shelf.kind, isEn)

    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.headlineSmall,
                    color = colors.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                shelf.subtitle?.takeIf { it.isNotBlank() }?.let { sub ->
                    Text(
                        text = sub,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.text2,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            val plUid = shelf.playlistUid
            val plKind = shelf.playlistKind
            if (plUid != null && plKind != null) {
                Row(
                    modifier = Modifier
                        .height(30.dp)
                        .clip(CircleShape)
                        .background(colors.chipFill)
                        .clickable {
                            Haptics.tick()
                            onOpenPlaylist(plUid, plKind)
                        }
                        .padding(start = 12.dp, end = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    Text(
                        text = if (isEn) "All" else "Все",
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.Medium,
                        color = colors.text2,
                    )
                    Icon(GlintIcons.ChevronRight, null, tint = colors.text3, modifier = Modifier.size(14.dp))
                }
            }
        }

        val allTracks = remember(shelf.items) {
            shelf.items.mapNotNull { (it as? FfiShelfItem.Track)?.item }
        }

        if (allTracks.size == shelf.items.size && allTracks.isNotEmpty()) {

            Column(
                modifier = Modifier.padding(horizontal = 8.dp),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                allTracks.take(6).forEachIndexed { idx, track ->
                    TrackRow(
                        track = track,
                        isCurrent = track.id == currentTrackId,
                        isPlaying = isPlaying,
                        isLiked = false,
                        isDownloaded = downloads.contains(track.id),
                        onClick = { onPlayTracks(allTracks, idx, title) },
                        onMoreClick = { onOpenTrackMenu(track) },
                        onOpenArtist = onOpenArtist,
                    )
                }
            }
        } else {
            LazyRow(
                contentPadding = PaddingValues(horizontal = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(
                    items = shelf.items.withIndex().toList(),
                    key = { (i, _) -> i },
                    contentType = { (_, item) -> item::class.simpleName },
                ) { (_, item) ->
                    when (item) {
                        is FfiShelfItem.Album -> MediaCard(
                            title = item.item.title,
                            subtitle = item.item.artistsLine.ifBlank { item.item.year?.toString() },
                            coverUrl = item.item.coverUrl,
                            onClick = { onOpenAlbum(item.item.id) },
                        )
                        is FfiShelfItem.Playlist -> MediaCard(
                            title = item.item.title,
                            subtitle = item.item.description ?: item.item.ownerName,
                            coverUrl = item.item.coverUrl,
                            onClick = { onOpenPlaylist(item.item.uid, item.item.kind) },
                        )
                        is FfiShelfItem.Artist -> MediaCard(
                            title = item.item.name,
                            subtitle = null,
                            coverUrl = item.item.coverUrl,
                            round = true,
                            width = 124.dp,
                            onClick = { onOpenArtist(item.item.id) },
                        )
                        is FfiShelfItem.Track -> MediaCard(
                            title = item.item.fullTitle,
                            subtitle = item.item.artistsLine,
                            coverUrl = item.item.coverUrl,
                            onClick = { onPlayTracks(listOf(item.item), 0, title) },
                        )
                        is FfiShelfItem.Mix -> {

                            val tint = parseHexOrNull(item.item.color) ?: colors.accent
                            Box(
                                modifier = Modifier
                                    .width(142.dp)
                                    .height(92.dp)
                                    .clip(RoundedCornerShape(18.dp))
                                    .background(tint.copy(alpha = 0.32f))
                                    .clickable {
                                        Haptics.tick()
                                        onOpenMixCollection(item.item.target, item.item.title)
                                    },
                            ) {
                                if (!item.item.coverUrl.isNullOrBlank()) {
                                    CoverImage(
                                        url = item.item.coverUrl,
                                        contentDescription = item.item.title,
                                        shape = RoundedCornerShape(18.dp),
                                        decodePx = 280,
                                        modifier = Modifier.fillMaxSize(),
                                    )
                                }
                                Box(
                                    modifier = Modifier
                                        .fillMaxSize()
                                        .background(
                                            Brush.verticalGradient(
                                                0.0f to Color.Black.copy(alpha = 0.04f),
                                                0.55f to Color.Black.copy(alpha = 0.22f),
                                                1.0f to Color.Black.copy(alpha = 0.70f),
                                            ),
                                        ),
                                )
                                Text(
                                    text = item.item.title,
                                    fontSize = 14.5.sp,
                                    fontWeight = FontWeight.Bold,
                                    letterSpacing = (-0.15).sp,
                                    lineHeight = 18.sp,
                                    color = Color.White,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier
                                        .align(Alignment.BottomStart)
                                        .padding(horizontal = 12.dp, vertical = 11.dp),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun defaultShelfTitle(kind: FfiShelfKind, isEn: Boolean): String = when (kind) {
    FfiShelfKind.MIXES -> if (isEn) "Collections" else "Подборки"
    FfiShelfKind.NEW_RELEASES -> if (isEn) "New releases" else "Новые релизы"
    FfiShelfKind.CHART -> if (isEn) "Chart" else "Чарт"
    FfiShelfKind.PERSONAL -> if (isEn) "Made for you" else "Для вас"
    FfiShelfKind.EDITORIAL -> if (isEn) "Editorial" else "Редакция"
    FfiShelfKind.CATALOG -> if (isEn) "Discover" else "Каталог"
}

private fun parseHexOrNull(hex: String?): Color? {
    val clean = hex?.trim()?.removePrefix("#") ?: return null
    if (clean.length != 6) return null
    val rgb = clean.toLongOrNull(16) ?: return null
    return Color(0xFF000000L or rgb)
}
