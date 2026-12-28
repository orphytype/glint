package io.github.orphytype.glint.ui.screens.search

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.ui.components.MediaCard
import io.github.orphytype.glint.ui.components.TrackBones
import io.github.orphytype.glint.ui.components.TrackRow
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.screens.explore.ExploreShelfSection
import io.github.orphytype.glint.ui.theme.GlintTheme
import io.github.orphytype.glint.ui.theme.OnestFontFamily
import kotlinx.coroutines.delay
import io.github.orphytype.glint.model.FfiDownloadStatus
import io.github.orphytype.glint.model.FfiSearchKind
import io.github.orphytype.glint.model.FfiSearchResult
import io.github.orphytype.glint.model.FfiShelfKind
import io.github.orphytype.glint.model.FfiTrack

private enum class SearchIdleTab {
    Popular,
    History,
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SearchScreen(
    controller: GlintController,
    bottomPadding: PaddingValues,
    onOpenAlbum: (String) -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenPlaylist: (Long, Long) -> Unit,
    onOpenMixCollection: (String, String) -> Unit,
    onOpenTrackMenu: (FfiTrack) -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val playback by controller.playback.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val downloadedIds = remember(downloads) {
        downloads.values.filter { it.status == FfiDownloadStatus.DONE }.mapTo(HashSet()) { it.trackId }
    }
    val settings by controller.settings.collectAsState()
    val homeShelves by controller.homeShelves.collectAsState()

    var query by rememberSaveable { mutableStateOf("") }
    var idleTab by remember { mutableStateOf(SearchIdleTab.Popular) }
    var kind by remember { mutableStateOf(FfiSearchKind.ALL) }
    var loading by remember { mutableStateOf(false) }
    var result by remember { mutableStateOf<FfiSearchResult?>(null) }

    LaunchedEffect(query, kind) {
        val trimmed = query.trim()
        if (trimmed.isEmpty()) {
            result = null
            loading = false
            return@LaunchedEffect
        }
        delay(240)
        loading = true
        result = runCatching { controller.fetchSearch(trimmed, kind) }.getOrNull()
        loading = false
        if (trimmed.length >= 2) {
            controller.updateSettings { s ->
                val nextHist = (listOf(trimmed) + s.searchHistory.filterNot { it.equals(trimmed, ignoreCase = true) }).take(12)
                s.copy(searchHistory = nextHist)
            }
        }
    }

    val popularShelves = remember(homeShelves) {
        homeShelves.filter { it.kind == FfiShelfKind.MIXES || it.kind == FfiShelfKind.EDITORIAL || it.kind == FfiShelfKind.CATALOG || it.kind == FfiShelfKind.CHART }
    }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding(),
        contentPadding = PaddingValues(top = 4.dp, bottom = bottomPadding.calculateBottomPadding() + 24.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {

        item(key = "search-header") {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(52.dp)
                    .padding(horizontal = 16.dp),
                contentAlignment = Alignment.CenterStart,
            ) {
                Text(
                    text = strings.navSearch,
                    fontSize = 26.sp,
                    fontWeight = FontWeight.ExtraBold,
                    letterSpacing = (-0.5).sp,
                    color = colors.text,
                )
            }
        }

        item(key = "search-bar") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .height(42.dp)
                    .clip(RoundedCornerShape(21.dp))
                    .background(colors.glassFill)
                    .padding(start = 14.dp, end = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Icon(GlintIcons.Search, null, tint = colors.text3, modifier = Modifier.size(18.dp))
                Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                    if (query.isEmpty()) {
                        Text(
                            text = strings.navSearch,
                            fontSize = 15.sp,
                            color = colors.text3,
                            maxLines = 1,
                        )
                    }
                    BasicTextField(
                        value = query,
                        onValueChange = { query = it },
                        singleLine = true,
                        textStyle = TextStyle(
                            fontFamily = OnestFontFamily,
                            fontSize = 15.sp,
                            color = colors.text,
                        ),
                        cursorBrush = SolidColor(colors.accent),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                        keyboardActions = KeyboardActions(onSearch = {}),
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                if (query.isNotEmpty()) {
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .background(colors.glassHover)
                            .clickable {
                                Haptics.tick()
                                query = ""
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(GlintIcons.Close, null, tint = colors.text2, modifier = Modifier.size(13.dp))
                    }
                }
            }
        }

        if (query.trim().isEmpty()) {

            item(key = "search-idle-tabs") {
                val activeFill = if (colors.isLight) colors.bg else Color.White.copy(alpha = 0.14f)
                Row(
                    modifier = Modifier
                        .padding(horizontal = 16.dp)
                        .clip(CircleShape)
                        .background(colors.chipFill)
                        .padding(3.dp),
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    listOf(
                        SearchIdleTab.Popular to (if (strings.isEn) "Popular" else "Популярное"),
                        SearchIdleTab.History to (if (strings.isEn) "History" else "История"),
                    ).forEach { (tab, label) ->
                        val selected = idleTab == tab
                        Box(
                            modifier = Modifier
                                .height(30.dp)
                                .clip(CircleShape)
                                .background(if (selected) activeFill else Color.Transparent)
                                .clickable {
                                    Haptics.tick()
                                    idleTab = tab
                                }
                                .padding(horizontal = 14.dp),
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
                }
            }

            if (idleTab == SearchIdleTab.Popular) {
                items(popularShelves.withIndex().toList(), key = { (i, s) -> "pop-$i-${s.title}" }) { (_, shelf) ->
                    ExploreShelfSection(
                        shelf = shelf,
                        isEn = strings.isEn,
                        currentTrackId = playback.current?.id,
                        isPlaying = playback.playing,
                        likedTracks = likedTracks,
                        downloads = downloadedIds,
                        onPlayTracks = { list, idx, t -> controller.playQueue(list, idx, t) },
                        onOpenAlbum = onOpenAlbum,
                        onOpenArtist = onOpenArtist,
                        onOpenPlaylist = onOpenPlaylist,
                        onOpenMixCollection = onOpenMixCollection,
                        onOpenTrackMenu = onOpenTrackMenu,
                    )
                }
            } else {
                if (settings.searchHistory.isEmpty()) {
                    item(key = "hist-empty") {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(vertical = 48.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = if (strings.isEn) "History is empty" else "История пока пуста",
                                style = MaterialTheme.typography.bodyMedium,
                                color = colors.text3,
                            )
                        }
                    }
                } else {
                    item(key = "search-history") {
                        Column(
                            modifier = Modifier.padding(horizontal = 16.dp),
                            verticalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(strings.searchHistory, style = MaterialTheme.typography.titleLarge, color = colors.text)
                                Box(
                                    modifier = Modifier
                                        .height(26.dp)
                                        .clip(CircleShape)
                                        .clickable {
                                            Haptics.tick()
                                            controller.updateSettings { it.copy(searchHistory = emptyList()) }
                                        }
                                        .padding(horizontal = 10.dp),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(strings.clearHistory, fontSize = 12.5.sp, color = colors.text2)
                                }
                            }
                            FlowRow(
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                settings.searchHistory.forEach { term ->
                                    Row(
                                        modifier = Modifier
                                            .height(34.dp)
                                            .clip(CircleShape)
                                            .background(colors.glassFill)
                                            .clickable {
                                                Haptics.tick()
                                                query = term
                                            }
                                            .padding(start = 13.dp, end = 8.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                                    ) {
                                        Text(term, fontSize = 13.sp, color = colors.text)
                                        Box(
                                            modifier = Modifier
                                                .size(18.dp)
                                                .clip(CircleShape)
                                                .clickable {
                                                    Haptics.tick()
                                                    controller.updateSettings { s ->
                                                        s.copy(searchHistory = s.searchHistory.filterNot { it == term })
                                                    }
                                                },
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            Icon(GlintIcons.Close, null, tint = colors.text3, modifier = Modifier.size(11.dp))
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {

            item(key = "search-tabs") {
                val res = result
                val tabs = listOf(
                    Triple(FfiSearchKind.ALL, strings.tabAll, null),
                    Triple(FfiSearchKind.TRACK, strings.tabTracks, res?.tracks?.size?.takeIf { it > 0 }),
                    Triple(FfiSearchKind.ARTIST, strings.tabArtists, res?.artists?.size?.takeIf { it > 0 }),
                    Triple(FfiSearchKind.ALBUM, strings.tabAlbums, res?.albums?.size?.takeIf { it > 0 }),
                    Triple(FfiSearchKind.PLAYLIST, strings.tabPlaylists, res?.playlists?.size?.takeIf { it > 0 }),
                )
                LazyRow(
                    contentPadding = PaddingValues(horizontal = 16.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    items(tabs) { (k, label, count) ->
                        val selected = k == kind
                        Row(
                            modifier = Modifier
                                .height(34.dp)
                                .clip(CircleShape)
                                .background(if (selected) colors.solid else colors.glassFill)
                                .clickable {
                                    Haptics.tick()
                                    kind = k
                                }
                                .padding(horizontal = 14.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(5.dp),
                        ) {
                            Text(
                                text = label,
                                fontSize = 13.5.sp,
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                                color = if (selected) colors.onSolid else colors.text2,
                            )
                            if (count != null) {
                                Text(
                                    text = count.toString(),
                                    fontSize = 11.5.sp,
                                    color = if (selected) colors.onSolid.copy(alpha = 0.72f) else colors.text3,
                                )
                            }
                        }
                    }
                }
            }

            if (loading) {
                item(key = "search-loading") {
                    TrackBones(count = 6, modifier = Modifier.padding(top = 8.dp))
                }
            } else {
                val res = result
                if (res == null || (res.tracks.isEmpty() && res.albums.isEmpty() && res.artists.isEmpty() && res.playlists.isEmpty())) {
                    item(key = "search-empty") {
                        Box(Modifier.fillMaxWidth().padding(44.dp), contentAlignment = Alignment.Center) {
                            Text(strings.nothingFound, color = colors.text3, style = MaterialTheme.typography.bodyLarge)
                        }
                    }
                } else {
                    if (res.artists.isNotEmpty()) {
                        item(key = "res-artists") {
                            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text(strings.tabArtists, style = MaterialTheme.typography.titleLarge, color = colors.text, modifier = Modifier.padding(horizontal = 16.dp))
                                LazyRow(contentPadding = PaddingValues(horizontal = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    items(res.artists, key = { it.id }) { artist ->
                                        MediaCard(artist.name, null, artist.coverUrl, round = true, width = 118.dp, onClick = { onOpenArtist(artist.id) })
                                    }
                                }
                            }
                        }
                    }
                    if (res.tracks.isNotEmpty()) {
                        item(key = "res-tracks-hdr") {
                            Text(strings.tabTracks, style = MaterialTheme.typography.titleLarge, color = colors.text, modifier = Modifier.padding(horizontal = 16.dp))
                        }
                        items(res.tracks.withIndex().toList(), key = { (i, t) -> "st-$i-${t.id}" }) { (idx, track) ->
                            TrackRow(
                                track = track,
                                isCurrent = playback.current?.id == track.id,
                                isPlaying = playback.playing,
                                isLiked = likedTracks.contains(track.id),
                                isDownloaded = downloadedIds.contains(track.id),
                                onClick = { controller.playQueue(res.tracks, idx, query) },
                                onMoreClick = { onOpenTrackMenu(track) },
                                onOpenArtist = onOpenArtist,
                                modifier = Modifier.padding(horizontal = 8.dp),
                            )
                        }
                    }
                    if (res.albums.isNotEmpty()) {
                        item(key = "res-albums") {
                            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text(strings.tabAlbums, style = MaterialTheme.typography.titleLarge, color = colors.text, modifier = Modifier.padding(horizontal = 16.dp))
                                LazyRow(contentPadding = PaddingValues(horizontal = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    items(res.albums, key = { it.id }) { album ->
                                        MediaCard(album.title, album.artistsLine, album.coverUrl, onClick = { onOpenAlbum(album.id) })
                                    }
                                }
                            }
                        }
                    }
                    if (res.playlists.isNotEmpty()) {
                        item(key = "res-playlists") {
                            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text(strings.tabPlaylists, style = MaterialTheme.typography.titleLarge, color = colors.text, modifier = Modifier.padding(horizontal = 16.dp))
                                LazyRow(contentPadding = PaddingValues(horizontal = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    items(res.playlists, key = { it.key }) { pl ->
                                        MediaCard(pl.title, pl.ownerName, pl.coverUrl, onClick = { onOpenPlaylist(pl.uid, pl.kind) })
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
