package io.github.orphytype.glint.ui.screens.downloads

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
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.chrisbanes.haze.HazeState
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.model.FfiDownloadStatus
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.ui.components.CoverImage
import io.github.orphytype.glint.ui.components.GlintConfirmModal
import io.github.orphytype.glint.ui.components.GlintGenres
import io.github.orphytype.glint.ui.components.GlintSortBottomSheet
import io.github.orphytype.glint.ui.components.RuneSpinner
import io.github.orphytype.glint.ui.components.SortChoice
import io.github.orphytype.glint.ui.components.TrackRow
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.theme.GlintTheme

private enum class DownloadsTab {
    Queue,
    Albums,
    Singles,
    Artists,
    Tracks,
}

private enum class DlTrackSort {
    Original,
    Title,
    Artist,
    Duration,
}

private data class DlGroup(
    val key: String,
    val targetId: String?,
    val title: String,
    val subtitle: String,
    val coverUrl: String?,
    val round: Boolean,
    val tracks: List<FfiTrack>,
)

@Composable
fun DownloadsScreen(
    controller: GlintController,
    hazeState: HazeState,
    bottomPadding: PaddingValues,
    onBack: () -> Unit,
    onOpenAlbum: (String) -> Unit = {},
    onOpenArtist: (String) -> Unit = {},
    onOpenTrackMenu: (FfiTrack) -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val playback by controller.playback.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val activeCount by controller.activeDownloadsCount.collectAsState()

    val downloadedList = remember(downloads) { controller.downloadedTracks() }
    val stats = remember(downloads) { controller.cacheStats() }
    var tab by remember { mutableStateOf(if (activeCount > 0) DownloadsTab.Queue else DownloadsTab.Tracks) }
    var searchQuery by remember { mutableStateOf("") }
    var activeFilter by remember { mutableStateOf("") }
    var trackSort by remember { mutableStateOf(DlTrackSort.Original) }
    var sortSheetOpen by remember { mutableStateOf(false) }
    var confirmClearAll by remember { mutableStateOf(false) }

    val (albums, singles, artists) = remember(downloadedList) {
        val byAlbum = downloadedList.groupBy { it.albumId ?: it.albumTitle ?: it.id }
        val alGroups = mutableListOf<DlGroup>()
        val sgGroups = mutableListOf<DlGroup>()
        byAlbum.forEach { (k, list) ->
            val first = list.first()
            val title = first.albumTitle?.takeIf { it.isNotBlank() } ?: first.fullTitle
            val g = DlGroup(
                key = "al-$k",
                targetId = first.albumId,
                title = title,
                subtitle = "${first.artistsLine} · ${strings.tracksCount(list.size)}",
                coverUrl = first.coverUrl,
                round = false,
                tracks = list,
            )
            if (list.size <= 1) sgGroups.add(g) else alGroups.add(g)
        }
        val arGroups = downloadedList
            .groupBy { it.artistIds.firstOrNull() ?: it.artistsLine }
            .map { (k, list) ->
                val first = list.first()
                DlGroup(
                    key = "ar-$k",
                    targetId = first.artistIds.firstOrNull(),
                    title = first.artistsLine,
                    subtitle = strings.tracksCount(list.size),
                    coverUrl = first.artistCovers.firstOrNull() ?: first.coverUrl,
                    round = true,
                    tracks = list,
                )
            }
            .sortedByDescending { it.tracks.size }
        Triple(alGroups.sortedByDescending { it.tracks.size }, sgGroups, arGroups)
    }

    val activeItems = remember(downloads) {
        downloads.values.filter {
            it.status == FfiDownloadStatus.QUEUED ||
                it.status == FfiDownloadStatus.DOWNLOADING ||
                it.status == FfiDownloadStatus.FAILED
        }
    }
    val dlFilterChips = remember(downloadedList, strings.isEn) { GlintGenres.filterChips(downloadedList, strings.isEn) }
    val filteredTracks = remember(downloadedList, searchQuery, activeFilter, trackSort) {
        val q = searchQuery.trim().lowercase()
        val base = downloadedList.filter { t ->
            (activeFilter.isEmpty() || GlintGenres.trackMatchesFilter(t, activeFilter)) &&
                (q.isEmpty() || t.fullTitle.lowercase().contains(q) || t.artistsLine.lowercase().contains(q))
        }
        when (trackSort) {
            DlTrackSort.Original -> base
            DlTrackSort.Title -> base.sortedBy { it.fullTitle.lowercase() }
            DlTrackSort.Artist -> base.sortedBy { it.artistsLine.lowercase() }
            DlTrackSort.Duration -> base.sortedByDescending { it.durationMs }
        }
    }

    if (sortSheetOpen) {
        GlintSortBottomSheet(
            title = if (strings.isEn) "Sort tracks" else "Сортировка",
            options = listOf(
                SortChoice(DlTrackSort.Original, if (strings.isEn) "Default" else "По умолчанию"),
                SortChoice(DlTrackSort.Title, if (strings.isEn) "By title" else "По названию"),
                SortChoice(DlTrackSort.Artist, if (strings.isEn) "By artist" else "По исполнителю"),
                SortChoice(DlTrackSort.Duration, if (strings.isEn) "By duration" else "По длительности"),
            ),
            selected = trackSort,
            onSelect = { trackSort = it },
            onDismiss = { sortSheetOpen = false },
        )
    }

    if (confirmClearAll) {
        GlintConfirmModal(
            title = if (strings.isEn) "Clear all downloads?" else "Удалить все загрузки?",
            message = if (strings.isEn) {
                "All offline tracks will be removed from this device."
            } else {
                "Все скачанные треки будут удалены с устройства."
            },
            confirmLabel = if (strings.isEn) "Delete" else "Удалить",
            cancelLabel = strings.cancel,
            destructive = true,
            onConfirm = { controller.clearDownloads() },
            onDismiss = { confirmClearAll = false },
        )
    }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bg)
            .statusBarsPadding(),
        contentPadding = PaddingValues(top = 12.dp, bottom = bottomPadding.calculateBottomPadding() + 28.dp),
        verticalArrangement = Arrangement.spacedBy(0.dp),
    ) {
        item(key = "dl-header") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .padding(bottom = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(38.dp)
                        .clip(CircleShape)
                        .background(colors.chipFill)
                        .clickable {
                            Haptics.tick()
                            onBack()
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(GlintIcons.Back, null, tint = colors.text, modifier = Modifier.size(19.dp))
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text(strings.navDownloads, fontSize = 22.sp, fontWeight = FontWeight.Bold, color = colors.text)
                    val totalBytes = stats.downloadsAudioBytes.toLong() + stats.downloadsMetaBytes.toLong()
                    val summary = if (downloadedList.isEmpty()) {
                        if (strings.isEn) "Tracks saved for offline listening" else "Треки, сохранённые для прослушивания офлайн"
                    } else {
                        "${strings.tracksCount(downloadedList.size)} · ${formatDlSize(totalBytes, strings.isEn)}"
                    }
                    Text(
                        text = summary,
                        fontSize = 12.5.sp,
                        color = colors.text3,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                if (activeCount > 0) {
                    Box(
                        modifier = Modifier
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(colors.chipFill)
                            .clickable {
                                Haptics.medium()
                                controller.cancelDownloads()
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(GlintIcons.Close, strings.dlCancelAll, tint = Color(0xFFFF6B5E), modifier = Modifier.size(18.dp))
                    }
                }
                if (downloadedList.isNotEmpty()) {
                    Box(
                        modifier = Modifier
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(colors.chipFill)
                            .clickable {
                                Haptics.tick()
                                confirmClearAll = true
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(GlintIcons.Delete, null, tint = colors.text2, modifier = Modifier.size(18.dp))
                    }
                }
            }
        }

        item(key = "dl-tabs") {
            val tabs = listOf(
                Triple(DownloadsTab.Queue, strings.dlQueue, activeItems.size.takeIf { it > 0 }),
                Triple(DownloadsTab.Albums, strings.albums, albums.size.takeIf { it > 0 }),
                Triple(DownloadsTab.Singles, if (strings.isEn) "Singles" else "Синглы", singles.size.takeIf { it > 0 }),
                Triple(DownloadsTab.Artists, strings.artists, artists.size.takeIf { it > 0 }),
                Triple(DownloadsTab.Tracks, strings.tabTracks, downloadedList.size.takeIf { it > 0 }),
            )
            LazyRow(
                modifier = Modifier.padding(bottom = 12.dp),
                contentPadding = PaddingValues(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(tabs) { (t, label, count) ->
                    val on = t == tab
                    Row(
                        modifier = Modifier
                            .height(34.dp)
                            .clip(CircleShape)
                            .background(if (on) colors.solid else colors.chipFill)
                            .clickable {
                                Haptics.tick()
                                tab = t
                            }
                            .padding(horizontal = 14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(5.dp),
                    ) {
                        Text(label, fontSize = 13.5.sp, fontWeight = if (on) FontWeight.SemiBold else FontWeight.Medium, color = if (on) colors.onSolid else colors.text2)
                        if (count != null) {
                            Text(count.toString(), fontSize = 11.5.sp, color = if (on) colors.onSolid.copy(alpha = 0.72f) else colors.text3)
                        }
                    }
                }
            }
        }

        when (tab) {
            DownloadsTab.Queue -> {
                if (activeItems.isEmpty()) {
                    item(key = "dl-q-empty") {
                        Box(Modifier.fillMaxWidth().padding(vertical = 56.dp), contentAlignment = Alignment.Center) {
                            Text(
                                text = if (strings.isEn) "No active downloads" else "Активных загрузок нет",
                                style = MaterialTheme.typography.bodyMedium,
                                color = colors.text3,
                            )
                        }
                    }
                } else {
                    if (activeCount > 0) {
                        item(key = "dl-q-progress") {
                            val totalQ = (downloadedList.size + activeItems.size).coerceAtLeast(1)
                            val frac = (downloadedList.size.toFloat() / totalQ.toFloat()).coerceIn(0.04f, 1f)
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 16.dp)
                                    .padding(bottom = 10.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                                    Text(strings.downloading, fontSize = 12.5.sp, color = colors.text2)
                                    Text("${downloadedList.size} / $totalQ", fontSize = 12.sp, color = colors.text3)
                                }
                                Box(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .height(4.dp)
                                        .clip(CircleShape)
                                        .background(colors.chipFill),
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .fillMaxWidth(frac)
                                            .height(4.dp)
                                            .clip(CircleShape)
                                            .background(Color(0xFF3DD27F)),
                                    )
                                }
                            }
                        }
                    }
                    items(activeItems, key = { it.trackId }) { item ->
                        val isFailed = item.status == FfiDownloadStatus.FAILED
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 8.dp)
                                .height(60.dp)
                                .clip(RoundedCornerShape(12.dp))
                                .padding(horizontal = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(44.dp)
                                    .clip(RoundedCornerShape(10.dp))
                                    .background(colors.chipFill),
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(GlintIcons.Download, null, tint = if (isFailed) Color(0xFFF07C7C) else colors.text2, modifier = Modifier.size(18.dp))
                            }
                            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(item.trackId, fontSize = 15.sp, fontWeight = FontWeight.Medium, color = colors.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text(
                                    text = if (isFailed) (item.error ?: (if (strings.isEn) "Failed" else "Ошибка")) else strings.downloading,
                                    fontSize = 12.5.sp,
                                    color = if (isFailed) Color(0xFFF07C7C) else colors.text2,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            if (!isFailed) {
                                RuneSpinner(color = Color(0xFF3DD27F), size = 18.dp, strokeWidth = 2.dp)
                            }
                        }
                    }
                }
            }

            DownloadsTab.Albums, DownloadsTab.Singles, DownloadsTab.Artists -> {
                val list = when (tab) {
                    DownloadsTab.Albums -> albums
                    DownloadsTab.Singles -> singles
                    else -> artists
                }
                if (list.isEmpty()) {
                    item(key = "dl-grp-empty") {
                        Box(Modifier.fillMaxWidth().padding(vertical = 56.dp), contentAlignment = Alignment.Center) {
                            Text(strings.dlEmpty, style = MaterialTheme.typography.bodyMedium, color = colors.text3)
                        }
                    }
                } else {
                    items(list, key = { it.key }) { grp ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 8.dp)
                                .height(64.dp)
                                .clip(RoundedCornerShape(12.dp))
                                .clickable {
                                    Haptics.tick()
                                    val tid = grp.targetId
                                    if (!tid.isNullOrBlank()) {
                                        if (grp.round) onOpenArtist(tid) else onOpenAlbum(tid)
                                    } else {
                                        controller.playQueue(grp.tracks, 0, grp.title)
                                    }
                                }
                                .padding(horizontal = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            CoverImage(
                                url = grp.coverUrl,
                                contentDescription = grp.title,
                                shape = if (grp.round) CircleShape else RoundedCornerShape(10.dp),
                                decodePx = 144,
                                modifier = Modifier.size(48.dp),
                            )
                            Spacer(Modifier.width(12.dp))
                            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(grp.title, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = colors.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text(grp.subtitle, fontSize = 13.sp, color = colors.text2, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                            Box(
                                modifier = Modifier
                                    .size(36.dp)
                                    .clip(CircleShape)
                                    .clickable {
                                        Haptics.light()
                                        controller.playQueue(grp.tracks, 0, grp.title)
                                    },
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(GlintIcons.Play, strings.playAll, tint = colors.text2, modifier = Modifier.size(16.dp))
                            }
                            Box(
                                modifier = Modifier
                                    .size(36.dp)
                                    .clip(CircleShape)
                                    .clickable {
                                        Haptics.light()
                                        controller.deleteDownloads(grp.tracks)
                                    },
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(GlintIcons.Delete, null, tint = colors.text3, modifier = Modifier.size(16.dp))
                            }
                        }
                    }
                }
            }

            DownloadsTab.Tracks -> {
                if (downloadedList.isEmpty()) {
                    item(key = "dl-t-empty") {
                        Box(Modifier.fillMaxWidth().padding(vertical = 56.dp), contentAlignment = Alignment.Center) {
                            Text(strings.dlEmpty, style = MaterialTheme.typography.bodyMedium, color = colors.text3)
                        }
                    }
                } else {
                    item(key = "dl-tr-search") {
                        val sortActive = trackSort != DlTrackSort.Original
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp)
                                .padding(bottom = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Row(
                                modifier = Modifier
                                    .weight(1f)
                                    .height(42.dp)
                                    .clip(CircleShape)
                                    .background(colors.chipFill)
                                    .padding(horizontal = 14.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Icon(GlintIcons.Search, null, tint = colors.text3, modifier = Modifier.size(17.dp))
                                Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                                    if (searchQuery.isEmpty()) {
                                        Text(if (strings.isEn) "Search track" else "Поиск трека", fontSize = 14.sp, color = colors.text3)
                                    }
                                    BasicTextField(
                                        value = searchQuery,
                                        onValueChange = { searchQuery = it },
                                        singleLine = true,
                                        textStyle = TextStyle(color = colors.text, fontSize = 14.sp),
                                        cursorBrush = SolidColor(colors.accent),
                                        modifier = Modifier.fillMaxWidth(),
                                    )
                                }
                                if (searchQuery.isNotEmpty()) {
                                    Box(
                                        modifier = Modifier
                                            .size(24.dp)
                                            .clip(CircleShape)
                                            .clickable {
                                                Haptics.tick()
                                                searchQuery = ""
                                            },
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        Icon(GlintIcons.Close, null, tint = colors.text3, modifier = Modifier.size(15.dp))
                                    }
                                }
                            }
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
                                Icon(GlintIcons.Sort, null, tint = if (sortActive) colors.onSolid else colors.text2, modifier = Modifier.size(18.dp))
                            }
                        }
                    }
                    if (dlFilterChips.size > 1) {
                        item(key = "dl-tr-chips") {
                            val activePillBg = if (colors.isLight) Color(0xFFE3E4EA) else Color(0xFF282A30)
                            LazyRow(
                                modifier = Modifier.padding(bottom = 10.dp),
                                contentPadding = PaddingValues(horizontal = 16.dp),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                items(dlFilterChips, key = { (id, _) -> "dl-flt-$id" }) { (id, lbl) ->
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
                                        Text(lbl, fontSize = 13.5.sp, fontWeight = FontWeight.Medium, color = if (on) colors.text else colors.text2)
                                    }
                                }
                            }
                        }
                    }
                    items(filteredTracks.withIndex().toList(), key = { (i, t) -> "dt-$i-${t.id}" }) { (idx, track) ->
                        TrackRow(
                            track = track,
                            isCurrent = playback.current?.id == track.id,
                            isPlaying = playback.playing,
                            isLiked = likedTracks.contains(track.id),
                            isDownloaded = true,
                            showLikeIcon = false,
                            onClick = { controller.playQueue(filteredTracks, idx, strings.navDownloads) },
                            onMoreClick = { onOpenTrackMenu(track) },
                            modifier = Modifier.padding(horizontal = 6.dp),
                        )
                    }
                }
            }
        }
    }
}

private fun formatDlSize(bytes: Long, isEn: Boolean): String {
    val mb = 1024.0 * 1024.0
    val gb = mb * 1024.0
    val b = bytes.toDouble()
    val (num, unit) = when {
        b >= gb -> "%.1f".format(b / gb) to if (isEn) "GB" else "ГБ"
        else -> "%.1f".format(b / mb) to if (isEn) "MB" else "МБ"
    }
    return if (isEn) "$num $unit" else "${num.replace('.', ',')} $unit"
}
