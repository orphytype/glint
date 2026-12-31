package io.github.orphytype.glint.ui.screens.detail

import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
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
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import coil3.compose.AsyncImage
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.hazeSource
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.core.ToastKind
import io.github.orphytype.glint.model.FfiAlbum
import io.github.orphytype.glint.model.FfiArtistPage
import io.github.orphytype.glint.model.FfiDownloadItem
import io.github.orphytype.glint.model.FfiDownloadStatus
import io.github.orphytype.glint.model.FfiLikeable
import io.github.orphytype.glint.model.FfiPlaylist
import io.github.orphytype.glint.model.FfiShelf
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.model.coverUrl
import io.github.orphytype.glint.ui.components.CardShelfBones
import io.github.orphytype.glint.ui.components.ClickableArtistsText
import io.github.orphytype.glint.ui.components.CoverImage
import io.github.orphytype.glint.ui.components.DetailHeroSkeleton
import io.github.orphytype.glint.ui.components.DownloadProgressRing
import io.github.orphytype.glint.ui.components.GlintBottomSheet
import io.github.orphytype.glint.ui.components.GlintConfirmModal
import io.github.orphytype.glint.ui.components.GlintGlassIconButton
import io.github.orphytype.glint.ui.components.GlintInputModal
import io.github.orphytype.glint.ui.components.GlintSheetDivider
import io.github.orphytype.glint.ui.components.GlintSheetGroup
import io.github.orphytype.glint.ui.components.GlintSheetHeader
import io.github.orphytype.glint.ui.components.GlintSheetRow
import io.github.orphytype.glint.ui.components.GlintSortBottomSheet
import io.github.orphytype.glint.ui.components.MediaCard
import io.github.orphytype.glint.ui.components.RuneSpinner
import io.github.orphytype.glint.ui.components.SortChoice
import io.github.orphytype.glint.ui.components.TrackRow
import io.github.orphytype.glint.ui.components.WaveBannerMobile
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.screens.explore.ExploreShelfSection
import io.github.orphytype.glint.ui.theme.GlintTheme
import kotlinx.coroutines.launch
import kotlin.math.floor

@Composable
private fun HeroCircleAction(
    icon: ImageVector,
    caption: String,
    iconTint: Color,
    bgColor: Color,
    large: Boolean = false,
    progressFrac: Float? = null,
    progressActive: Boolean = false,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    val colW = if (large) 84.dp else 72.dp
    val circleSz = if (large) 58.dp else 50.dp
    val glyphSz = if (large) 23.dp else 21.dp
    Column(
        modifier = Modifier
            .width(colW)
            .clip(RoundedCornerShape(14.dp))
            .clickable {
                Haptics.light()
                onClick()
            }
            .padding(vertical = 2.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(if (large) 7.dp else 6.dp),
    ) {
        Box(
            modifier = Modifier
                .size(circleSz)
                .clip(CircleShape)
                .background(bgColor),
            contentAlignment = Alignment.Center,
        ) {
            if (progressFrac != null) {
                DownloadProgressRing(fraction = progressFrac, active = progressActive, size = circleSz)
            }
            Icon(icon, caption, tint = iconTint, modifier = Modifier.size(glyphSz))
        }
        Text(
            text = caption,
            fontSize = if (large) 12.sp else 11.5.sp,
            fontWeight = FontWeight.Medium,
            color = colors.text2,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            textAlign = TextAlign.Center,
        )
    }
}

@Composable
private fun DetailTopOverlayBar(
    onBack: () -> Unit,
    onMore: (() -> Unit)? = null,
    lightBackground: Boolean = false,
    hazeState: HazeState? = null,
    frostStrength: Float = 0f,
    modifier: Modifier = Modifier,
) {
    val bg = if (lightBackground) Color.White.copy(alpha = 0.56f) else Color.Black.copy(alpha = 0.34f)
    val fg = if (lightBackground) GlintTheme.colors.text else Color.White
    Row(
        modifier = modifier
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
            hazeState = hazeState,
            size = 38.dp,
            iconSize = 19.dp,
            tint = fg,
            tintOverride = bg,
            frostStrength = frostStrength,
            seed = 61f,
        )
        if (onMore != null) {
            GlintGlassIconButton(
                icon = GlintIcons.MoreHoriz,
                contentDescription = null,
                onClick = onMore,
                hazeState = hazeState,
                size = 38.dp,
                iconSize = 19.dp,
                tint = fg,
                tintOverride = bg,
                frostStrength = frostStrength,
                seed = 62f,
            )
        }
    }
}

@Composable
private fun DownloadHeroCircle(
    tracks: List<FfiTrack>,
    downloads: Map<String, FfiDownloadItem>,
    circleBg: Color,
    controller: GlintController,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val unique = tracks.distinctBy { controller.trackDownloadKey(it) }
    var done = 0
    var active = 0
    var total = 0
    for (t in unique) {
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
    val allDone = total > 0 && done >= total && active == 0 && unique.all { controller.isDownloaded(it) }
    val frac = if (total > 0) done.toFloat() / total.toFloat() else 0f

    when {
        active > 0 -> HeroCircleAction(
            icon = GlintIcons.Close,
            caption = strings.cancel,
            iconTint = colors.text,
            bgColor = circleBg,
            progressFrac = frac,
            progressActive = true,
            onClick = { controller.cancelDownloads() },
        )
        allDone -> HeroCircleAction(
            icon = GlintIcons.Check,
            caption = if (strings.isEn) "Downloaded" else "Скачано",
            iconTint = Color(0xFF3DD27F),
            bgColor = circleBg,
            onClick = { controller.deleteDownloads(tracks) },
        )
        done > 0 -> {
            val pct = floor(frac * 100f).toInt().coerceIn(1, 99)
            HeroCircleAction(
                icon = GlintIcons.Download,
                caption = "$pct%",
                iconTint = colors.text,
                bgColor = circleBg,
                progressFrac = frac,
                progressActive = false,
                onClick = { controller.askDownload(tracks) },
            )
        }
        else -> HeroCircleAction(
            icon = GlintIcons.Download,
            caption = strings.download,
            iconTint = colors.text,
            bgColor = circleBg,
            onClick = { controller.askDownload(tracks) },
        )
    }
}

private enum class DetailTrackSort {
    Original,
    Title,
    Artist,
    Duration,
}

private fun formatSpaceNumber(n: Long): String {
    val s = n.toString()
    if (s.length <= 3) return s
    val out = StringBuilder(s.length + s.length / 3)
    for (i in s.indices) {
        val rem = s.length - i
        if (i > 0 && rem % 3 == 0) out.append(' ')
        out.append(s[i])
    }
    return out.toString()
}

private fun formatDurationSummary(totalSecs: Long, isEn: Boolean): String {
    val mins = (totalSecs / 60L).coerceAtLeast(1L)
    if (mins < 60L) return if (isEn) "$mins min" else "$mins мин"
    val hrs = mins / 60L
    val remMins = mins % 60L
    return if (isEn) {
        if (remMins == 0L) "$hrs h" else "$hrs h $remMins min"
    } else {
        if (remMins == 0L) "$hrs ч" else "$hrs ч $remMins мин"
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

@Composable
fun AlbumDetailScreen(
    albumId: String,
    controller: GlintController,
    hazeState: HazeState,
    bottomPadding: PaddingValues,
    onBack: () -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenTrackMenu: (FfiTrack) -> Unit,
    onOpenLightbox: (String) -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val context = LocalContext.current
    val config = LocalConfiguration.current
    val playback by controller.playback.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val likedItems by controller.likedItems.collectAsState()
    val presaves by controller.presavesList.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val paletteMap by controller.paletteMap.collectAsState()

    var album by remember(albumId) { mutableStateOf<FfiAlbum?>(null) }
    var loading by remember(albumId) { mutableStateOf(true) }
    var moreOpen by remember { mutableStateOf(false) }

    LaunchedEffect(albumId) {
        loading = true
        album = runCatching { controller.fetchAlbum(albumId) }.getOrNull()
        album?.coverUrl?.let { controller.ensurePalette(it) }
        loading = false
    }

    val a = album
    if (loading && a == null) {
        DetailHeroSkeleton(roundHero = false)
        return
    }
    if (a == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(strings.nothingFound, color = colors.text2)
        }
        return
    }

    val hiResUrl = a.coverTemplate?.let { coverUrl(it, 1000u) } ?: a.coverUrl
    val pal = remember(a.coverUrl, paletteMap) { controller.paletteFor(a.coverUrl) }
    val isLiked = likedItems.contains("album:${a.id}")
    val isPresaved = presaves.any { it.id == a.id }
    val circleBg = if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.14f)
    val coverSide = (config.screenWidthDp * 0.68f).coerceIn(236f, 296f).dp
    val playingFromHere = !playback.isWave && playback.sourceTitle == a.title && playback.current != null
    val playingHere = playingFromHere && playback.playing

    if (moreOpen) {
        GlintBottomSheet(onDismiss = { moreOpen = false }) {
            GlintSheetHeader(
                title = a.title,
                subtitle = listOfNotNull(a.artistsLine.takeIf { it.isNotBlank() }, a.year?.toString()).joinToString(" · "),
                coverUrl = hiResUrl,
            )
            GlintSheetGroup {
                var hasAbove = false
                if (a.tracks.isNotEmpty()) {
                    GlintSheetRow(GlintIcons.Shuffle, strings.shufflePlay) {
                        moreOpen = false
                        if (!playback.shuffle) controller.toggleShuffle()
                        controller.playQueue(a.tracks, 0, a.title)
                    }
                    GlintSheetDivider()
                    GlintSheetRow(GlintIcons.Download, strings.download) {
                        moreOpen = false
                        controller.askDownload(a.tracks)
                    }
                    hasAbove = true
                }
                if (hasAbove) GlintSheetDivider()
                GlintSheetRow(
                    icon = if (isLiked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                    label = if (isLiked) (if (strings.isEn) "Remove from collection" else "Убрать из коллекции")
                    else (if (strings.isEn) "Add to collection" else "Добавить в коллекцию"),
                    iconTint = if (isLiked) colors.likeRed else null,
                ) {
                    moreOpen = false
                    controller.toggleItemLike(FfiLikeable.ALBUM, a.id)
                }
            }
            GlintSheetGroup {
                var hasNav = false
                a.artists.filter { it.id.isNotBlank() }.take(3).forEach { ar ->
                    if (hasNav) GlintSheetDivider()
                    GlintSheetRow(GlintIcons.Artist, strings.goToArtist, subtitle = ar.name) {
                        moreOpen = false
                        onOpenArtist(ar.id)
                    }
                    hasNav = true
                }
                if (hasNav) GlintSheetDivider()
                GlintSheetRow(GlintIcons.Share, strings.share) {
                    moreOpen = false
                    val intent = Intent(Intent.ACTION_SEND).apply {
                        type = "text/plain"
                        putExtra(Intent.EXTRA_TEXT, "https://music.yandex.ru/album/${a.id}")
                    }
                    context.startActivity(Intent.createChooser(intent, strings.share))
                }
            }
        }
    }

    val detailHaze = remember { HazeState() }
    val frost = if (controller.settings.collectAsState().value.winterFx) 0.72f else 0f
    Box(modifier = Modifier.fillMaxSize()) {
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .hazeSource(detailHaze)
                .background(colors.bg),
            contentPadding = PaddingValues(bottom = bottomPadding.calculateBottomPadding() + 28.dp),
            verticalArrangement = Arrangement.spacedBy(0.dp),
        ) {

            item(key = "album-hero") {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(
                            Brush.verticalGradient(
                                0.0f to pal.mid.copy(alpha = if (colors.isLight) 0.42f else 0.72f),
                                0.46f to pal.deep.copy(alpha = if (colors.isLight) 0.22f else 0.36f),
                                0.80f to pal.deep.copy(alpha = 0.07f),
                                1.0f to Color.Transparent,
                            ),
                        ),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .statusBarsPadding()
                            .padding(top = 66.dp, bottom = 14.dp, start = 16.dp, end = 16.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(16.dp),
                    ) {
                        CoverImage(
                            url = hiResUrl,
                            contentDescription = a.title,
                            shape = RoundedCornerShape(22.dp),
                            decodePx = 640,
                            modifier = Modifier
                                .size(coverSide)
                                .shadow(24.dp, RoundedCornerShape(22.dp))
                                .clickable(enabled = !hiResUrl.isNullOrBlank()) {
                                    if (!hiResUrl.isNullOrBlank()) {
                                        Haptics.light()
                                        onOpenLightbox(hiResUrl)
                                    }
                                },
                        )
                        Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                            modifier = Modifier.padding(horizontal = 8.dp),
                        ) {
                            Text(
                                text = a.title,
                                fontSize = 24.sp,
                                fontWeight = FontWeight.ExtraBold,
                                letterSpacing = (-0.5).sp,
                                lineHeight = 29.sp,
                                color = colors.text,
                                textAlign = TextAlign.Center,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                            )
                            val yearPart = (if (a.upcoming && !a.alreadyReleased) strings.upcomingRelease else a.year?.toString())
                                ?.takeIf { it.isNotBlank() }
                            val suffix = when {
                                a.artistsLine.isNotBlank() && yearPart != null -> " · $yearPart"
                                a.artistsLine.isBlank() && yearPart != null -> yearPart
                                else -> null
                            }
                            if (a.artistsLine.isNotBlank() || yearPart != null) {
                                ClickableArtistsText(
                                    names = a.artists.map { it.name },
                                    ids = a.artists.map { it.id },
                                    fallbackText = a.artistsLine,
                                    suffix = suffix,
                                    color = colors.text2,
                                    style = TextStyle(
                                        fontSize = 14.sp,
                                        fontWeight = FontWeight.Medium,
                                    ),
                                    onOpenArtist = onOpenArtist,
                                    textAlign = TextAlign.Center,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }

                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
                            verticalAlignment = Alignment.Top,
                        ) {
                            if (a.upcoming && !a.alreadyReleased) {
                                HeroCircleAction(
                                    icon = if (isPresaved) GlintIcons.Check else GlintIcons.HeartOutline,
                                    caption = if (isPresaved) {
                                        if (strings.isEn) "Presaved" else "В пресейвах"
                                    } else {
                                        if (strings.isEn) "Presave" else "Пресейв"
                                    },
                                    iconTint = if (isPresaved) Color(0xFF3DD27F) else colors.onSolid,
                                    bgColor = if (isPresaved) circleBg else colors.solid,
                                    onClick = { controller.togglePresave(a) },
                                )
                            } else {
                                HeroCircleAction(
                                    icon = if (isLiked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                                    caption = if (isLiked) (if (strings.isEn) "Saved" else "В коллекции") else strings.like,
                                    iconTint = if (isLiked) colors.likeRed else colors.text,
                                    bgColor = circleBg,
                                    onClick = { controller.toggleItemLike(FfiLikeable.ALBUM, a.id) },
                                )
                            }
                            if (a.tracks.isNotEmpty()) {
                                DownloadHeroCircle(
                                    tracks = a.tracks,
                                    downloads = downloads,
                                    circleBg = circleBg,
                                    controller = controller,
                                )
                                HeroCircleAction(
                                    icon = if (playingHere) GlintIcons.Pause else GlintIcons.Play,
                                    caption = if (playingHere) strings.pause else strings.playAll,
                                    iconTint = colors.onSolid,
                                    bgColor = colors.solid,
                                    onClick = {
                                        if (playingFromHere) {
                                            controller.togglePlay()
                                        } else {
                                            controller.playQueue(a.tracks, 0, a.title)
                                        }
                                    },
                                )
                            }
                            HeroCircleAction(
                                icon = GlintIcons.Sparkle,
                                caption = if (strings.isEn) "Wave" else "Волна",
                                iconTint = colors.text,
                                bgColor = circleBg,
                                onClick = { controller.startWave("album:${a.id}", emptyList(), a.title) },
                            )
                        }
                    }
                }
            }

            items(a.tracks.withIndex().toList(), key = { (i, t) -> "at-$i-${t.id}" }) { (idx, track) ->
                TrackRow(
                    track = track,
                    isCurrent = playback.current?.id == track.id,
                    isPlaying = playback.playing,
                    isLiked = likedTracks.contains(track.id),
                    isDownloaded = downloads[track.id]?.status == FfiDownloadStatus.DONE,
                    showLikeIcon = false,
                    trackNumber = idx + 1,
                    onClick = { controller.playQueue(a.tracks, idx, a.title) },
                    onMoreClick = { onOpenTrackMenu(track) },
                    onOpenArtist = onOpenArtist,
                    modifier = Modifier.padding(horizontal = 6.dp),
                )
            }

            item(key = "album-colophon") {
                val isSingle = a.kind.equals("single", ignoreCase = true)
                val totalSecs = a.tracks.sumOf { it.durationMs.toLong() } / 1000L
                val metaParts = buildList {
                    if (!isSingle && a.tracks.isNotEmpty()) add(strings.tracksCount(a.tracks.size))
                    if (!isSingle && totalSecs >= 60L) add(formatDurationSummary(totalSecs, strings.isEn))
                    a.releaseDate?.let { formatReleaseDate(it, strings.isEn) }?.takeIf { it.isNotBlank() }?.let { add(it) }
                }
                if (metaParts.isNotEmpty() || a.labels.isNotEmpty()) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 18.dp, vertical = 14.dp),
                        verticalArrangement = Arrangement.spacedBy(3.dp),
                    ) {
                        if (metaParts.isNotEmpty()) {
                            Text(metaParts.joinToString(" · "), fontSize = 12.sp, color = colors.text3)
                        }
                        if (a.labels.isNotEmpty()) {
                            Text("℗ ${a.labels.joinToString(", ")}", fontSize = 12.sp, color = colors.text3)
                        }
                    }
                }
            }
        }

        DetailTopOverlayBar(
            onBack = onBack,
            onMore = { moreOpen = true },
            lightBackground = colors.isLight,
            hazeState = detailHaze,
            frostStrength = frost,
            modifier = Modifier.align(Alignment.TopCenter),
        )
    }
}

@Composable
fun PlaylistDetailScreen(
    uid: Long,
    kind: Long,
    controller: GlintController,
    hazeState: HazeState,
    bottomPadding: PaddingValues,
    onBack: () -> Unit,
    onOpenArtist: (String) -> Unit = {},
    onOpenTrackMenu: (FfiTrack) -> Unit,
    onOpenLightbox: (String) -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val context = LocalContext.current
    val config = LocalConfiguration.current
    val playback by controller.playback.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val likedItems by controller.likedItems.collectAsState()
    val dislikedArtists by controller.dislikedArtists.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val playlistTrackIds by controller.playlistTrackIds.collectAsState()
    val paletteMap by controller.paletteMap.collectAsState()
    val scope = rememberCoroutineScope()

    var playlist by remember(uid, kind) { mutableStateOf<FfiPlaylist?>(null) }
    var loading by remember(uid, kind) { mutableStateOf(true) }
    var searchQuery by remember(uid, kind) { mutableStateOf("") }
    var trackSort by remember(uid, kind) { mutableStateOf(DetailTrackSort.Original) }
    var sortSheetOpen by remember { mutableStateOf(false) }
    var moreOpen by remember { mutableStateOf(false) }
    var editOpen by remember { mutableStateOf(false) }
    var editTitle by remember { mutableStateOf("") }
    var editDesc by remember { mutableStateOf("") }
    var confirmDeleteOpen by remember { mutableStateOf(false) }

    val coverPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.PickVisualMedia(),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                runCatching { controller.setPlaylistCover(uid, kind, uri) }
                    .onSuccess { updated ->
                        if (updated != null) {
                            playlist = playlist?.copy(
                                coverTemplate = updated.coverTemplate,
                                coverUrl = updated.coverUrl,
                                customCover = updated.customCover,
                            )
                            Haptics.success()
                            controller.emitToast(
                                if (strings.isEn) "Cover updated" else "Обложка обновлена",
                                kind = ToastKind.SUCCESS,
                            )
                        } else {
                            Haptics.heavy()
                            controller.emitToast(
                                if (strings.isEn) "Couldn't upload cover" else "Не удалось загрузить обложку",
                                isError = true,
                            )
                        }
                    }
                    .onFailure {
                        Haptics.heavy()
                        controller.emitToast(
                            if (strings.isEn) "Couldn't upload cover" else "Не удалось загрузить обложку",
                            isError = true,
                        )
                    }
            }
        }
    }

    LaunchedEffect(uid, kind) {
        loading = true
        playlist = runCatching { controller.fetchPlaylist(uid, kind) }.getOrNull()
        playlist?.coverUrl?.let { controller.ensurePalette(it) }
        loading = false
    }

    LaunchedEffect(playlistTrackIds[kind]) {
        val current = playlist ?: return@LaunchedEffect
        val knownIds = playlistTrackIds[kind] ?: return@LaunchedEffect
        if (!controller.ownsPlaylist(current)) return@LaunchedEffect
        val localIds = current.tracks.mapTo(HashSet()) { it.id }
        if (knownIds != localIds) {
            if (knownIds.size < localIds.size && localIds.containsAll(knownIds)) {
                playlist = current.copy(
                    tracks = current.tracks.filter { it.id in knownIds },
                    trackCount = knownIds.size.toUInt(),
                )
            } else {
                runCatching { controller.fetchPlaylist(uid, kind) }.onSuccess { playlist = it }
            }
        }
    }

    val p = playlist
    if (loading && p == null) {
        DetailHeroSkeleton(roundHero = false)
        return
    }
    if (p == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(strings.nothingFound, color = colors.text2)
        }
        return
    }

    val hiResUrl = p.coverTemplate?.let { coverUrl(it, 1000u) } ?: p.coverUrl
    LaunchedEffect(hiResUrl) {
        if (!hiResUrl.isNullOrBlank()) controller.ensurePalette(hiResUrl)
    }
    val pal = remember(hiResUrl, paletteMap) { controller.paletteFor(hiResUrl) }
    val isOwner = controller.ownsPlaylist(p)
    val isPrivate = p.visibility.equals("private", ignoreCase = true)
    val isLiked = likedItems.contains("playlist:${p.key}")
    val circleBg = if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.14f)
    val hasCover = !hiResUrl.isNullOrBlank()
    val coverSide = if (!hasCover && p.tracks.isEmpty()) {
        176.dp
    } else {
        (config.screenWidthDp * 0.68f).coerceIn(236f, 296f).dp
    }
    val playingFromHere = !playback.isWave && playback.sourceTitle == p.title && playback.current != null
    val playingHere = playingFromHere && playback.playing

    val filteredTracks = remember(p.tracks, searchQuery, trackSort) {
        val q = searchQuery.trim().lowercase()
        val base = p.tracks.filter { q.isEmpty() || it.fullTitle.lowercase().contains(q) || it.artistsLine.lowercase().contains(q) }
        when (trackSort) {
            DetailTrackSort.Original -> base
            DetailTrackSort.Title -> base.sortedBy { it.fullTitle.lowercase() }
            DetailTrackSort.Artist -> base.sortedBy { it.artistsLine.lowercase() }
            DetailTrackSort.Duration -> base.sortedByDescending { it.durationMs }
        }
    }

    if (sortSheetOpen) {
        GlintSortBottomSheet(
            title = if (strings.isEn) "Sort tracks" else "Сортировка",
            options = listOf(
                SortChoice(DetailTrackSort.Original, if (strings.isEn) "Default" else "По умолчанию"),
                SortChoice(DetailTrackSort.Title, if (strings.isEn) "By title" else "По названию"),
                SortChoice(DetailTrackSort.Artist, if (strings.isEn) "By artist" else "По исполнителю"),
                SortChoice(DetailTrackSort.Duration, if (strings.isEn) "By duration" else "По длительности"),
            ),
            selected = trackSort,
            onSelect = { trackSort = it },
            onDismiss = { sortSheetOpen = false },
        )
    }

    if (editOpen) {
        val dialogBg = if (colors.isLight) Color(0xFFF8F8FB) else Color(0xFF17181E)
        val borderCol = if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.11f)
        val canSave = editTitle.trim().isNotEmpty()
        Dialog(
            onDismissRequest = { editOpen = false },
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
                Text(
                    text = if (strings.isEn) "Edit playlist" else "Редактировать плейлист",
                    fontSize = 19.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = (-0.3).sp,
                    color = colors.text,
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CoverImage(
                        url = hiResUrl,
                        contentDescription = p.title,
                        shape = RoundedCornerShape(12.dp),
                        decodePx = 192,
                        modifier = Modifier.size(64.dp),
                    )
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Box(
                                modifier = Modifier
                                    .height(32.dp)
                                    .clip(CircleShape)
                                    .background(colors.chipFill)
                                    .clickable {
                                        Haptics.tick()
                                        coverPicker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                                    }
                                    .padding(horizontal = 12.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = if (p.customCover) {
                                        if (strings.isEn) "Change cover" else "Изменить"
                                    } else {
                                        if (strings.isEn) "Add cover" else "Добавить"
                                    },
                                    fontSize = 12.5.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = colors.text,
                                )
                            }
                            if (p.customCover) {
                                Box(
                                    modifier = Modifier
                                        .height(32.dp)
                                        .clip(CircleShape)
                                        .background(colors.chipFill)
                                        .clickable {
                                            Haptics.tick()
                                            scope.launch {
                                                runCatching { controller.clearPlaylistCover(uid, kind) }
                                                    .onSuccess { updated ->
                                                        if (updated != null) {
                                                            playlist = playlist?.copy(
                                                                coverTemplate = updated.coverTemplate,
                                                                coverUrl = updated.coverUrl,
                                                                customCover = updated.customCover,
                                                            )
                                                        }
                                                        controller.emitToast(if (strings.isEn) "Cover removed" else "Обложка убрана")
                                                    }
                                                    .onFailure {
                                                        controller.emitToast(
                                                            if (strings.isEn) "Couldn't remove cover" else "Не удалось убрать обложку",
                                                            isError = true,
                                                        )
                                                    }
                                            }
                                        }
                                        .padding(horizontal = 12.dp),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(
                                        text = if (strings.isEn) "Remove" else "Убрать",
                                        fontSize = 12.5.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        color = colors.text2,
                                    )
                                }
                            }
                        }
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
                    if (editTitle.isEmpty()) {
                        Text(strings.playlistNameHint, fontSize = 15.sp, color = colors.text3, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                    BasicTextField(
                        value = editTitle,
                        onValueChange = { editTitle = it },
                        singleLine = true,
                        textStyle = TextStyle(color = colors.text, fontSize = 15.sp, fontWeight = FontWeight.Medium),
                        cursorBrush = SolidColor(colors.text),
                        modifier = Modifier.fillMaxWidth(),
                    )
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
                    if (editDesc.isEmpty()) {
                        Text(
                            text = if (strings.isEn) "Add a description" else "Добавьте описание",
                            fontSize = 15.sp,
                            color = colors.text3,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    BasicTextField(
                        value = editDesc,
                        onValueChange = { editDesc = it },
                        singleLine = true,
                        textStyle = TextStyle(color = colors.text, fontSize = 15.sp, fontWeight = FontWeight.Medium),
                        cursorBrush = SolidColor(colors.text),
                        modifier = Modifier.fillMaxWidth(),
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
                                editOpen = false
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(strings.cancel, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, color = colors.text2)
                    }
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(44.dp)
                            .clip(CircleShape)
                            .background(if (canSave) colors.solid else colors.chipFill.copy(alpha = 0.6f))
                            .clickable(enabled = canSave) {
                                val nextTitle = editTitle.trim()
                                val nextDesc = editDesc.trim()
                                editOpen = false
                                scope.launch {
                                    runCatching {
                                        controller.editPlaylist(p.kind, nextTitle, nextDesc, p.title, p.description.orEmpty())
                                    }.onSuccess {
                                        playlist = playlist?.copy(
                                            title = nextTitle,
                                            description = nextDesc.ifBlank { null },
                                        )
                                        Haptics.success()
                                        controller.emitToast(
                                            if (strings.isEn) "Playlist saved" else "Плейлист сохранён",
                                            kind = ToastKind.SUCCESS,
                                        )
                                    }.onFailure {
                                        Haptics.heavy()
                                        controller.emitToast(
                                            if (strings.isEn) "Failed to save playlist" else "Не удалось сохранить плейлист",
                                            isError = true,
                                        )
                                    }
                                }
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = if (strings.isEn) "Save" else "Сохранить",
                            fontSize = 14.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = if (canSave) colors.onSolid else colors.text3,
                        )
                    }
                }
            }
        }
    }

    if (confirmDeleteOpen) {
        GlintConfirmModal(
            title = if (strings.isEn) "Delete playlist?" else "Удалить плейлист?",
            message = if (strings.isEn) {
                "\"${p.title}\" will be deleted on all devices. You can't undo this."
            } else {
                "Плейлист «${p.title}» удалится на всех устройствах. Восстановить его не получится."
            },
            confirmLabel = if (strings.isEn) "Delete playlist" else "Удалить плейлист",
            cancelLabel = strings.cancel,
            destructive = true,
            onConfirm = {
                scope.launch {
                    runCatching { controller.deletePlaylist(p.kind) }
                        .onSuccess {
                            Haptics.success()
                            controller.emitToast(
                                if (strings.isEn) "Playlist deleted" else "Плейлист удалён",
                                kind = ToastKind.INFO,
                            )
                            onBack()
                        }
                        .onFailure {
                            Haptics.heavy()
                            controller.emitToast(
                                if (strings.isEn) "Failed to delete playlist" else "Не удалось удалить плейлист",
                                isError = true,
                            )
                        }
                }
            },
            onDismiss = { confirmDeleteOpen = false },
        )
    }

    if (moreOpen) {
        val allDownloaded = p.tracks.isNotEmpty() && p.tracks.distinctBy { controller.trackDownloadKey(it) }.all {
            !it.available || controller.isDownloaded(it)
        }
        GlintBottomSheet(onDismiss = { moreOpen = false }) {
            GlintSheetHeader(
                title = p.title,
                subtitle = strings.tracksCount(p.tracks.size),
                coverUrl = hiResUrl,
            )
            if (p.tracks.isNotEmpty()) {
                GlintSheetGroup {
                    GlintSheetRow(GlintIcons.Shuffle, strings.shufflePlay) {
                        moreOpen = false
                        if (!playback.shuffle) controller.toggleShuffle()
                        controller.playQueue(p.tracks, 0, p.title)
                    }
                    GlintSheetDivider()
                    GlintSheetRow(
                        icon = if (allDownloaded) GlintIcons.Delete else GlintIcons.Download,
                        label = if (allDownloaded) {
                            if (strings.isEn) "Remove downloads" else "Удалить скачанные"
                        } else {
                            strings.download
                        },
                        destructive = allDownloaded,
                    ) {
                        moreOpen = false
                        if (allDownloaded) controller.deleteDownloads(p.tracks) else controller.askDownload(p.tracks)
                    }
                    if (p.tracks.size > 1) {
                        GlintSheetDivider()
                        GlintSheetRow(GlintIcons.Sort, if (strings.isEn) "Sort tracks" else "Сортировка") {
                            moreOpen = false
                            sortSheetOpen = true
                        }
                    }
                }
            }
            if (isOwner) {
                GlintSheetGroup {
                    GlintSheetRow(
                        icon = GlintIcons.Edit,
                        label = if (strings.isEn) "Edit playlist" else "Редактировать плейлист",
                    ) {
                        moreOpen = false
                        editTitle = p.title
                        editDesc = p.description.orEmpty()
                        editOpen = true
                    }
                    GlintSheetDivider()
                    GlintSheetRow(
                        icon = GlintIcons.Edit,
                        label = if (p.customCover) {
                            if (strings.isEn) "Change cover" else "Изменить обложку"
                        } else {
                            if (strings.isEn) "Add cover" else "Добавить обложку"
                        },
                    ) {
                        moreOpen = false
                        coverPicker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                    }
                    if (p.customCover) {
                        GlintSheetDivider()
                        GlintSheetRow(
                            icon = GlintIcons.Close,
                            label = if (strings.isEn) "Remove cover" else "Убрать обложку",
                        ) {
                            moreOpen = false
                            scope.launch {
                                runCatching { controller.clearPlaylistCover(uid, kind) }
                                    .onSuccess { updated ->
                                        if (updated != null) {
                                            playlist = playlist?.copy(
                                                coverTemplate = updated.coverTemplate,
                                                coverUrl = updated.coverUrl,
                                                customCover = updated.customCover,
                                            )
                                        }
                                        controller.emitToast(if (strings.isEn) "Cover removed" else "Обложка убрана")
                                    }
                                    .onFailure {
                                        controller.emitToast(
                                            if (strings.isEn) "Couldn't remove cover" else "Не удалось убрать обложку",
                                            isError = true,
                                        )
                                    }
                            }
                        }
                    }
                    GlintSheetDivider()
                    GlintSheetRow(
                        icon = if (isPrivate) GlintIcons.Eye else GlintIcons.Lock,
                        label = if (isPrivate) {
                            if (strings.isEn) "Make public" else "Сделать публичным"
                        } else {
                            if (strings.isEn) "Make private" else "Сделать приватным"
                        },
                    ) {
                        moreOpen = false
                        val nextPrivate = !isPrivate
                        scope.launch {
                            runCatching { controller.setPlaylistVisibility(p.kind, nextPrivate) }
                                .onSuccess {
                                    playlist = playlist?.copy(visibility = if (nextPrivate) "private" else "public")
                                    Haptics.tick()
                                    controller.emitToast(
                                        if (nextPrivate) {
                                            if (strings.isEn) "Playlist is now private" else "Плейлист скрыт"
                                        } else {
                                            if (strings.isEn) "Playlist is now public" else "Плейлист открыт"
                                        },
                                    )
                                }
                                .onFailure {
                                    Haptics.heavy()
                                    controller.emitToast(
                                        if (strings.isEn) "Failed to change visibility" else "Не удалось изменить доступ",
                                        isError = true,
                                    )
                                }
                        }
                    }
                }
            }
            GlintSheetGroup {
                GlintSheetRow(GlintIcons.Share, strings.share) {
                    moreOpen = false
                    val intent = Intent(Intent.ACTION_SEND).apply {
                        type = "text/plain"
                        putExtra(Intent.EXTRA_TEXT, "https://music.yandex.ru/users/${p.uid}/playlists/${p.kind}")
                    }
                    context.startActivity(Intent.createChooser(intent, strings.share))
                }
                if (isOwner) {
                    GlintSheetDivider()
                    GlintSheetRow(
                        icon = GlintIcons.Delete,
                        label = if (strings.isEn) "Delete playlist" else "Удалить плейлист",
                        destructive = true,
                    ) {
                        moreOpen = false
                        confirmDeleteOpen = true
                    }
                }
            }
        }
    }

    val detailHaze = remember { HazeState() }
    val frost = if (controller.settings.collectAsState().value.winterFx) 0.72f else 0f
    Box(modifier = Modifier.fillMaxSize()) {
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .hazeSource(detailHaze)
                .background(colors.bg),
            contentPadding = PaddingValues(bottom = bottomPadding.calculateBottomPadding() + 28.dp),
            verticalArrangement = Arrangement.spacedBy(0.dp),
        ) {
            item(key = "pl-hero") {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(
                            Brush.verticalGradient(
                                0.0f to pal.mid.copy(alpha = if (colors.isLight) 0.42f else 0.72f),
                                0.46f to pal.deep.copy(alpha = if (colors.isLight) 0.22f else 0.36f),
                                0.80f to pal.deep.copy(alpha = 0.07f),
                                1.0f to Color.Transparent,
                            ),
                        ),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .statusBarsPadding()
                            .padding(top = 66.dp, bottom = 14.dp, start = 16.dp, end = 16.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(16.dp),
                    ) {
                        if (hasCover) {
                            CoverImage(
                                url = hiResUrl,
                                contentDescription = p.title,
                                shape = RoundedCornerShape(22.dp),
                                decodePx = 640,
                                modifier = Modifier
                                    .size(coverSide)
                                    .shadow(24.dp, RoundedCornerShape(22.dp))
                                    .clickable {
                                        Haptics.light()
                                        onOpenLightbox(hiResUrl!!)
                                    },
                            )
                        } else {
                            Box(
                                modifier = Modifier
                                    .size(coverSide)
                                    .clip(RoundedCornerShape(28.dp))
                                    .background(colors.chipFill)
                                    .then(
                                        if (isOwner) {
                                            Modifier.clickable {
                                                Haptics.light()
                                                coverPicker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                                            }
                                        } else {
                                            Modifier
                                        },
                                    ),
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(
                                    imageVector = GlintIcons.Note,
                                    contentDescription = null,
                                    tint = colors.text3.copy(alpha = 0.72f),
                                    modifier = Modifier.size(60.dp),
                                )
                                if (isOwner) {
                                    Box(
                                        modifier = Modifier
                                            .align(Alignment.BottomCenter)
                                            .padding(bottom = 12.dp)
                                            .height(30.dp)
                                            .clip(CircleShape)
                                            .background(Color(0xD614151A))
                                            .padding(horizontal = 12.dp),
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        Text(
                                            text = if (strings.isEn) "Add cover" else "Добавить обложку",
                                            fontSize = 12.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            color = Color.White,
                                        )
                                    }
                                }
                            }
                        }
                        Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                            modifier = Modifier.padding(horizontal = 8.dp),
                        ) {
                            Text(
                                text = p.title,
                                fontSize = 24.sp,
                                fontWeight = FontWeight.ExtraBold,
                                letterSpacing = (-0.5).sp,
                                lineHeight = 29.sp,
                                color = colors.text,
                                textAlign = TextAlign.Center,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                            )
                            val sub = p.description?.takeIf { it.isNotBlank() }
                                ?: listOfNotNull(
                                    p.ownerName,
                                    strings.tracksCount(p.tracks.size),
                                    if (isOwner && isPrivate) (if (strings.isEn) "Private" else "Приватный") else null,
                                ).joinToString(" · ")
                            if (sub.isNotBlank()) {
                                Text(
                                    text = sub,
                                    fontSize = 14.sp,
                                    color = colors.text2,
                                    textAlign = TextAlign.Center,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            if (isOwner && p.description.isNullOrBlank()) {
                                Text(
                                    text = if (strings.isEn) "Add description..." else "Добавить описание...",
                                    fontSize = 13.sp,
                                    color = colors.text3,
                                    modifier = Modifier
                                        .clip(CircleShape)
                                        .clickable {
                                            Haptics.tick()
                                            editTitle = p.title
                                            editDesc = ""
                                            editOpen = true
                                        }
                                        .padding(horizontal = 10.dp, vertical = 2.dp),
                                )
                            }
                        }

                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
                            verticalAlignment = Alignment.Top,
                        ) {
                            if (!isOwner) {
                                HeroCircleAction(
                                    icon = if (isLiked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                                    caption = if (isLiked) (if (strings.isEn) "Saved" else "В коллекции") else strings.like,
                                    iconTint = if (isLiked) colors.likeRed else colors.text,
                                    bgColor = circleBg,
                                    onClick = { controller.toggleItemLike(FfiLikeable.PLAYLIST, p.key) },
                                )
                            } else if (p.tracks.isEmpty()) {
                                HeroCircleAction(
                                    icon = GlintIcons.Edit,
                                    caption = if (strings.isEn) "Edit" else "Изменить",
                                    iconTint = colors.text,
                                    bgColor = circleBg,
                                    onClick = {
                                        editTitle = p.title
                                        editDesc = p.description.orEmpty()
                                        editOpen = true
                                    },
                                )
                                HeroCircleAction(
                                    icon = GlintIcons.Delete,
                                    caption = if (strings.isEn) "Delete" else "Удалить",
                                    iconTint = Color(0xFFFF6B5E),
                                    bgColor = circleBg,
                                    onClick = { confirmDeleteOpen = true },
                                )
                            }
                            if (p.tracks.isNotEmpty()) {
                                DownloadHeroCircle(
                                    tracks = p.tracks,
                                    downloads = downloads,
                                    circleBg = circleBg,
                                    controller = controller,
                                )
                                HeroCircleAction(
                                    icon = if (playingHere) GlintIcons.Pause else GlintIcons.Play,
                                    caption = if (playingHere) strings.pause else strings.playAll,
                                    iconTint = colors.onSolid,
                                    bgColor = colors.solid,
                                    onClick = {
                                        if (playingFromHere) {
                                            controller.togglePlay()
                                        } else {
                                            controller.playQueue(filteredTracks.ifEmpty { p.tracks }, 0, p.title)
                                        }
                                    },
                                )
                                HeroCircleAction(
                                    icon = GlintIcons.Shuffle,
                                    caption = if (strings.isEn) "Shuffle" else "Вперемешку",
                                    iconTint = colors.text,
                                    bgColor = circleBg,
                                    onClick = {
                                        if (!playback.shuffle) controller.toggleShuffle()
                                        controller.playQueue(p.tracks, 0, p.title)
                                    },
                                )
                            }
                        }
                    }
                }
            }

            if (p.tracks.size > 4) {
                item(key = "pl-search-bar") {
                    val sortActive = trackSort != DetailTrackSort.Original
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp)
                            .padding(top = 4.dp, bottom = 10.dp),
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
            }

            if (p.tracks.isEmpty()) {
                item(key = "pl-empty-state") {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 24.dp, vertical = 28.dp)
                            .clip(RoundedCornerShape(20.dp))
                            .background(colors.blockFill)
                            .padding(horizontal = 24.dp, vertical = 28.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(48.dp)
                                .clip(CircleShape)
                                .background(colors.chipFill),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = GlintIcons.Note,
                                contentDescription = null,
                                tint = colors.text2,
                                modifier = Modifier.size(22.dp),
                            )
                        }
                        Spacer(Modifier.height(2.dp))
                        Text(
                            text = if (strings.isEn) "This playlist is empty" else "В плейлисте пока нет треков",
                            fontSize = 16.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = colors.text,
                            textAlign = TextAlign.Center,
                        )
                        Text(
                            text = if (strings.isEn) {
                                "Add tracks from any track menu"
                            } else {
                                "Добавляйте треки через меню «⋯» у любого трека"
                            },
                            fontSize = 13.sp,
                            lineHeight = 18.sp,
                            color = colors.text3,
                            textAlign = TextAlign.Center,
                        )
                    }
                }
            } else if (filteredTracks.isEmpty()) {
                item(key = "pl-empty") {
                    Box(Modifier.fillMaxWidth().padding(48.dp), contentAlignment = Alignment.Center) {
                        Text(strings.nothingFound, color = colors.text3)
                    }
                }
            } else {
                items(filteredTracks.withIndex().toList(), key = { (i, t) -> "pt-$i-${t.id}" }) { (idx, track) ->
                    TrackRow(
                        track = track,
                        isCurrent = playback.current?.id == track.id,
                        isPlaying = playback.playing,
                        isLiked = likedTracks.contains(track.id),
                        isDownloaded = downloads[track.id]?.status == FfiDownloadStatus.DONE,
                        showLikeIcon = false,
                        onClick = { controller.playQueue(filteredTracks, idx, p.title) },
                        onMoreClick = { onOpenTrackMenu(track) },
                        onOpenArtist = onOpenArtist,
                        modifier = Modifier.padding(horizontal = 6.dp),
                    )
                }
            }

            item(key = "pl-colophon") {
                val totalSecs = p.tracks.sumOf { it.durationMs.toLong() } / 1000L
                val parts = buildList {
                    if (p.tracks.isNotEmpty()) add(strings.tracksCount(p.tracks.size))
                    if (totalSecs >= 60L) add(formatDurationSummary(totalSecs, strings.isEn))
                }
                if (parts.isNotEmpty()) {
                    Text(
                        text = parts.joinToString(" · "),
                        fontSize = 12.sp,
                        color = colors.text3,
                        modifier = Modifier.padding(horizontal = 18.dp, vertical = 14.dp),
                    )
                }
            }
        }

        DetailTopOverlayBar(
            onBack = onBack,
            onMore = { moreOpen = true },
            lightBackground = colors.isLight,
            hazeState = detailHaze,
            frostStrength = frost,
            modifier = Modifier.align(Alignment.TopCenter),
        )
    }
}

@Composable
fun ArtistDetailScreen(
    artistId: String,
    controller: GlintController,
    hazeState: HazeState,
    bottomPadding: PaddingValues,
    onBack: () -> Unit,
    onOpenAlbum: (String) -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenTrackMenu: (FfiTrack) -> Unit,
    onOpenLightbox: (String) -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val context = LocalContext.current
    val config = LocalConfiguration.current
    val scope = rememberCoroutineScope()
    val playback by controller.playback.collectAsState()
    val likedTracks by controller.likedTracks.collectAsState()
    val likedItems by controller.likedItems.collectAsState()
    val dislikedArtists by controller.dislikedArtists.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val settings by controller.settings.collectAsState()
    val paletteMap by controller.paletteMap.collectAsState()

    var page by remember(artistId) { mutableStateOf<FfiArtistPage?>(null) }
    var loading by remember(artistId) { mutableStateOf(true) }
    var showingAllTracks by remember(artistId) { mutableStateOf(false) }
    var allTracks by remember(artistId) { mutableStateOf<List<FfiTrack>?>(null) }
    var loadingAllTracks by remember(artistId) { mutableStateOf(false) }
    var discKind by remember(artistId) { mutableStateOf("all") }
    var discExpanded by remember(artistId) { mutableStateOf(false) }
    var moreOpen by remember { mutableStateOf(false) }
    var bioSheetOpen by remember { mutableStateOf(false) }

    LaunchedEffect(artistId) {
        loading = true
        page = runCatching { controller.fetchArtist(artistId) }.getOrNull()
        page?.artist?.coverUrl?.let { controller.ensurePalette(it) }
        loading = false
    }

    BackHandler(enabled = showingAllTracks) {
        showingAllTracks = false
    }

    val p = page
    if (loading && p == null) {
        DetailHeroSkeleton(roundHero = true)
        return
    }
    if (p == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(strings.nothingFound, color = colors.text2)
        }
        return
    }

    val hiResUrl = p.photoUrls.firstOrNull() ?: p.artist.coverTemplate?.let { coverUrl(it, 1000u) } ?: p.artist.coverUrl
    val isLiked = likedItems.contains("artist:${p.artist.id}")
    val isDisliked = dislikedArtists.contains(p.artist.id)
    val subtitle = p.listeners?.let { "${formatSpaceNumber(it.toLong())} ${strings.listenersMonth}" }.orEmpty()
    val activePresaves = remember(p.upcomingAlbums) { p.upcomingAlbums.filterNot { it.alreadyReleased } }
    val circleBg = if (colors.isLight) Color.Black.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.14f)
    val statusTop = WindowInsets.statusBars.asPaddingValues().calculateTopPadding()
    val heroH = (config.screenWidthDp * 1.14f).coerceIn(404f, 496f).dp + statusTop
    val playingFromHere = !playback.isWave && playback.sourceTitle == p.artist.name && playback.current != null
    val playingHere = playingFromHere && playback.playing
    val isArtistWavePlaying = playback.isWave && playback.wavePreset == "artist:${p.artist.id}" && playback.current != null
    val pal = remember(p.artist.coverUrl, paletteMap) { controller.paletteFor(p.artist.coverUrl) }
    val waveHsl = remember(pal) {
        val hsl = rgbToHsl(pal.accent)
        if (hsl[1] > 0.12f) floatArrayOf(hsl[0], hsl[1].coerceIn(0.54f, 0.90f), hsl[2].coerceIn(0.46f, 0.60f))
        else floatArrayOf(215f, 0.72f, 0.52f)
    }

    if (showingAllTracks) {
        val list = allTracks ?: p.popularTracks
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding(),
            contentPadding = PaddingValues(top = 12.dp, bottom = bottomPadding.calculateBottomPadding() + 28.dp),
            verticalArrangement = Arrangement.spacedBy(0.dp),
        ) {
            item(key = "art-all-hdr") {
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
                                showingAllTracks = false
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(GlintIcons.Back, null, tint = colors.text, modifier = Modifier.size(19.dp))
                    }
                    Column(modifier = Modifier.weight(1f)) {
                        Text(p.artist.name, fontSize = 20.sp, fontWeight = FontWeight.Bold, color = colors.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(strings.tracksCount(list.size), fontSize = 12.5.sp, color = colors.text3)
                    }
                    Box(
                        modifier = Modifier
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(colors.chipFill)
                            .clickable {
                                Haptics.light()
                                if (list.isNotEmpty()) {
                                    if (!playback.shuffle) controller.toggleShuffle()
                                    controller.playQueue(list, 0, p.artist.name)
                                }
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(GlintIcons.Shuffle, strings.shufflePlay, tint = colors.text2, modifier = Modifier.size(18.dp))
                    }
                    Box(
                        modifier = Modifier
                            .size(40.dp)
                            .clip(CircleShape)
                            .background(colors.solid)
                            .clickable {
                                Haptics.light()
                                if (list.isNotEmpty()) controller.playQueue(list, 0, p.artist.name)
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(if (playingHere) GlintIcons.Pause else GlintIcons.Play, strings.playAll, tint = colors.onSolid, modifier = Modifier.size(18.dp))
                    }
                }
            }
            if (loadingAllTracks && allTracks == null) {
                item(key = "art-all-spin") {
                    Box(Modifier.fillMaxWidth().padding(36.dp), contentAlignment = Alignment.Center) {
                        RuneSpinner(color = colors.text2, size = 24.dp)
                    }
                }
            } else {
                items(list.withIndex().toList(), key = { (i, t) -> "aat-$i-${t.id}" }) { (idx, track) ->
                    TrackRow(
                        track = track,
                        isCurrent = playback.current?.id == track.id,
                        isPlaying = playback.playing,
                        isLiked = likedTracks.contains(track.id),
                        isDownloaded = downloads[track.id]?.status == FfiDownloadStatus.DONE,
                        showLikeIcon = false,
                        onClick = { controller.playQueue(list, idx, p.artist.name) },
                        onMoreClick = { onOpenTrackMenu(track) },
                        onOpenArtist = onOpenArtist,
                        modifier = Modifier.padding(horizontal = 6.dp),
                    )
                }
            }
        }
        return
    }

    if (moreOpen) {
        GlintBottomSheet(onDismiss = { moreOpen = false }) {
            GlintSheetHeader(
                title = p.artist.name,
                subtitle = subtitle.takeIf { it.isNotBlank() },
                coverUrl = hiResUrl,
                roundCover = true,
            )
            GlintSheetGroup {
                GlintSheetRow(GlintIcons.Sparkle, if (strings.isEn) "My Wave by artist" else "Моя волна по исполнителю") {
                    moreOpen = false
                    controller.startWave("artist:${p.artist.id}", emptyList(), p.artist.name)
                }
                GlintSheetDivider()
                GlintSheetRow(
                    icon = if (isLiked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                    label = if (isLiked) (if (strings.isEn) "Remove from collection" else "Убрать из коллекции")
                    else (if (strings.isEn) "Add to collection" else "Добавить в коллекцию"),
                    iconTint = if (isLiked) colors.likeRed else null,
                ) {
                    moreOpen = false
                    controller.toggleItemLike(FfiLikeable.ARTIST, p.artist.id)
                }
                GlintSheetDivider()
                GlintSheetRow(
                    icon = GlintIcons.Dislike,
                    label = if (isDisliked) {
                        if (strings.isEn) "Remove from dislikes" else "Убрать из «Не нравится»"
                    } else {
                        strings.dislike
                    },
                    destructive = !isDisliked,
                ) {
                    moreOpen = false
                    controller.toggleDislikeArtist(p.artist)
                }
            }
            GlintSheetGroup {
                var hasBio = false
                if (!p.artist.description.isNullOrBlank()) {
                    GlintSheetRow(GlintIcons.Artist, if (strings.isEn) "About artist" else "Об исполнителе") {
                        moreOpen = false
                        bioSheetOpen = true
                    }
                    hasBio = true
                }
                if (hasBio) GlintSheetDivider()
                GlintSheetRow(GlintIcons.Share, strings.share) {
                    moreOpen = false
                    val intent = Intent(Intent.ACTION_SEND).apply {
                        type = "text/plain"
                        putExtra(Intent.EXTRA_TEXT, "https://music.yandex.ru/artist/${p.artist.id}")
                    }
                    context.startActivity(Intent.createChooser(intent, strings.share))
                }
            }
        }
    }

    if (bioSheetOpen && !p.artist.description.isNullOrBlank()) {
        GlintBottomSheet(onDismiss = { bioSheetOpen = false }, scrollable = true) {
            GlintSheetHeader(
                title = if (strings.isEn) "About artist" else "Об исполнителе",
                subtitle = p.artist.name,
                coverUrl = hiResUrl,
                roundCover = true,
            )
            GlintSheetGroup {
                Text(
                    text = p.artist.description,
                    fontSize = 14.5.sp,
                    lineHeight = 21.sp,
                    color = colors.text2,
                    modifier = Modifier.padding(16.dp),
                )
            }
        }
    }

    val detailHaze = remember { HazeState() }
    val frost = if (controller.settings.collectAsState().value.winterFx) 0.72f else 0f
    Box(modifier = Modifier.fillMaxSize()) {
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .hazeSource(detailHaze)
                .background(colors.bg),
            contentPadding = PaddingValues(bottom = bottomPadding.calculateBottomPadding() + 28.dp),
            verticalArrangement = Arrangement.spacedBy(0.dp),
        ) {

            item(key = "art-hero") {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(heroH)
                        .clickable(enabled = !hiResUrl.isNullOrBlank()) {
                            if (!hiResUrl.isNullOrBlank()) {
                                Haptics.light()
                                onOpenLightbox(hiResUrl)
                            }
                        },
                ) {
                    if (!hiResUrl.isNullOrBlank()) {
                        AsyncImage(
                            model = hiResUrl,
                            contentDescription = p.artist.name,
                            contentScale = ContentScale.Crop,
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(heroH - 16.dp),
                        )
                    } else {
                        Box(Modifier.fillMaxSize().background(colors.surface3))
                    }
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .background(
                                Brush.verticalGradient(
                                    0.0f to colors.bg.copy(alpha = if (colors.isLight) 0.14f else 0.34f),
                                    0.28f to Color.Transparent,
                                    0.55f to Color.Transparent,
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
                            .padding(bottom = 4.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(16.dp),
                    ) {
                        Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(5.dp),
                        ) {
                            Text(
                                text = p.artist.name,
                                fontSize = 30.sp,
                                fontWeight = FontWeight.ExtraBold,
                                letterSpacing = (-0.6).sp,
                                lineHeight = 34.sp,
                                color = colors.text,
                                textAlign = TextAlign.Center,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                            )
                            if (subtitle.isNotBlank()) {
                                Text(
                                    text = subtitle,
                                    fontSize = 13.5.sp,
                                    fontWeight = FontWeight.Medium,
                                    color = colors.text2,
                                    textAlign = TextAlign.Center,
                                )
                            }
                        }

                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
                            verticalAlignment = Alignment.Top,
                        ) {
                            HeroCircleAction(
                                icon = if (isLiked) GlintIcons.HeartFilled else GlintIcons.HeartOutline,
                                caption = if (isLiked) (if (strings.isEn) "Saved" else "В коллекции") else strings.like,
                                iconTint = if (isLiked) colors.likeRed else colors.text,
                                bgColor = circleBg,
                                large = false,
                                onClick = { controller.toggleItemLike(FfiLikeable.ARTIST, p.artist.id) },
                            )
                            HeroCircleAction(
                                icon = GlintIcons.Sparkle,
                                caption = if (strings.isEn) "Wave" else "Волна",
                                iconTint = colors.text,
                                bgColor = circleBg,
                                large = false,
                                onClick = { controller.startWave("artist:${p.artist.id}", emptyList(), p.artist.name) },
                            )
                            if (p.popularTracks.isNotEmpty()) {
                                HeroCircleAction(
                                    icon = if (playingHere) GlintIcons.Pause else GlintIcons.Play,
                                    caption = if (playingHere) strings.pause else strings.playAll,
                                    iconTint = colors.onSolid,
                                    bgColor = colors.solid,
                                    large = false,
                                    onClick = {
                                        if (playingFromHere) {
                                            controller.togglePlay()
                                        } else {
                                            controller.playQueue(p.popularTracks, 0, p.artist.name)
                                        }
                                    },
                                )
                            }
                            HeroCircleAction(
                                icon = GlintIcons.Dislike,
                                caption = if (isDisliked) {
                                    if (strings.isEn) "Hidden" else "Скрыт"
                                } else {
                                    strings.dislike
                                },
                                iconTint = if (isDisliked) Color(0xFFEF5350) else colors.text,
                                bgColor = circleBg,
                                large = false,
                                onClick = { controller.toggleDislikeArtist(p.artist) },
                            )
                        }
                    }
                }
            }

            if (p.popularTracks.isNotEmpty()) {
                item(key = "art-pop-hdr") {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp)
                            .padding(top = 14.dp, bottom = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(
                            text = strings.popularTracks,
                            fontSize = 19.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = (-0.25).sp,
                            color = colors.text,
                        )
                        Row(
                            modifier = Modifier
                                .height(30.dp)
                                .clip(CircleShape)
                                .background(colors.chipFill)
                                .clickable {
                                    Haptics.tick()
                                    showingAllTracks = true
                                    if (allTracks == null && !loadingAllTracks) {
                                        loadingAllTracks = true
                                        scope.launch {
                                            allTracks = runCatching { controller.fetchArtistTracks(p.artist.id) }.getOrNull()
                                                ?.takeIf { it.isNotEmpty() } ?: p.popularTracks
                                            loadingAllTracks = false
                                        }
                                    }
                                }
                                .padding(horizontal = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(3.dp),
                        ) {
                            Text(if (strings.isEn) "All" else "Все", fontSize = 12.5.sp, fontWeight = FontWeight.Medium, color = colors.text2)
                            Icon(GlintIcons.ChevronRight, null, tint = colors.text3, modifier = Modifier.size(14.dp))
                        }
                    }
                }
                items(p.popularTracks.take(5).withIndex().toList(), key = { (i, t) -> "apt-$i-${t.id}" }) { (idx, track) ->
                    TrackRow(
                        track = track,
                        isCurrent = playback.current?.id == track.id,
                        isPlaying = playback.playing,
                        isLiked = likedTracks.contains(track.id),
                        isDownloaded = downloads[track.id]?.status == FfiDownloadStatus.DONE,
                        showLikeIcon = false,
                        onClick = { controller.playQueue(p.popularTracks, idx, p.artist.name) },
                        onMoreClick = { onOpenTrackMenu(track) },
                        onOpenArtist = onOpenArtist,
                        modifier = Modifier.padding(horizontal = 6.dp),
                    )
                }
            }

            item(key = "art-wave-banner") {
                WaveBannerMobile(
                    caption = if (strings.isEn) "My Wave by artist" else "Моя волна по исполнителю",
                    title = p.artist.name,
                    playing = isArtistWavePlaying && playback.playing,
                    loading = isArtistWavePlaying && playback.loading,
                    waveHsl = waveHsl,
                    animate = !settings.reduceMotion,
                    seed = (p.artist.id.hashCode() and 0x3ff).toFloat() + 0.41f,
                    onClick = {
                        Haptics.heavy()
                        if (isArtistWavePlaying) {
                            controller.togglePlay()
                        } else {
                            controller.startWave("artist:${p.artist.id}", emptyList(), p.artist.name)
                        }
                    },
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 14.dp),
                )
            }

            if (activePresaves.isNotEmpty()) {
                item(key = "art-presaves") {
                    Column(
                        modifier = Modifier.padding(bottom = 16.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Text(strings.upcomingRelease, fontSize = 19.sp, fontWeight = FontWeight.Bold, color = colors.text, modifier = Modifier.padding(horizontal = 16.dp))
                        LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                            items(activePresaves, key = { it.id }) { album ->
                                MediaCard(album.title, album.releaseDate?.let { formatReleaseDate(it, strings.isEn) }, album.coverUrl, onClick = { onOpenAlbum(album.id) })
                            }
                        }
                    }
                }
            }

            if (p.albums.isNotEmpty()) {
                item(key = "art-albums") {
                    val filteredDisc = remember(p.albums, discKind) {
                        when (discKind) {
                            "single" -> p.albums.filter { it.kind.equals("single", ignoreCase = true) }
                            "album" -> p.albums.filter { it.kind.isNullOrBlank() || it.kind.equals("album", ignoreCase = true) }
                            else -> p.albums
                        }
                    }
                    Column(
                        modifier = Modifier.padding(bottom = 18.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(strings.discography, fontSize = 19.sp, fontWeight = FontWeight.Bold, color = colors.text)
                            if (filteredDisc.size > 6 || discExpanded) {
                                Row(
                                    modifier = Modifier
                                        .height(30.dp)
                                        .clip(CircleShape)
                                        .background(colors.chipFill)
                                        .clickable {
                                            Haptics.tick()
                                            discExpanded = !discExpanded
                                        }
                                        .padding(horizontal = 12.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Text(
                                        text = if (discExpanded) (if (strings.isEn) "Less" else "Свернуть") else (if (strings.isEn) "All" else "Все"),
                                        fontSize = 12.5.sp,
                                        fontWeight = FontWeight.Medium,
                                        color = colors.text2,
                                    )
                                }
                            }
                        }
                        if (p.albums.size > 6) {
                            val singlesCount = p.albums.count { it.kind.equals("single", ignoreCase = true) }
                            val albumsCount = p.albums.count { it.kind.isNullOrBlank() || it.kind.equals("album", ignoreCase = true) }
                            if (singlesCount > 0 && albumsCount > 0) {
                                LazyRow(
                                    contentPadding = PaddingValues(horizontal = 16.dp),
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    val pills = listOf(
                                        Triple("all", if (strings.isEn) "All" else "Все", p.albums.size),
                                        Triple("album", strings.albums, albumsCount),
                                        Triple("single", if (strings.isEn) "Singles" else "Синглы", singlesCount),
                                    )
                                    items(pills, key = { it.first }) { (k, lbl, cnt) ->
                                        val on = discKind == k
                                        Box(
                                            modifier = Modifier
                                                .height(28.dp)
                                                .clip(CircleShape)
                                                .background(if (on) colors.solid else colors.chipFill)
                                                .clickable {
                                                    Haptics.tick()
                                                    discKind = k
                                                }
                                                .padding(horizontal = 11.dp),
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            Text("$lbl · $cnt", fontSize = 12.sp, fontWeight = FontWeight.Medium, color = if (on) colors.onSolid else colors.text2)
                                        }
                                    }
                                }
                            }
                        }
                        if (discExpanded) {
                            Column(
                                modifier = Modifier.padding(horizontal = 16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                filteredDisc.chunked(2).forEach { pair ->
                                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.fillMaxWidth()) {
                                        pair.forEach { album ->
                                            MediaCard(album.title, album.year?.toString(), album.coverUrl, onClick = { onOpenAlbum(album.id) }, modifier = Modifier.weight(1f))
                                        }
                                        if (pair.size == 1) Spacer(Modifier.weight(1f))
                                    }
                                }
                            }
                        } else {
                            LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                                items(filteredDisc, key = { it.id }) { album ->
                                    MediaCard(album.title, album.year?.toString(), album.coverUrl, onClick = { onOpenAlbum(album.id) })
                                }
                            }
                        }
                    }
                }
            }

            if (p.alsoAlbums.isNotEmpty()) {
                item(key = "art-also") {
                    Column(
                        modifier = Modifier.padding(bottom = 18.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Text(
                            text = if (strings.isEn) "Also appears on" else "Также встречается",
                            fontSize = 19.sp,
                            fontWeight = FontWeight.Bold,
                            color = colors.text,
                            modifier = Modifier.padding(horizontal = 16.dp),
                        )
                        LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                            items(p.alsoAlbums, key = { "also-${it.id}" }) { album ->
                                MediaCard(album.title, album.year?.toString(), album.coverUrl, onClick = { onOpenAlbum(album.id) })
                            }
                        }
                    }
                }
            }

            if (!p.artist.description.isNullOrBlank()) {
                item(key = "art-bio-card") {
                    val cardBg = if (colors.isLight) Color(0xFFF2F2F5) else Color(0xFF0A0A0D)
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp)
                            .padding(bottom = 18.dp)
                            .clip(RoundedCornerShape(18.dp))
                            .background(cardBg)
                            .clickable {
                                Haptics.tick()
                                bioSheetOpen = true
                            }
                            .padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text(
                            text = if (strings.isEn) "About artist" else "Об исполнителе",
                            fontSize = 17.sp,
                            fontWeight = FontWeight.Bold,
                            color = colors.text,
                        )
                        Text(
                            text = p.artist.description,
                            fontSize = 13.5.sp,
                            lineHeight = 19.sp,
                            color = colors.text2,
                            maxLines = 3,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = if (strings.isEn) "More" else "Ещё",
                            fontSize = 13.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = colors.text3,
                        )
                    }
                }
            }

            if (p.similarArtists.isNotEmpty()) {
                item(key = "art-similar") {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(strings.similarArtists, fontSize = 19.sp, fontWeight = FontWeight.Bold, color = colors.text, modifier = Modifier.padding(horizontal = 16.dp))
                        LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                            items(p.similarArtists, key = { it.id }) { artist ->
                                MediaCard(artist.name, null, artist.coverUrl, round = true, width = 116.dp, onClick = { onOpenArtist(artist.id) })
                            }
                        }
                    }
                }
            }
        }

        DetailTopOverlayBar(
            onBack = onBack,
            onMore = { moreOpen = true },
            lightBackground = false,
            hazeState = detailHaze,
            frostStrength = frost,
            modifier = Modifier.align(Alignment.TopCenter),
        )
    }
}

@Composable
fun MixCollectionScreen(
    target: String,
    title: String,
    controller: GlintController,
    hazeState: HazeState,
    bottomPadding: PaddingValues,
    onBack: () -> Unit,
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

    var shelves by remember(target) { mutableStateOf<List<FfiShelf>>(emptyList()) }
    var loading by remember(target) { mutableStateOf(true) }

    LaunchedEffect(target) {
        loading = true
        shelves = runCatching { controller.fetchMixCollection(target) }.getOrDefault(emptyList())
        loading = false
    }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding(),
        contentPadding = PaddingValues(top = 12.dp, bottom = bottomPadding.calculateBottomPadding() + 28.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        item(key = "mix-hdr") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp),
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
                Text(title, fontSize = 22.sp, fontWeight = FontWeight.Bold, color = colors.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }

        if (loading) {
            item(key = "mix-load") {
                Column(verticalArrangement = Arrangement.spacedBy(24.dp)) {
                    CardShelfBones(cardCount = 3, cardSize = 148.dp)
                    CardShelfBones(cardCount = 3, cardSize = 148.dp)
                }
            }
        } else {
            items(shelves.withIndex().toList(), key = { (i, s) -> "ms-$i-${s.title}" }) { (_, shelf) ->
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
        }
    }
}

@Composable
fun ImageLightboxOverlay(
    url: String,
    onDismiss: () -> Unit,
) {
    BackHandler {
        onDismiss()
    }
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color.Black.copy(alpha = 0.92f))
            .clickable {
                Haptics.tick()
                onDismiss()
            },
        contentAlignment = Alignment.Center,
    ) {
        AsyncImage(
            model = url,
            contentDescription = null,
            contentScale = ContentScale.Fit,
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp)
                .clip(RoundedCornerShape(18.dp)),
        )
        Box(
            modifier = Modifier
                .align(Alignment.TopEnd)
                .statusBarsPadding()
                .padding(18.dp)
                .size(40.dp)
                .clip(CircleShape)
                .background(Color.White.copy(alpha = 0.14f))
                .clickable {
                    Haptics.tick()
                    onDismiss()
                },
            contentAlignment = Alignment.Center,
        ) {
            Icon(GlintIcons.Close, null, tint = Color.White, modifier = Modifier.size(18.dp))
        }
    }
}

private val MONTHS_EN = arrayOf(
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
)

private val MONTHS_RU = arrayOf(
    "января", "февраля", "марта", "апреля", "мая", "июня",
    "июля", "августа", "сентября", "октября", "ноября", "декабря",
)

private fun formatReleaseDate(raw: String, isEn: Boolean): String {
    val trimmed = raw.trim()
    val head = if (trimmed.length >= 10) trimmed.substring(0, 10) else return trimmed
    val parts = head.split('-')
    if (parts.size != 3) return trimmed
    val year = parts[0].toIntOrNull() ?: return trimmed
    val month = parts[1].toIntOrNull() ?: return trimmed
    val day = parts[2].toIntOrNull() ?: return trimmed
    if (month !in 1..12 || day !in 1..31) return trimmed
    val monthName = (if (isEn) MONTHS_EN else MONTHS_RU)[month - 1]
    return "$day $monthName $year"
}
