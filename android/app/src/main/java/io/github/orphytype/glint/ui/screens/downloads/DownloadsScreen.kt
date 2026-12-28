package io.github.orphytype.glint.ui.screens.downloads

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.togetherWith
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
import androidx.compose.runtime.LaunchedEffect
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
    Tracks,
    Albums,
    Artists,
    Queue,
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
    val queuedTracks by controller.queuedDownloadTracks.collectAsState()
    val batchTotal by controller.downloadProgressTotal.collectAsState()
    val batchDone by controller.downloadProgressDone.collectAsState()

    val downloadedList = remember(downloads) { controller.downloadedTracks().distinctBy { it.id } }
    val downloadedById = remember(downloadedList) { downloadedList.associateBy { it.id } }
    val stats = remember(downloads) { controller.cacheStats() }
    var tab by remember { mutableStateOf(DownloadsTab.Tracks) }
    var searchQuery by remember { mutableStateOf("") }
    var activeFilter by remember { mutableStateOf("") }
    var trackSort by remember { mutableStateOf(DlTrackSort.Original) }
    var sortSheetOpen by remember { mutableStateOf(false) }
    var confirmClearAll by remember { mutableStateOf(false) }
    var pendingDeleteGroup by remember { mutableStateOf<DlGroup?>(null) }

    val activeItems = remember(downloads) {
        val list = downloads.values
            .filter {
                it.status == FfiDownloadStatus.DOWNLOADING ||
                    it.status == FfiDownloadStatus.QUEUED ||
                    it.status == FfiDownloadStatus.FAILED
            }
            .distinctBy { it.trackId }
        val activeFirst = list.filter { it.status != FfiDownloadStatus.FAILED }
        val failedLast = list.filter { it.status == FfiDownloadStatus.FAILED }
        activeFirst + failedLast
    }
    val failedCount = remember(activeItems) { activeItems.count { it.status == FfiDownloadStatus.FAILED } }
    val runningCount = activeItems.size - failedCount

    LaunchedEffect(activeItems.isEmpty()) {
        if (activeItems.isEmpty() && tab == DownloadsTab.Queue) {
            tab = DownloadsTab.Tracks
        }
    }

    val (albums, artists) = remember(downloadedList, strings.isEn) {
        val byAlbum = linkedMapOf<String, MutableList<FfiTrack>>()
        for (track in downloadedList) {
            val key = track.albumId?.takeIf { it.isNotBlank() }
                ?: "${track.albumTitle?.trim()?.lowercase().orEmpty()}::${track.artistsLine.trim().lowercase()}"
            byAlbum.getOrPut(key) { mutableListOf() }.add(track)
        }
        val alGroups = byAlbum.entries.map { (k, rawList) ->
            val list = rawList.distinctBy { it.id }
            val first = list.first()
            val title = first.albumTitle?.takeIf { it.isNotBlank() } ?: first.fullTitle
            val totalSecs = list.sumOf { it.durationMs.toLong() } / 1000L
            val sub = buildString {
                append(first.artistsLine)
                append(" · ")
                append(strings.tracksCount(list.size))
                if (totalSecs >= 60L) {
                    append(" · ")
                    append(formatDlDuration(totalSecs, strings.isEn))
                }
            }
            DlGroup(
                key = "al-$k",
                targetId = first.albumId,
                title = title,
                subtitle = sub,
                coverUrl = first.coverUrl,
                round = false,
                tracks = list,
            )
        }.sortedWith(compareByDescending<DlGroup> { it.tracks.size }.thenBy { it.title.lowercase() })

        val byArtist = linkedMapOf<String, MutableList<FfiTrack>>()
        for (track in downloadedList) {
            val key = track.artistIds.firstOrNull()?.takeIf { it.isNotBlank() }
                ?: track.artistsLine.trim().lowercase()
            byArtist.getOrPut(key) { mutableListOf() }.add(track)
        }
        val arGroups = byArtist.entries.map { (k, rawList) ->
            val list = rawList.distinctBy { it.id }
            val first = list.first()
            val totalSecs = list.sumOf { it.durationMs.toLong() } / 1000L
            val sub = buildString {
                append(strings.tracksCount(list.size))
                if (totalSecs >= 60L) {
                    append(" · ")
                    append(formatDlDuration(totalSecs, strings.isEn))
                }
            }
            DlGroup(
                key = "ar-$k",
                targetId = first.artistIds.firstOrNull(),
                title = first.artistsLine,
                subtitle = sub,
                coverUrl = first.artistCovers.firstOrNull() ?: first.coverUrl,
                round = true,
                tracks = list,
            )
        }.sortedWith(compareByDescending<DlGroup> { it.tracks.size }.thenBy { it.title.lowercase() })

        alGroups to arGroups
    }

    val dlFilterChips = remember(downloadedList, strings.isEn) { GlintGenres.filterChips(downloadedList, strings.isEn) }
    val filteredTracks = remember(downloadedList, searchQuery, activeFilter, trackSort) {
        val q = searchQuery.trim().lowercase()
        val base = downloadedList.filter { t ->
            (activeFilter.isEmpty() || GlintGenres.trackMatchesFilter(t, activeFilter)) &&
                (q.isEmpty() || t.fullTitle.lowercase().contains(q) || t.artistsLine.lowercase().contains(q) || (t.albumTitle?.lowercase()?.contains(q) == true))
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
                SortChoice(DlTrackSort.Original, if (strings.isEn) "Recently added" else "По дате добавления"),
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

    pendingDeleteGroup?.let { grp ->
        GlintConfirmModal(
            title = if (strings.isEn) "Remove offline copy?" else "Удалить из загрузок?",
            message = if (strings.isEn) {
                "Delete ${strings.tracksCount(grp.tracks.size)} from \"${grp.title}\" off this device?"
            } else {
                "Удалить ${strings.tracksCount(grp.tracks.size)} из «${grp.title}» с устройства?"
            },
            confirmLabel = if (strings.isEn) "Delete" else "Удалить",
            cancelLabel = strings.cancel,
            destructive = true,
            onConfirm = { controller.deleteDownloads(grp.tracks) },
            onDismiss = { pendingDeleteGroup = null },
        )
    }

    val totalDurationSecs = remember(downloadedList) { downloadedList.sumOf { it.durationMs.toLong() } / 1000L }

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
                        buildString {
                            append(strings.tracksCount(downloadedList.size))
                            append(" · ")
                            append(formatDlSize(totalBytes, strings.isEn))
                            if (totalDurationSecs >= 60L) {
                                append(" · ")
                                append(formatDlDuration(totalDurationSecs, strings.isEn))
                            }
                        }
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

        if (downloadedList.isNotEmpty()) {
            item(key = "dl-play-actions") {
                val playPool = if (tab == DownloadsTab.Tracks && filteredTracks.isNotEmpty()) filteredTracks else downloadedList
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp)
                        .padding(bottom = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Row(
                        modifier = Modifier
                            .weight(1f)
                            .height(42.dp)
                            .clip(CircleShape)
                            .background(colors.solid)
                            .clickable {
                                Haptics.light()
                                controller.playQueue(playPool, 0, strings.navDownloads)
                            },
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.Center,
                    ) {
                        Icon(GlintIcons.Play, null, tint = colors.onSolid, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(7.dp))
                        Text(
                            text = strings.playAll,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = colors.onSolid,
                        )
                    }
                    Row(
                        modifier = Modifier
                            .weight(1f)
                            .height(42.dp)
                            .clip(CircleShape)
                            .background(colors.chipFill)
                            .clickable {
                                Haptics.light()
                                controller.playQueue(playPool.shuffled(), 0, strings.navDownloads)
                            },
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.Center,
                    ) {
                        Icon(GlintIcons.Shuffle, null, tint = colors.text, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(7.dp))
                        Text(
                            text = if (strings.isEn) "Shuffle" else "Перемешать",
                            fontSize = 14.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = colors.text,
                        )
                    }
                }
            }
        }

        if (activeItems.isNotEmpty() && tab != DownloadsTab.Queue) {
            item(key = "dl-active-banner") {
                val totalQ = batchTotal.coerceAtLeast(batchDone + runningCount).coerceAtLeast(1)
                val doneQ = batchDone.coerceAtMost(totalQ)
                val targetFrac = if (runningCount > 0) (doneQ.toFloat() / totalQ.toFloat()).coerceIn(0.05f, 1f) else 1f
                val animFrac by animateFloatAsState(
                    targetValue = targetFrac,
                    animationSpec = spring(dampingRatio = Spring.DampingRatioNoBouncy, stiffness = Spring.StiffnessMediumLow),
                    label = "dlBannerProgress",
                )
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp)
                        .padding(bottom = 12.dp)
                        .clip(RoundedCornerShape(16.dp))
                        .background(colors.chipFill)
                        .clickable {
                            Haptics.tick()
                            tab = DownloadsTab.Queue
                        }
                        .padding(horizontal = 14.dp, vertical = 12.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        if (runningCount > 0) {
                            RuneSpinner(color = Color(0xFF3DD27F), size = 18.dp, strokeWidth = 2.dp)
                        } else {
                            Icon(GlintIcons.Info, null, tint = Color(0xFFF07C7C), modifier = Modifier.size(18.dp))
                        }
                        Column(modifier = Modifier.weight(1f)) {
                            val titleText = if (runningCount > 0) {
                                if (strings.isEn) "Downloading $doneQ of $totalQ" else "Скачивается $doneQ из $totalQ"
                            } else {
                                if (strings.isEn) "Failed downloads: $failedCount" else "Ошибки загрузки: $failedCount"
                            }
                            Text(titleText, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold, color = colors.text)
                            val subText = if (failedCount > 0 && runningCount > 0) {
                                if (strings.isEn) "Failed: $failedCount · Tap to open queue" else "Ошибок: $failedCount · Открыть очередь"
                            } else {
                                if (strings.isEn) "Tap to manage queue" else "Нажмите, чтобы открыть очередь"
                            }
                            Text(subText, fontSize = 12.sp, color = colors.text3)
                        }
                        if (failedCount > 0) {
                            Box(
                                modifier = Modifier
                                    .height(30.dp)
                                    .clip(CircleShape)
                                    .background(Color(0xFF3DD27F).copy(alpha = 0.16f))
                                    .clickable {
                                        Haptics.light()
                                        controller.retryAllFailedDownloads()
                                    }
                                    .padding(horizontal = 11.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = if (strings.isEn) "Retry" else "Повторить",
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = Color(0xFF3DD27F),
                                )
                            }
                        }
                    }
                    if (runningCount > 0) {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(3.5.dp)
                                .clip(CircleShape)
                                .background(if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.10f)),
                        ) {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth(animFrac)
                                    .height(3.5.dp)
                                    .clip(CircleShape)
                                    .background(Color(0xFF3DD27F)),
                            )
                        }
                    }
                }
            }
        }

        item(key = "dl-tabs") {
            val tabs = buildList {
                add(Triple(DownloadsTab.Tracks, strings.tabTracks, downloadedList.size.takeIf { it > 0 }))
                add(Triple(DownloadsTab.Albums, strings.albums, albums.size.takeIf { it > 0 }))
                add(Triple(DownloadsTab.Artists, strings.artists, artists.size.takeIf { it > 0 }))
                if (activeItems.isNotEmpty()) {
                    add(Triple(DownloadsTab.Queue, strings.dlQueue, activeItems.size))
                }
            }
            LazyRow(
                modifier = Modifier.padding(bottom = 12.dp),
                contentPadding = PaddingValues(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(tabs, key = { it.first.name }) { (t, label, count) ->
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
                        if (t == DownloadsTab.Queue && runningCount > 0) {
                            RuneSpinner(
                                color = if (on) colors.onSolid else Color(0xFF3DD27F),
                                size = 12.dp,
                                strokeWidth = 1.6.dp,
                            )
                        }
                        Text(
                            text = label,
                            fontSize = 13.5.sp,
                            fontWeight = if (on) FontWeight.SemiBold else FontWeight.Medium,
                            color = if (on) colors.onSolid else colors.text2,
                        )
                        if (count != null) {
                            Text(
                                text = count.toString(),
                                fontSize = 11.5.sp,
                                color = if (on) colors.onSolid.copy(alpha = 0.72f) else colors.text3,
                            )
                        }
                    }
                }
            }
        }

        when (tab) {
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
                                        Text(if (strings.isEn) "Search downloads" else "Поиск в загрузках", fontSize = 14.sp, color = colors.text3)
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
                    if (filteredTracks.isEmpty()) {
                        item(key = "dl-tr-no-match") {
                            Box(Modifier.fillMaxWidth().padding(vertical = 48.dp), contentAlignment = Alignment.Center) {
                                Text(
                                    text = if (strings.isEn) "Nothing found" else "Ничего не найдено",
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = colors.text3,
                                )
                            }
                        }
                    } else {
                        items(filteredTracks.withIndex().toList(), key = { (_, t) -> "dt-${t.id}" }) { (idx, track) ->
                            TrackRow(
                                track = track,
                                isCurrent = playback.current?.id == track.id,
                                isPlaying = playback.playing,
                                isLiked = likedTracks.contains(track.id),
                                isDownloaded = true,
                                showLikeIcon = false,
                                onClick = { controller.playQueue(filteredTracks, idx, strings.navDownloads) },
                                onMoreClick = { onOpenTrackMenu(track) },
                                onOpenArtist = onOpenArtist,
                                modifier = Modifier.padding(horizontal = 6.dp),
                            )
                        }
                    }
                }
            }

            DownloadsTab.Albums, DownloadsTab.Artists -> {
                val list = if (tab == DownloadsTab.Albums) albums else artists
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
                                .height(66.dp)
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
                                        Haptics.tick()
                                        pendingDeleteGroup = grp
                                    },
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(GlintIcons.Delete, null, tint = colors.text3, modifier = Modifier.size(16.dp))
                            }
                        }
                    }
                }
            }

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
                    item(key = "dl-q-controls") {
                        val totalQ = batchTotal.coerceAtLeast(batchDone + runningCount).coerceAtLeast(1)
                        val doneQ = batchDone.coerceAtMost(totalQ)
                        val targetFrac = if (runningCount > 0) (doneQ.toFloat() / totalQ.toFloat()).coerceIn(0.04f, 1f) else 1f
                        val animFrac by animateFloatAsState(
                            targetValue = targetFrac,
                            animationSpec = spring(dampingRatio = Spring.DampingRatioNoBouncy, stiffness = Spring.StiffnessMediumLow),
                            label = "dlQueueBar",
                        )
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp)
                                .padding(bottom = 12.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            if (runningCount > 0) {
                                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                    Text(strings.downloading, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = colors.text2)
                                    Text("$doneQ / $totalQ", fontSize = 12.5.sp, color = colors.text3)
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
                                            .fillMaxWidth(animFrac)
                                            .height(4.dp)
                                            .clip(CircleShape)
                                            .background(Color(0xFF3DD27F)),
                                    )
                                }
                            }
                            if (failedCount > 0 || runningCount > 0) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    if (failedCount > 0) {
                                        Row(
                                            modifier = Modifier
                                                .weight(1f)
                                                .height(36.dp)
                                                .clip(CircleShape)
                                                .background(Color(0xFF3DD27F).copy(alpha = 0.16f))
                                                .clickable {
                                                    Haptics.light()
                                                    controller.retryAllFailedDownloads()
                                                },
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.Center,
                                        ) {
                                            Icon(GlintIcons.Download, null, tint = Color(0xFF3DD27F), modifier = Modifier.size(15.dp))
                                            Spacer(Modifier.width(6.dp))
                                            Text(
                                                text = if (strings.isEn) "Retry failed ($failedCount)" else "Повторить ($failedCount)",
                                                fontSize = 13.sp,
                                                fontWeight = FontWeight.SemiBold,
                                                color = Color(0xFF3DD27F),
                                            )
                                        }
                                    }
                                    if (runningCount > 0) {
                                        Row(
                                            modifier = Modifier
                                                .weight(1f)
                                                .height(36.dp)
                                                .clip(CircleShape)
                                                .background(Color(0xFFFF6B5E).copy(alpha = 0.14f))
                                                .clickable {
                                                    Haptics.medium()
                                                    controller.cancelDownloads()
                                                },
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.Center,
                                        ) {
                                            Icon(GlintIcons.Close, null, tint = Color(0xFFFF6B5E), modifier = Modifier.size(15.dp))
                                            Spacer(Modifier.width(6.dp))
                                            Text(
                                                text = strings.dlCancelAll,
                                                fontSize = 13.sp,
                                                fontWeight = FontWeight.SemiBold,
                                                color = Color(0xFFFF6B5E),
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }

                    items(activeItems, key = { "q-${it.trackId}" }) { item ->
                        val isFailed = item.status == FfiDownloadStatus.FAILED
                        val isQueued = item.status == FfiDownloadStatus.QUEUED
                        val meta = queuedTracks[item.trackId] ?: downloadedById[item.trackId]
                        val title = meta?.fullTitle ?: (if (strings.isEn) "Track #${item.trackId}" else "Трек #${item.trackId}")
                        val statusText = when {
                            isFailed -> item.error ?: (if (strings.isEn) "Download error" else "Ошибка загрузки")
                            isQueued -> if (strings.isEn) "In queue" else "В очереди"
                            else -> strings.downloading
                        }
                        val sub = if (meta != null && meta.artistsLine.isNotBlank()) {
                            "${meta.artistsLine} · $statusText"
                        } else {
                            statusText
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 8.dp)
                                .height(64.dp)
                                .clip(RoundedCornerShape(12.dp))
                                .padding(horizontal = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            if (meta?.coverUrl != null) {
                                CoverImage(
                                    url = meta.coverUrl,
                                    contentDescription = title,
                                    shape = RoundedCornerShape(10.dp),
                                    decodePx = 128,
                                    modifier = Modifier.size(46.dp),
                                )
                            } else {
                                Box(
                                    modifier = Modifier
                                        .size(46.dp)
                                        .clip(RoundedCornerShape(10.dp))
                                        .background(colors.chipFill),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Icon(
                                        GlintIcons.Download,
                                        null,
                                        tint = if (isFailed) Color(0xFFF07C7C) else colors.text2,
                                        modifier = Modifier.size(18.dp),
                                    )
                                }
                            }
                            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(
                                    text = title,
                                    fontSize = 15.sp,
                                    fontWeight = FontWeight.Medium,
                                    color = colors.text,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = sub,
                                    fontSize = 12.5.sp,
                                    color = if (isFailed) Color(0xFFF07C7C) else colors.text2,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            if (isFailed) {
                                Box(
                                    modifier = Modifier
                                        .size(34.dp)
                                        .clip(CircleShape)
                                        .background(Color(0xFF3DD27F).copy(alpha = 0.14f))
                                        .clickable {
                                            Haptics.light()
                                            controller.retryDownload(item.trackId)
                                        },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Icon(GlintIcons.Download, null, tint = Color(0xFF3DD27F), modifier = Modifier.size(16.dp))
                                }
                            } else {
                                RuneSpinner(color = Color(0xFF3DD27F), size = 18.dp, strokeWidth = 2.dp)
                            }
                            Box(
                                modifier = Modifier
                                    .size(34.dp)
                                    .clip(CircleShape)
                                    .clickable {
                                        Haptics.tick()
                                        controller.cancelSingleDownload(item.trackId)
                                    },
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(GlintIcons.Close, null, tint = colors.text3, modifier = Modifier.size(16.dp))
                            }
                        }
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

private fun formatDlDuration(secs: Long, isEn: Boolean): String {
    val totalMin = (secs / 60L).coerceAtLeast(1L)
    val h = totalMin / 60L
    val m = totalMin % 60L
    return when {
        h > 0L && m > 0L -> if (isEn) "${h}h ${m}m" else "${h} ч ${m} мин"
        h > 0L -> if (isEn) "${h}h" else "${h} ч"
        else -> if (isEn) "${m}m" else "${m} мин"
    }
}
