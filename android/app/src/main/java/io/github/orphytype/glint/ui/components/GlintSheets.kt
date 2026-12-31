package io.github.orphytype.glint.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.model.FfiPlaylist
import io.github.orphytype.glint.model.FfiQuality
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.model.FfiWavePreset
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.theme.GlintTheme

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun GlintBottomSheet(
    onDismiss: () -> Unit,
    scrollable: Boolean = false,
    content: @Composable ColumnScope.() -> Unit,
) {
    val colors = GlintTheme.colors
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val sheetBg = if (colors.isLight) Color(0xFFF6F6F9) else Color(0xFF14151A)

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = sheetBg,
        contentColor = colors.text,
        scrimColor = Color.Black.copy(alpha = 0.62f),
        shape = RoundedCornerShape(topStart = 28.dp, topEnd = 28.dp),
        dragHandle = {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 10.dp, bottom = 6.dp),
                contentAlignment = Alignment.Center,
            ) {
                Box(
                    modifier = Modifier
                        .size(width = 36.dp, height = 4.dp)
                        .clip(CircleShape)
                        .background(if (colors.isLight) Color.Black.copy(alpha = 0.16f) else Color.White.copy(alpha = 0.20f)),
                )
            }
        },
    ) {
        val mod = Modifier
            .fillMaxWidth()
            .then(if (scrollable) Modifier.verticalScroll(rememberScrollState()) else Modifier)
            .navigationBarsPadding()
            .padding(horizontal = 16.dp)
            .padding(top = 4.dp, bottom = 18.dp)
        Column(
            modifier = mod,
            verticalArrangement = Arrangement.spacedBy(12.dp),
            content = content,
        )
    }
}

@Composable
fun GlintSheetGroup(
    title: String? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val colors = GlintTheme.colors
    val cardBg = if (colors.isLight) Color.White else Color.White.copy(alpha = 0.055f)
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        if (!title.isNullOrBlank()) {
            Text(
                text = title,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                letterSpacing = 0.2.sp,
                color = colors.text3,
                modifier = Modifier.padding(start = 12.dp),
            )
        }
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(18.dp))
                .background(cardBg),
            content = content,
        )
    }
}

@Composable
fun GlintSheetDivider() {
    HorizontalDivider(
        modifier = Modifier.padding(start = 60.dp, end = 14.dp),
        thickness = 0.5.dp,
        color = GlintTheme.colors.blockSep,
    )
}

@Composable
fun GlintSheetRow(
    icon: ImageVector,
    label: String,
    subtitle: String? = null,
    detail: String? = null,
    selected: Boolean = false,
    destructive: Boolean = false,
    iconTint: Color? = null,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    val fg = when {
        destructive -> Color(0xFFFF6B5E)
        else -> colors.text
    }
    val badgeBg = when {
        destructive -> Color(0xFFFF5C5C).copy(alpha = 0.13f)
        selected -> colors.solid.copy(alpha = if (colors.isLight) 0.12f else 0.16f)
        else -> colors.chipFill
    }
    val tint = iconTint ?: when {
        destructive -> Color(0xFFFF6B5E)
        selected -> colors.text
        else -> colors.text2
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable {
                Haptics.tick()
                onClick()
            }
            .padding(horizontal = 14.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(badgeBg),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, null, tint = tint, modifier = Modifier.size(18.dp))
        }
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
            Text(
                text = label,
                fontSize = 15.sp,
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                color = fg,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (!subtitle.isNullOrBlank()) {
                Text(
                    text = subtitle,
                    fontSize = 12.5.sp,
                    color = colors.text2,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        if (!detail.isNullOrBlank()) {
            Text(
                text = detail,
                fontSize = 12.5.sp,
                color = if (selected) colors.text2 else colors.text3,
            )
        }
        if (selected) {
            Box(
                modifier = Modifier
                    .size(22.dp)
                    .clip(CircleShape)
                    .background(colors.solid),
                contentAlignment = Alignment.Center,
            ) {
                Icon(GlintIcons.Check, null, tint = colors.onSolid, modifier = Modifier.size(13.dp))
            }
        }
    }
}

@Composable
fun GlintSheetHeader(
    title: String,
    subtitle: String? = null,
    coverUrl: String? = null,
    roundCover: Boolean = false,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (coverUrl != null) {
            CoverImage(
                url = coverUrl,
                contentDescription = title,
                shape = if (roundCover) CircleShape else RoundedCornerShape(12.dp),
                decodePx = 144,
                modifier = Modifier.size(48.dp),
            )
        }
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = title,
                fontSize = 17.5.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = (-0.3).sp,
                color = colors.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (!subtitle.isNullOrBlank()) {
                Text(
                    text = subtitle,
                    fontSize = 13.sp,
                    color = colors.text2,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

data class SortChoice<T>(
    val value: T,
    val label: String,
    val icon: ImageVector = GlintIcons.Sort,
)

@Composable
fun <T> GlintSortBottomSheet(
    title: String,
    options: List<SortChoice<T>>,
    selected: T,
    onSelect: (T) -> Unit,
    onDismiss: () -> Unit,
) {
    GlintBottomSheet(onDismiss = onDismiss) {
        GlintSheetHeader(title = title)
        GlintSheetGroup {
            options.forEachIndexed { idx, opt ->
                if (idx > 0) GlintSheetDivider()
                GlintSheetRow(
                    icon = opt.icon,
                    label = opt.label,
                    selected = opt.value == selected,
                    onClick = {
                        onSelect(opt.value)
                        onDismiss()
                    },
                )
            }
        }
    }
}

@Composable
fun GlintInputModal(
    title: String,
    subtitle: String? = null,
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String,
    confirmLabel: String,
    cancelLabel: String,
    confirmEnabled: Boolean = value.trim().isNotEmpty(),
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = GlintTheme.colors
    val dialogBg = if (colors.isLight) Color(0xFFF8F8FB) else Color(0xFF17181E)
    val borderCol = if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.11f)
    val focusRequester = remember { FocusRequester() }

    LaunchedEffect(Unit) {
        runCatching { focusRequester.requestFocus() }
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 24.dp)
                .clip(RoundedCornerShape(26.dp))
                .background(dialogBg)
                .border(0.8.dp, borderCol, RoundedCornerShape(26.dp))
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    text = title,
                    fontSize = 19.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = (-0.3).sp,
                    color = colors.text,
                )
                if (!subtitle.isNullOrBlank()) {
                    Text(
                        text = subtitle,
                        fontSize = 13.sp,
                        lineHeight = 18.sp,
                        color = colors.text2,
                    )
                }
            }

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(48.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(colors.chipFill)
                    .border(0.8.dp, borderCol, RoundedCornerShape(14.dp))
                    .padding(horizontal = 14.dp),
                contentAlignment = Alignment.CenterStart,
            ) {
                if (value.isEmpty()) {
                    Text(
                        text = placeholder,
                        fontSize = 15.sp,
                        color = colors.text3,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                BasicTextField(
                    value = value,
                    onValueChange = onValueChange,
                    singleLine = true,
                    textStyle = TextStyle(
                        color = colors.text,
                        fontSize = 15.sp,
                        fontWeight = FontWeight.Medium,
                    ),
                    cursorBrush = SolidColor(colors.text),
                    modifier = Modifier
                        .fillMaxWidth()
                        .focusRequester(focusRequester),
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .height(44.dp)
                        .clip(CircleShape)
                        .background(colors.chipFill)
                        .clickable {
                            Haptics.tick()
                            onDismiss()
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = cancelLabel,
                        fontSize = 14.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = colors.text2,
                    )
                }
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .height(44.dp)
                        .clip(CircleShape)
                        .background(if (confirmEnabled) colors.solid else colors.chipFill.copy(alpha = 0.6f))
                        .clickable(enabled = confirmEnabled) {
                            Haptics.light()
                            onConfirm()
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = confirmLabel,
                        fontSize = 14.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = if (confirmEnabled) colors.onSolid else colors.text3,
                    )
                }
            }
        }
    }
}

@Composable
fun GlintConfirmModal(
    title: String,
    message: String,
    confirmLabel: String,
    cancelLabel: String,
    destructive: Boolean = true,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = GlintTheme.colors
    val dialogBg = if (colors.isLight) Color(0xFFF8F8FB) else Color(0xFF17181E)
    val borderCol = if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.11f)
    val confirmBg = if (destructive) Color(0xFFE5484D) else colors.solid
    val confirmFg = if (destructive) Color.White else colors.onSolid

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 24.dp)
                .clip(RoundedCornerShape(26.dp))
                .background(dialogBg)
                .border(0.8.dp, borderCol, RoundedCornerShape(26.dp))
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(
                    text = title,
                    fontSize = 19.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = (-0.3).sp,
                    color = colors.text,
                )
                Text(
                    text = message,
                    fontSize = 13.5.sp,
                    lineHeight = 19.sp,
                    color = colors.text2,
                )
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .height(44.dp)
                        .clip(CircleShape)
                        .background(colors.chipFill)
                        .clickable {
                            Haptics.tick()
                            onDismiss()
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(cancelLabel, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = colors.text2)
                }
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .height(44.dp)
                        .clip(CircleShape)
                        .background(confirmBg)
                        .clickable {
                            Haptics.heavy()
                            onConfirm()
                            onDismiss()
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(confirmLabel, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = confirmFg)
                }
            }
        }
    }
}

@Composable
fun TrackActionsBottomSheet(
    track: FfiTrack,
    isLiked: Boolean,
    isDownloaded: Boolean,
    onDismiss: () -> Unit,
    onPlayNext: () -> Unit,
    onAddToQueue: () -> Unit,
    onToggleLike: () -> Unit,
    onDislike: () -> Unit,
    onToggleDownload: () -> Unit,
    onStartTrackWave: () -> Unit,
    onAddToPlaylist: () -> Unit,
    onGoToArtist: (() -> Unit)?,
    onGoToAlbum: (() -> Unit)?,
    onShare: () -> Unit,
    onOpenArtist: ((String) -> Unit)? = null,
    inPlaylistCount: Int = 0,
    queueIndex: Int = -1,
    isCurrentQueueTrack: Boolean = false,
    onQueuePlayNext: (Int) -> Unit = {},
    onQueueRemove: (Int) -> Unit = {},
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors

    GlintBottomSheet(onDismiss = onDismiss, scrollable = true) {

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            CoverImage(
                url = track.coverUrl,
                contentDescription = track.fullTitle,
                shape = RoundedCornerShape(12.dp),
                decodePx = 144,
                modifier = Modifier.size(50.dp),
            )
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Text(
                        text = track.fullTitle,
                        fontSize = 16.sp,
                        fontWeight = FontWeight.Bold,
                        color = colors.text,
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
                Text(
                    text = track.artistsLine,
                    fontSize = 13.sp,
                    color = colors.text2,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Box(
                modifier = Modifier
                    .size(40.dp)
                    .clip(CircleShape)
                    .background(if (isLiked) colors.likeRed.copy(alpha = 0.14f) else colors.chipFill)
                    .clickable {
                        onToggleLike()
                    },
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = if (isLiked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                    contentDescription = strings.like,
                    tint = if (isLiked) colors.likeRed else colors.text2,
                    modifier = Modifier.size(20.dp),
                )
            }
        }

        GlintSheetGroup {
            if (queueIndex >= 0 && !isCurrentQueueTrack) {
                GlintSheetRow(GlintIcons.QueueNext, strings.willPlayNext) { onQueuePlayNext(queueIndex); onDismiss() }
            } else {
                GlintSheetRow(GlintIcons.QueueNext, strings.playNext) { onPlayNext(); onDismiss() }
            }
            GlintSheetDivider()
            GlintSheetRow(GlintIcons.Add, strings.addToQueue) { onAddToQueue(); onDismiss() }
            if (queueIndex >= 0 && !isCurrentQueueTrack) {
                GlintSheetDivider()
                GlintSheetRow(GlintIcons.Trash, strings.removeFromQueue, destructive = true) { onQueueRemove(queueIndex); onDismiss() }
            }
            GlintSheetDivider()
            GlintSheetRow(
                icon = GlintIcons.Wave,
                label = if (strings.isEn) "Start track wave" else "Волна по треку",
            ) { onStartTrackWave(); onDismiss() }
        }

        GlintSheetGroup {
            GlintSheetRow(
                icon = if (inPlaylistCount > 0) GlintIcons.Check else GlintIcons.Library,
                label = strings.addToPlaylist,
                subtitle = if (inPlaylistCount > 0) {
                    if (strings.isEn) "In $inPlaylistCount playlist${if (inPlaylistCount == 1) "" else "s"}"
                    else "В $inPlaylistCount ${if (inPlaylistCount % 10 == 1 && inPlaylistCount % 100 != 11) "плейлисте" else "плейлистах"}"
                } else {
                    null
                },
                iconTint = if (inPlaylistCount > 0) Color(0xFF3DD27F) else null,
            ) { onDismiss(); onAddToPlaylist() }
            GlintSheetDivider()
            GlintSheetRow(
                icon = if (isDownloaded) GlintIcons.Check else GlintIcons.Download,
                label = if (isDownloaded) {
                    if (strings.isEn) "Remove download" else "Удалить из скачанных"
                } else {
                    strings.download
                },
                iconTint = if (isDownloaded) Color(0xFF3DD27F) else null,
            ) { onToggleDownload(); onDismiss() }
            GlintSheetDivider()
            GlintSheetRow(GlintIcons.Share, strings.share) { onShare(); onDismiss() }
        }

        GlintSheetGroup {
            var hasAbove = false
            val linkedArtists = track.artistNames.mapIndexedNotNull { idx, name ->
                val id = track.artistIds.getOrNull(idx)?.takeIf { it.isNotBlank() } ?: return@mapIndexedNotNull null
                id to name
            }
            if (onOpenArtist != null && linkedArtists.isNotEmpty()) {
                linkedArtists.take(3).forEach { (id, name) ->
                    if (hasAbove) GlintSheetDivider()
                    GlintSheetRow(GlintIcons.User, strings.goToArtist, subtitle = name) { onDismiss(); onOpenArtist(id) }
                    hasAbove = true
                }
            } else if (onGoToArtist != null) {
                GlintSheetRow(GlintIcons.User, strings.goToArtist, subtitle = track.artistsLine) { onDismiss(); onGoToArtist() }
                hasAbove = true
            }
            if (onGoToAlbum != null) {
                if (hasAbove) GlintSheetDivider()
                GlintSheetRow(GlintIcons.Disc, strings.goToAlbum, subtitle = track.albumTitle) { onDismiss(); onGoToAlbum() }
                hasAbove = true
            }
            if (hasAbove) GlintSheetDivider()
            GlintSheetRow(GlintIcons.Dislike, strings.dislike, destructive = true) { onDislike(); onDismiss() }
        }
    }
}

@Composable
fun DownloadQualityBottomSheet(
    tracks: List<FfiTrack>,
    defaultQuality: FfiQuality,
    onConfirm: (FfiQuality) -> Unit,
    onDismiss: () -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    var selected by remember(defaultQuality) { mutableStateOf(defaultQuality) }

    val count = tracks.size
    val totalSecs = remember(tracks) {
        tracks.sumOf { (if (it.durationMs > 0UL) it.durationMs.toLong() else 195_000L) / 1000L }
    }
    val durationText = remember(totalSecs, strings.isEn) {
        val mins = (totalSecs / 60L).coerceAtLeast(1L)
        if (mins < 60L) {
            if (strings.isEn) "$mins min" else "$mins мин"
        } else {
            val h = mins / 60L
            val m = mins % 60L
            if (strings.isEn) {
                if (m == 0L) "$h h" else "$h h $m min"
            } else {
                if (m == 0L) "$h ч" else "$h ч $m мин"
            }
        }
    }
    val subtitle = if (totalSecs > 0L) "${strings.tracksCount(count)} · $durationText" else strings.tracksCount(count)

    fun approxSize(kbps: Long): String {
        val bytes = totalSecs * (kbps * 1000L / 8L)
        val gb = 1024.0 * 1024.0 * 1024.0
        val mb = 1024.0 * 1024.0
        return when {
            bytes >= gb -> "~" + "%.1f".format(bytes / gb) + if (strings.isEn) " GB" else " ГБ"
            bytes >= mb -> "~" + "%.1f".format(bytes / mb) + if (strings.isEn) " MB" else " МБ"
            else -> "~" + (bytes / 1024L).coerceAtLeast(1L) + if (strings.isEn) " KB" else " КБ"
        }
    }

    val options = listOf(
        Triple(
            FfiQuality.SAVER,
            if (strings.isEn) "Saver" else "Экономное",
            Triple(GlintIcons.QualitySaver, if (strings.isEn) "64 kbps · saves storage" else "64 кбит/с · меньше памяти", 64L),
        ),
        Triple(
            FfiQuality.BALANCED,
            if (strings.isEn) "Balanced" else "Оптимальное",
            Triple(GlintIcons.QualityBalanced, if (strings.isEn) "192 kbps · good balance" else "192 кбит/с · баланс размера", 192L),
        ),
        Triple(
            FfiQuality.BEST,
            if (strings.isEn) "Lossless" else "Превосходное",
            Triple(GlintIcons.QualityBest, if (strings.isEn) "FLAC · studio quality" else "FLAC · без потерь", 680L),
        ),
    )

    GlintBottomSheet(onDismiss = onDismiss) {
        GlintSheetHeader(
            title = if (strings.isEn) "Download quality" else "Качество скачивания",
            subtitle = subtitle,
        )
        GlintSheetGroup {
            options.forEachIndexed { idx, (q, title, meta) ->
                if (idx > 0) GlintSheetDivider()
                val (icon, desc, kbps) = meta
                GlintSheetRow(
                    icon = icon,
                    label = title,
                    subtitle = desc,
                    detail = if (totalSecs > 0L) approxSize(kbps) else null,
                    selected = selected == q,
                    onClick = { selected = q },
                )
            }
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 4.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Box(
                modifier = Modifier
                    .weight(1f)
                    .height(46.dp)
                    .clip(CircleShape)
                    .background(colors.chipFill)
                    .clickable {
                        Haptics.tick()
                        onDismiss()
                    },
                contentAlignment = Alignment.Center,
            ) {
                Text(strings.cancel, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = colors.text2)
            }
            Box(
                modifier = Modifier
                    .weight(1f)
                    .height(46.dp)
                    .clip(CircleShape)
                    .background(colors.solid)
                    .clickable {
                        Haptics.light()
                        onConfirm(selected)
                    },
                contentAlignment = Alignment.Center,
            ) {
                Text(strings.download, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = colors.onSolid)
            }
        }
    }
}

@Composable
fun QualityBottomSheet(
    currentQuality: FfiQuality,
    onSelectQuality: (FfiQuality) -> Unit,
    onDismiss: () -> Unit,
) {
    val strings = LocalStrings.current
    val options = listOf(
        Triple(FfiQuality.SAVER, if (strings.isEn) "Saver" else "Экономное", if (strings.isEn) "64 kbps" else "64 кбит/с"),
        Triple(FfiQuality.BALANCED, if (strings.isEn) "Balanced" else "Оптимальное", if (strings.isEn) "192 kbps" else "192 кбит/с"),
        Triple(FfiQuality.BEST, if (strings.isEn) "Lossless" else "Превосходное", "FLAC · 320"),
    )

    GlintBottomSheet(onDismiss = onDismiss) {
        GlintSheetHeader(title = strings.quality)
        GlintSheetGroup {
            options.forEachIndexed { idx, (q, title, detail) ->
                if (idx > 0) GlintSheetDivider()
                val icon = when (q) {
                    FfiQuality.SAVER -> GlintIcons.QualitySaver
                    FfiQuality.BALANCED -> GlintIcons.QualityBalanced
                    FfiQuality.BEST -> GlintIcons.QualityBest
                }
                GlintSheetRow(
                    icon = icon,
                    label = title,
                    detail = detail,
                    selected = q == currentQuality,
                    onClick = {
                        onSelectQuality(q)
                        onDismiss()
                    },
                )
            }
        }
    }
}

@Composable
fun WaveBottomSheet(
    currentTrack: FfiTrack?,
    activeWavePreset: String,
    presets: List<FfiWavePreset>,
    onStartStation: (preset: String, seeds: List<String>, title: String) -> Unit,
    onSelectWavePreset: (FfiWavePreset) -> Unit,
    onDismiss: () -> Unit,
) {
    val strings = LocalStrings.current

    GlintBottomSheet(onDismiss = onDismiss) {
        GlintSheetHeader(title = strings.myWave)

        GlintSheetGroup {
            var hasPrev = false
            if (currentTrack != null) {
                GlintSheetRow(
                    icon = GlintIcons.Wave,
                    label = strings.waveByTrack,
                    subtitle = currentTrack.fullTitle,
                    selected = activeWavePreset == "track:${currentTrack.id}",
                    onClick = {
                        onStartStation("track:${currentTrack.id}", emptyList(), currentTrack.fullTitle)
                        onDismiss()
                    },
                )
                hasPrev = true
                val primaryArtistId = currentTrack.artistIds.firstOrNull()
                val primaryArtistName = currentTrack.artistNames.firstOrNull()
                if (primaryArtistId != null && !primaryArtistName.isNullOrBlank()) {
                    GlintSheetDivider()
                    GlintSheetRow(
                        icon = GlintIcons.User,
                        label = if (strings.isEn) "Wave by artist" else "Волна по исполнителю",
                        subtitle = primaryArtistName,
                        selected = activeWavePreset == "artist:$primaryArtistId",
                        onClick = {
                            onStartStation("artist:$primaryArtistId", emptyList(), primaryArtistName)
                            onDismiss()
                        },
                    )
                }
                val albumId = currentTrack.albumId
                val albumTitle = currentTrack.albumTitle
                if (albumId != null && !albumTitle.isNullOrBlank()) {
                    GlintSheetDivider()
                    GlintSheetRow(
                        icon = GlintIcons.Disc,
                        label = if (strings.isEn) "Wave by release" else "Волна по релизу",
                        subtitle = albumTitle,
                        selected = activeWavePreset == "album:$albumId",
                        onClick = {
                            onStartStation("album:$albumId", emptyList(), albumTitle)
                            onDismiss()
                        },
                    )
                }
            } else {
                presets.firstOrNull()?.let { defaultWave ->
                    GlintSheetRow(
                        icon = GlintIcons.Wave,
                        label = strings.myWave,
                        selected = activeWavePreset == defaultWave.id || activeWavePreset.isBlank(),
                        onClick = {
                            onSelectWavePreset(defaultWave)
                            onDismiss()
                        },
                    )
                    hasPrev = true
                }
            }
            if (hasPrev) GlintSheetDivider()
            GlintSheetRow(
                icon = GlintIcons.HeartOutline,
                label = strings.waveByCollection,
                subtitle = strings.navLibrary,
                selected = activeWavePreset == "collection",
                onClick = {
                    onStartStation("collection", listOf("settingDiversity:favorite"), strings.waveByCollection)
                    onDismiss()
                },
            )
        }
    }
}

@Composable
fun AddToPlaylistBottomSheet(
    playlists: List<FfiPlaylist>,
    containedKinds: Set<Long> = emptySet(),
    loadingMembership: Boolean = false,
    busyKinds: Set<Long> = emptySet(),
    onCreatePlaylist: (() -> Unit)? = null,
    onSelect: (FfiPlaylist) -> Unit,
    onDismiss: () -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors

    GlintBottomSheet(onDismiss = onDismiss, scrollable = true) {
        GlintSheetHeader(
            title = strings.addToPlaylist,
            subtitle = if (loadingMembership) {
                if (strings.isEn) "Checking playlists…" else "Проверяем плейлисты…"
            } else {
                null
            },
        )
        if (onCreatePlaylist != null) {
            GlintSheetGroup {
                GlintSheetRow(
                    icon = GlintIcons.Add,
                    label = strings.createPlaylist,
                    onClick = onCreatePlaylist,
                )
            }
        }
        if (playlists.isEmpty()) {
            Text(
                text = if (strings.isEn) "No playlists yet" else "Плейлистов пока нет",
                fontSize = 14.sp,
                color = colors.text3,
                modifier = Modifier.padding(horizontal = 8.dp, vertical = 16.dp),
            )
        } else {
            GlintSheetGroup {
                playlists.forEachIndexed { idx, pl ->
                    if (idx > 0) GlintSheetDivider()
                    val contained = pl.kind in containedKinds
                    val busy = pl.kind in busyKinds
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(if (contained) Color(0xFF3DD27F).copy(alpha = if (colors.isLight) 0.10f else 0.13f) else Color.Transparent)
                            .clickable(enabled = !busy) {
                                Haptics.light()
                                onSelect(pl)
                            }
                            .padding(horizontal = 14.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        CoverImage(pl.coverUrl, pl.title, RoundedCornerShape(10.dp), Modifier.size(44.dp), decodePx = 128)
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                            Text(
                                pl.title,
                                fontSize = 15.sp,
                                fontWeight = if (contained) FontWeight.SemiBold else FontWeight.Medium,
                                color = colors.text,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            pl.trackCount?.let { count ->
                                Text(strings.tracksCount(count.toInt()), fontSize = 12.5.sp, color = colors.text2)
                            }
                        }
                        when {
                            busy -> RuneSpinner(color = Color(0xFF3DD27F), size = 18.dp, strokeWidth = 2.dp)
                            contained -> Icon(GlintIcons.Check, null, tint = Color(0xFF3DD27F), modifier = Modifier.size(19.dp))
                            else -> Icon(GlintIcons.Add, null, tint = colors.text3, modifier = Modifier.size(18.dp))
                        }
                    }
                }
            }
        }
    }
}

fun wavePresetLabel(id: String, isEn: Boolean): String = when (id) {
    "", "onyourwave", "user:onyourwave", "diversity:default" -> if (isEn) "My Wave" else "Моя волна"
    "favorite", "diversity:favorite", "collection" -> if (isEn) "Favorites" else "Любимое"
    "discover", "diversity:discover" -> if (isEn) "Discover" else "Незнакомое"
    "popular", "diversity:popular" -> if (isEn) "Popular" else "Популярное"
    "energetic", "moodEnergy:active" -> if (isEn) "Energetic" else "Бодрое"
    "calm", "moodEnergy:calm" -> if (isEn) "Calm" else "Спокойное"
    "fun", "moodEnergy:fun" -> if (isEn) "Upbeat" else "Весёлое"
    "sad", "moodEnergy:sad" -> if (isEn) "Melancholy" else "Грустное"
    "workbackground", "activity:workbackground" -> if (isEn) "Focus" else "Для работы"
    "without-words", "language:without-words" -> if (isEn) "Instrumental" else "Без слов"
    "russian", "language:russian" -> if (isEn) "Russian" else "На русском"
    "not-russian", "language:not-russian" -> if (isEn) "Foreign" else "Иностранное"
    else -> id.substringAfter(':').replace('-', ' ').replaceFirstChar { it.uppercase() }
}
