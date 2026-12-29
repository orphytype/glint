package io.github.orphytype.glint.ui.screens.settings

import android.content.Intent
import android.net.Uri
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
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
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.chrisbanes.haze.HazeState
import io.github.orphytype.glint.BuildConfig
import io.github.orphytype.glint.core.AppUpdateState
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.core.SessionState
import io.github.orphytype.glint.model.FfiQuality
import io.github.orphytype.glint.ui.components.CoverImage
import io.github.orphytype.glint.ui.components.GlintBottomSheet
import io.github.orphytype.glint.ui.components.GlintConfirmModal
import io.github.orphytype.glint.ui.components.GlintSheetHeader
import io.github.orphytype.glint.ui.components.RuneSpinner
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.screens.login.GlintBrandMark
import io.github.orphytype.glint.ui.theme.GlintTheme
import kotlin.math.abs
import kotlin.math.roundToInt

private val EQ_HZ_LABELS = listOf("32", "63", "125", "250", "500", "1k", "2k", "4k", "8k", "16k")
private val STORE_COLORS = listOf(Color(0xFF5E5CE6), Color(0xFF30B158), Color(0xFFFF9F0A))

@Composable
fun SettingsScreen(
    controller: GlintController,
    hazeState: HazeState,
    bottomPadding: PaddingValues,
    scrollToUpdates: Boolean = false,
    onScrolledToUpdates: () -> Unit = {},
    onBack: () -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val context = LocalContext.current
    val settings by controller.settings.collectAsState()
    val session by controller.session.collectAsState()
    val updateState by controller.updateState.collectAsState()
    val account = (session as? SessionState.LoggedIn)?.account

    var revealLogin by remember { mutableStateOf(false) }
    var cacheStats by remember { mutableStateOf(controller.cacheStats()) }
    var eqSheetOpen by remember { mutableStateOf(false) }
    var lyricsSheetOpen by remember { mutableStateOf(false) }
    var whatsNewOpen by remember { mutableStateOf(false) }
    var confirmClearStorage by remember { mutableStateOf(false) }
    var confirmSignOut by remember { mutableStateOf(false) }

    val listState = rememberLazyListState()
    LaunchedEffect(scrollToUpdates, account != null) {
        if (scrollToUpdates) {
            val aboutIndex = if (account != null) 4 else 3
            listState.animateScrollToItem(aboutIndex)
            onScrolledToUpdates()
        }
    }

    fun openUrl(url: String) {
        Haptics.light()
        runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) }
    }

    if (confirmClearStorage) {
        GlintConfirmModal(
            title = if (strings.isEn) "Delete all downloaded tracks?" else "Удалить все скачанные треки?",
            message = if (strings.isEn) {
                "All offline tracks will be removed from this device. Your library and playlists stay intact."
            } else {
                "Все скачанные треки удалятся с этого устройства. Медиатека и плейлисты останутся."
            },
            confirmLabel = if (strings.isEn) "Delete downloads" else "Удалить загрузки",
            cancelLabel = strings.cancel,
            destructive = true,
            onConfirm = {
                controller.clearDownloads()
                cacheStats = controller.cacheStats()
                controller.emitToast(if (strings.isEn) "Downloads removed" else "Загрузки удалены")
            },
            onDismiss = { confirmClearStorage = false },
        )
    }

    if (confirmSignOut) {
        GlintConfirmModal(
            title = if (strings.isEn) "Sign out?" else "Выйти из аккаунта?",
            message = if (strings.isEn) {
                "Downloaded tracks stay on this device. You will need to sign in again to access your library."
            } else {
                "Скачанные треки останутся на устройстве. Чтобы снова открыть медиатеку, потребуется войти в аккаунт."
            },
            confirmLabel = strings.signOut,
            cancelLabel = strings.cancel,
            destructive = true,
            onConfirm = { controller.logout() },
            onDismiss = { confirmSignOut = false },
        )
    }

    if (whatsNewOpen) {
        WhatsNewBottomSheet(
            onOpenReleasePage = {
                openUrl("https://github.com/orphytype/glint/releases/tag/v${BuildConfig.VERSION_NAME}")
            },
            onDismiss = { whatsNewOpen = false },
        )
    }

    if (eqSheetOpen) {
        GlintBottomSheet(onDismiss = { eqSheetOpen = false }, scrollable = true) {
            GlintSheetHeader(
                title = strings.equalizer,
                subtitle = if (settings.eqEnabled) {
                    if (strings.isEn) "10-band graphic equalizer" else "10-полосный эквалайзер"
                } else {
                    if (strings.isEn) "Disabled" else "Выключен"
                },
            )
            SettingsGroupCard(title = null) {
                SettingsToggleRow(
                    title = if (strings.isEn) "Enable equalizer" else "Включить эквалайзер",
                    checked = settings.eqEnabled,
                    onCheckedChange = { on -> controller.setEq(on, settings.eqPreamp, settings.eqGains) },
                )
                AnimatedVisibility(visible = settings.eqEnabled) {
                    Column {
                        SettingsSep()
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState())
                                .padding(horizontal = 12.dp, vertical = 10.dp),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            controller.allEqPresets.forEach { preset ->
                                val matched = settings.eqGains.size == preset.gains.size &&
                                    settings.eqGains.indices.all { i -> abs(settings.eqGains[i] - preset.gains[i]) < 0.2f }
                                Box(
                                    modifier = Modifier
                                        .height(32.dp)
                                        .clip(CircleShape)
                                        .background(if (matched) colors.solid else colors.chipFill)
                                        .clickable {
                                            Haptics.tick()
                                            controller.setEq(true, settings.eqPreamp, preset.gains)
                                        }
                                        .padding(horizontal = 13.dp),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(
                                        text = eqPresetTitle(preset.name, strings.isEn),
                                        fontSize = 12.5.sp,
                                        fontWeight = if (matched) FontWeight.SemiBold else FontWeight.Medium,
                                        color = if (matched) colors.onSolid else colors.text2,
                                    )
                                }
                            }
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 6.dp, vertical = 14.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            for (i in 0 until 10) {
                                val gain = settings.eqGains.getOrElse(i) { 0f }
                                VerticalEqBand(
                                    hz = EQ_HZ_LABELS[i],
                                    gainDb = gain,
                                    onChange = { nextGain ->
                                        val next = settings.eqGains.toMutableList()
                                        while (next.size < 10) next.add(0f)
                                        next[i] = nextGain
                                        controller.setEq(true, settings.eqPreamp, next)
                                    },
                                    modifier = Modifier.weight(1f),
                                )
                            }
                        }
                    }
                }
            }
        }
    }

    if (lyricsSheetOpen) {
        GlintBottomSheet(onDismiss = { lyricsSheetOpen = false }) {
            GlintSheetHeader(
                title = strings.lyrics,
                subtitle = if (strings.isEn) "Font, size and text alignment" else "Шрифт, размер и выравнивание текста",
            )
            SettingsGroupCard(title = null) {
                SettingsSegmentedRow(
                    title = if (strings.isEn) "Font" else "Шрифт",
                    options = listOf("Onest", "Cormorant"),
                    selectedIndex = settings.lyricFont.coerceIn(0, 1),
                    onSelect = { idx -> controller.updateSettings { it.copy(lyricFont = idx) } },
                )
                SettingsSep()
                SettingsSegmentedRow(
                    title = if (strings.isEn) "Text size" else "Размер текста",
                    options = if (strings.isEn) listOf("Small", "Medium", "Large") else listOf("Мелкий", "Средний", "Крупный"),
                    selectedIndex = settings.lyricSize.coerceIn(0, 2),
                    onSelect = { idx -> controller.updateSettings { it.copy(lyricSize = idx) } },
                )
                SettingsSep()
                SettingsSegmentedRow(
                    title = if (strings.isEn) "Alignment" else "Выравнивание",
                    options = if (strings.isEn) listOf("Left", "Center", "Right") else listOf("Слева", "По центру", "Справа"),
                    selectedIndex = settings.lyricAlign.coerceIn(0, 2),
                    onSelect = { idx -> controller.updateSettings { it.copy(lyricAlign = idx) } },
                )
            }
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bg)
            .statusBarsPadding(),
    ) {

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(56.dp)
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
            Text(
                text = strings.navSettings,
                fontSize = 24.sp,
                fontWeight = FontWeight.ExtraBold,
                letterSpacing = (-0.5).sp,
                color = colors.text,
            )
        }

        LazyColumn(
            state = listState,
            modifier = Modifier.weight(1f),
            contentPadding = PaddingValues(
                start = 16.dp,
                end = 16.dp,
                top = 6.dp,
                bottom = bottomPadding.calculateBottomPadding() + 36.dp,
            ),
            verticalArrangement = Arrangement.spacedBy(20.dp),
        ) {

            if (account != null) {
                item(key = "set-account") {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(18.dp))
                            .background(colors.blockFill)
                            .padding(14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        CoverImage(
                            url = account.avatarUrl,
                            contentDescription = account.displayName,
                            shape = CircleShape,
                            decodePx = 128,
                            modifier = Modifier.size(46.dp),
                        )
                        Column(
                            modifier = Modifier
                                .weight(1f)
                                .clickable { revealLogin = !revealLogin },
                            verticalArrangement = Arrangement.spacedBy(2.dp),
                        ) {
                            Text(
                                text = account.displayName.ifBlank { account.login },
                                fontSize = 15.5.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = colors.text,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            val masked = "•".repeat(account.login.length.coerceIn(6, 10))
                            Text(
                                text = if (revealLogin) account.login else masked,
                                fontSize = 13.sp,
                                color = if (revealLogin) colors.text2 else colors.text3,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Box(
                            modifier = Modifier
                                .height(34.dp)
                                .clip(CircleShape)
                                .background(colors.chipFill)
                                .clickable {
                                    Haptics.tick()
                                    confirmSignOut = true
                                }
                                .padding(horizontal = 13.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = if (strings.isEn) "Sign out" else "Выйти",
                                fontSize = 13.sp,
                                fontWeight = FontWeight.Medium,
                                color = colors.text2,
                            )
                        }
                    }
                }
            }

            item(key = "set-playback") {
                val eqLabel = if (!settings.eqEnabled) {
                    if (strings.isEn) "Off" else "Выкл"
                } else {
                    val matched = controller.allEqPresets.firstOrNull { preset ->
                        settings.eqGains.size == preset.gains.size &&
                            settings.eqGains.indices.all { i -> abs(settings.eqGains[i] - preset.gains[i]) < 0.2f }
                    }
                    matched?.let { eqPresetTitle(it.name, strings.isEn) } ?: (if (strings.isEn) "Custom" else "Свой")
                }
                val qKeys = listOf("Saver", "Balanced", "Best")
                val cfVals = listOf(0, 2, 4, 6, 8, 12)
                val cfLabels = if (strings.isEn) listOf("Off", "2s", "4s", "6s", "8s", "12s") else listOf("Выкл", "2с", "4с", "6с", "8с", "12с")
                val cfIdx = cfVals.indices.minByOrNull { abs(cfVals[it] - settings.crossfadeSecs) } ?: 0

                SettingsGroupCard(title = if (strings.isEn) "Playback & audio" else "Воспроизведение и звук") {
                    SettingsSegmentedRow(
                        title = strings.quality,
                        options = if (strings.isEn) listOf("Saver", "Balanced", "FLAC") else listOf("Эконом.", "Оптим.", "FLAC"),
                        selectedIndex = qKeys.indexOf(settings.quality).coerceAtLeast(1),
                        onSelect = { idx ->
                            val ffiQ = when (idx) {
                                0 -> FfiQuality.SAVER
                                2 -> FfiQuality.BEST
                                else -> FfiQuality.BALANCED
                            }
                            controller.setQuality(ffiQ)
                        },
                    )
                    SettingsSep()
                    SettingsNavRow(
                        title = strings.equalizer,
                        value = eqLabel,
                        onClick = { eqSheetOpen = true },
                    )
                    SettingsSep()
                    SettingsToggleRow(
                        title = strings.normalizeVolume,
                        subtitle = if (strings.isEn) "Match loudness across tracks" else "Выравнивает громкость между треками",
                        checked = settings.normalizeVolume,
                        onCheckedChange = { on -> controller.updateSettings { it.copy(normalizeVolume = on) } },
                    )
                    SettingsSep()
                    SettingsSegmentedRow(
                        title = if (strings.isEn) "Crossfade" else "Кроссфейд",
                        options = cfLabels,
                        selectedIndex = cfIdx,
                        onSelect = { idx -> controller.updateSettings { it.copy(crossfadeSecs = cfVals[idx]) } },
                    )
                    SettingsSep()
                    SettingsToggleRow(
                        title = strings.fkcensor,
                        subtitle = strings.fkcensorSub,
                        checked = settings.fkcensor,
                        onCheckedChange = { on -> controller.updateSettings { it.copy(fkcensor = on) } },
                    )
                    SettingsSep()
                    SettingsToggleRow(
                        title = strings.lessAi,
                        subtitle = strings.lessAiSub,
                        checked = settings.lessAi,
                        onCheckedChange = { on -> controller.updateSettings { it.copy(lessAi = on) } },
                    )
                }
            }

            item(key = "set-appearance") {
                val themeIdx = when (settings.theme) {
                    "Light" -> 1
                    "System" -> 2
                    else -> 0
                }
                val fontName = if (settings.lyricFont == 1) "Cormorant" else "Onest"
                val sizeName = when (settings.lyricSize) {
                    0 -> if (strings.isEn) "Small" else "Мелкий"
                    2 -> if (strings.isEn) "Large" else "Крупный"
                    else -> if (strings.isEn) "Medium" else "Средний"
                }

                SettingsGroupCard(title = if (strings.isEn) "Appearance" else "Оформление") {
                    SettingsSegmentedRow(
                        title = strings.theme,
                        options = listOf(strings.themeDark, strings.themeLight, strings.themeSystem),
                        selectedIndex = themeIdx,
                        onSelect = { idx ->
                            val t = listOf("Dark", "Light", "System")[idx]
                            controller.updateSettings { it.copy(theme = t) }
                        },
                    )
                    SettingsSep()
                    SettingsSegmentedRow(
                        title = strings.language,
                        options = listOf("English", "Русский"),
                        selectedIndex = if (settings.lang == "en") 0 else 1,
                        onSelect = { idx -> controller.updateSettings { it.copy(lang = if (idx == 0) "en" else "ru") } },
                    )
                    SettingsSep()
                    SettingsSegmentedRow(
                        title = if (strings.isEn) "Home screen style" else "Стиль главного экрана",
                        options = if (strings.isEn) listOf("Glass", "Classic") else listOf("Стекло", "Классика"),
                        selectedIndex = settings.waveStyle.coerceIn(0, 1),
                        onSelect = { idx -> controller.updateSettings { it.copy(waveStyle = idx) } },
                    )
                    SettingsSep()
                    SettingsSegmentedRow(
                        title = if (strings.isEn) "Cover size" else "Размер обложки",
                        options = if (strings.isEn) listOf("Small", "Medium", "Large") else listOf("Мелкая", "Средняя", "Крупная"),
                        selectedIndex = settings.homeCoverSize.coerceIn(0, 2),
                        onSelect = { idx -> controller.updateSettings { it.copy(homeCoverSize = idx) } },
                    )
                    SettingsSep()
                    SettingsNavRow(
                        title = strings.lyrics,
                        value = "$fontName · $sizeName",
                        onClick = { lyricsSheetOpen = true },
                    )
                    SettingsSep()
                    SettingsToggleRow(
                        title = strings.seasonalIcon,
                        subtitle = strings.seasonalIconSub,
                        checked = settings.seasonalIcon,
                        onCheckedChange = { on -> controller.updateSettings { it.copy(seasonalIcon = on) } },
                    )
                    SettingsSep()
                    SettingsToggleRow(
                        title = strings.winterFx,
                        subtitle = if (strings.isEn) "Falling snow and icy glass panels" else "Падающий снег и ледяной эффект на панелях",
                        checked = settings.winterFx,
                        onCheckedChange = { on -> controller.updateSettings { it.copy(winterFx = on) } },
                    )
                    AnimatedVisibility(visible = settings.winterFx) {
                        val styleOpts = listOf("Flakes", "Mixed", "Snow")
                        val densOpts = listOf("Light", "Normal", "Heavy")
                        Column {
                            SettingsSep()
                            SettingsSegmentedRow(
                                title = strings.snowStyle,
                                options = if (strings.isEn) listOf("Flakes", "Mixed", "Dots") else listOf("Снежинки", "Смешанный", "Точки"),
                                selectedIndex = styleOpts.indexOf(settings.snowStyle).coerceAtLeast(0),
                                onSelect = { idx -> controller.updateSettings { it.copy(snowStyle = styleOpts[idx]) } },
                            )
                            SettingsSep()
                            SettingsSegmentedRow(
                                title = strings.snowDensity,
                                options = if (strings.isEn) listOf("Light", "Normal", "Heavy") else listOf("Лёгкий", "Средний", "Густой"),
                                selectedIndex = densOpts.indexOf(settings.snowDensity).coerceAtLeast(1),
                                onSelect = { idx -> controller.updateSettings { it.copy(snowDensity = densOpts[idx]) } },
                            )
                        }
                    }
                    SettingsSep()
                    SettingsToggleRow(
                        title = strings.reduceMotion,
                        subtitle = if (strings.isEn) "Simplify transitions and ambient motion" else "Упростить анимации и движение фона",
                        checked = settings.reduceMotion,
                        onCheckedChange = { on -> controller.updateSettings { it.copy(reduceMotion = on) } },
                    )
                    SettingsSep()
                    SettingsToggleRow(
                        title = strings.showFps,
                        subtitle = strings.showFpsSub,
                        checked = settings.showFps,
                        onCheckedChange = { on -> controller.updateSettings { it.copy(showFps = on) } },
                    )
                }
            }

            item(key = "set-storage") {
                val imgBytes = 0L
                val audioBytes = cacheStats.downloadsAudioBytes.toLong()
                val metaBytes = cacheStats.downloadsMetaBytes.toLong()
                val totalBytes = imgBytes + audioBytes + metaBytes

                SettingsGroupCard(title = if (strings.isEn) "Storage & data" else "Память и данные") {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(14.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(
                                    text = if (strings.isEn) "Offline storage" else "Занято офлайн",
                                    fontSize = 12.5.sp,
                                    color = colors.text3,
                                )
                                Text(
                                    text = formatStorageBytes(totalBytes, strings.isEn),
                                    fontSize = 24.sp,
                                    fontWeight = FontWeight.Bold,
                                    letterSpacing = (-0.5).sp,
                                    color = colors.text,
                                )
                            }
                            if (totalBytes > 0L) {
                                SettingsPillButton(
                                    label = if (strings.isEn) "Clear" else "Очистить",
                                    destructive = true,
                                    onClick = { confirmClearStorage = true },
                                )
                            } else {
                                Text(
                                    text = if (strings.isEn) "Empty" else "Пусто",
                                    fontSize = 13.sp,
                                    color = colors.text3,
                                )
                            }
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(8.dp)
                                .clip(RoundedCornerShape(4.dp))
                                .background(colors.chipFill),
                            horizontalArrangement = Arrangement.spacedBy(2.dp),
                        ) {
                            if (totalBytes > 0L) {
                                listOf(imgBytes, audioBytes, metaBytes).forEachIndexed { i, b ->
                                    if (b > 0L) {
                                        Box(
                                            modifier = Modifier
                                                .weight((b.toFloat() / totalBytes.toFloat()).coerceAtLeast(0.04f))
                                                .fillMaxHeight()
                                                .background(STORE_COLORS[i]),
                                        )
                                    }
                                }
                            }
                        }
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                        ) {
                            val labels = if (strings.isEn) listOf("Covers", "Audio", "Data") else listOf("Обложки", "Аудио", "Данные")
                            val vals = listOf(imgBytes, audioBytes, metaBytes)
                            labels.forEachIndexed { i, lbl ->
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(5.dp),
                                ) {
                                    Box(Modifier.size(7.dp).clip(CircleShape).background(STORE_COLORS[i]))
                                    Text(lbl, fontSize = 12.sp, color = colors.text2)
                                    Text(formatStorageBytes(vals[i], strings.isEn), fontSize = 12.sp, color = colors.text3)
                                }
                            }
                        }
                    }

                    SettingsSep()
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = if (strings.isEn) "Search history" else "История поиска",
                                fontSize = 15.sp,
                                fontWeight = FontWeight.Medium,
                                color = colors.text,
                            )
                            Text(
                                text = if (settings.searchHistory.isEmpty()) {
                                    if (strings.isEn) "Empty" else "Пусто"
                                } else {
                                    if (strings.isEn) "${settings.searchHistory.size} saved" else "Записей: ${settings.searchHistory.size}"
                                },
                                fontSize = 12.5.sp,
                                color = colors.text3,
                            )
                        }
                        if (settings.searchHistory.isNotEmpty()) {
                            SettingsPillButton(
                                label = if (strings.isEn) "Clear" else "Очистить",
                                onClick = {
                                    controller.updateSettings { it.copy(searchHistory = emptyList()) }
                                    controller.emitToast(if (strings.isEn) "History cleared" else "История очищена")
                                },
                            )
                        }
                    }
                }
            }

            item(key = "set-about") {
                SettingsGroupCard(title = if (strings.isEn) "About" else "О приложении") {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        GlintBrandMark(size = 44.dp)
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Text("Glint", fontSize = 16.sp, fontWeight = FontWeight.Bold, color = colors.text)
                                Box(
                                    modifier = Modifier
                                        .clip(CircleShape)
                                        .background(colors.chipFill)
                                        .padding(horizontal = 8.dp, vertical = 2.dp),
                                ) {
                                    Text("v${BuildConfig.VERSION_NAME}", fontSize = 11.5.sp, color = colors.text2)
                                }
                            }
                            Text(
                                text = if (strings.isEn) "Unofficial Yandex Music client" else "Неофициальный клиент Яндекс Музыки",
                                fontSize = 13.sp,
                                color = colors.text2,
                            )
                        }
                        SettingsPillButton(
                            label = strings.whatsNew,
                            onClick = { whatsNewOpen = true },
                        )
                    }
                    SettingsSep()

                    NativeUpdateSection(
                        state = updateState,
                        isEn = strings.isEn,
                        upToDateLabel = strings.upToDate,
                        onCheck = { controller.checkForUpdates(notifyIfLatest = true, latestMsg = strings.upToDate) },
                        onDownloadOrInstall = { info -> controller.downloadAndInstallUpdate(info) },
                        onOpenPermissionSettings = { controller.openInstallPermissionSettings() },
                        onOpenReleasePage = { version ->
                            val url = if (!version.isNullOrBlank()) {
                                "https://github.com/orphytype/glint/releases/tag/v${version.removePrefix("v")}"
                            } else {
                                "https://github.com/orphytype/glint/releases/latest"
                            }
                            openUrl(url)
                        },
                    )
                    SettingsSep()
                    SettingsToggleRow(
                        title = if (strings.isEn) "Check when Glint starts" else "Проверять при запуске",
                        checked = settings.autoUpdate,
                        onCheckedChange = { on -> controller.updateSettings { it.copy(autoUpdate = on) } },
                    )
                    SettingsSep()
                    SettingsLinkRow(
                        icon = GlintIcons.External,
                        title = if (strings.isEn) "Source code" else "Исходный код",
                        onClick = { openUrl("https://github.com/orphytype/glint") },
                    )
                    SettingsSep()
                    SettingsLinkRow(
                        icon = GlintIcons.Info,
                        title = if (strings.isEn) "Report an issue" else "Сообщить об ошибке",
                        onClick = { openUrl("https://github.com/orphytype/glint/issues") },
                    )
                }
            }

            item(key = "set-donate") {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(18.dp))
                        .background(colors.blockFill)
                        .clickable { openUrl("https://pay.cloudtips.ru/p/4516ec71") }
                        .padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Icon(GlintIcons.HeartOutline, null, tint = colors.text2, modifier = Modifier.size(16.dp))
                        Text(strings.supportAuthorTitle, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = colors.text)
                    }
                    Text(
                        text = strings.supportAuthorDesc,
                        fontSize = 13.sp,
                        lineHeight = 18.sp,
                        color = colors.text2,
                    )
                    SettingsPillButton(
                        label = strings.supportAuthorButton,
                        onClick = { openUrl("https://pay.cloudtips.ru/p/4516ec71") },
                        modifier = Modifier.padding(top = 2.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun NativeUpdateSection(
    state: AppUpdateState,
    isEn: Boolean,
    upToDateLabel: String,
    onCheck: () -> Unit,
    onDownloadOrInstall: (io.github.orphytype.glint.model.FfiUpdateInfo) -> Unit,
    onOpenPermissionSettings: () -> Unit,
    onOpenReleasePage: (String?) -> Unit,
) {
    val colors = GlintTheme.colors
    val releaseInfo = when (state) {
        is AppUpdateState.Available -> state.info
        is AppUpdateState.Downloading -> state.info
        is AppUpdateState.Ready -> state.info
        is AppUpdateState.NeedsPermission -> state.info
        is AppUpdateState.Installing -> state.info
        is AppUpdateState.Failed -> state.info
        else -> null
    }
    val title = when (state) {
        AppUpdateState.Idle -> if (isEn) "App updates" else "Обновления"
        AppUpdateState.Checking -> if (isEn) "Checking for updates..." else "Проверяем обновления..."
        AppUpdateState.UpToDate -> upToDateLabel
        is AppUpdateState.Available -> if (isEn) "Update v${state.info.version} available" else "Доступна версия v${state.info.version}"
        is AppUpdateState.Downloading -> if (isEn) "Downloading v${state.info.version}" else "Скачивается v${state.info.version}"
        is AppUpdateState.Ready -> if (isEn) "Ready to install v${state.info.version}" else "Готово к установке v${state.info.version}"
        is AppUpdateState.NeedsPermission -> if (isEn) "Allow app installs" else "Нужно разрешение Android"
        is AppUpdateState.Installing -> if (isEn) "Confirm installation" else "Подтвердите установку"
        is AppUpdateState.Failed -> if (isEn) "Update failed" else "Не удалось обновить"
    }
    val subtitle = when (state) {
        AppUpdateState.Idle -> if (isEn) "Current version: v${BuildConfig.VERSION_NAME}" else "Текущая версия: v${BuildConfig.VERSION_NAME}"
        AppUpdateState.Checking -> if (isEn) "Checking GitHub Releases" else "Проверяем релизы на GitHub"
        AppUpdateState.UpToDate -> if (isEn) "Current version: v${BuildConfig.VERSION_NAME}" else "Текущая версия: v${BuildConfig.VERSION_NAME}"
        is AppUpdateState.Available -> {
            val sz = state.info.sizeBytes.toLong()
            if (sz > 0L) {
                if (isEn) "APK size: ${formatStorageBytes(sz, true)}" else "Размер APK: ${formatStorageBytes(sz, false)}"
            } else {
                if (isEn) "Tap Download to fetch the APK." else "Нажмите «Скачать», чтобы загрузить APK."
            }
        }
        is AppUpdateState.Downloading -> {
            val pct = if (state.totalBytes > 0L) ((state.doneBytes * 100L) / state.totalBytes).coerceIn(0L, 100L) else 0L
            if (state.totalBytes > 0L) {
                "${formatStorageBytes(state.doneBytes, isEn)} / ${formatStorageBytes(state.totalBytes, isEn)} · $pct%"
            } else {
                formatStorageBytes(state.doneBytes, isEn)
            }
        }
        is AppUpdateState.Ready -> if (isEn) {
            "APK downloaded and verified. Tap Install to open Android installer."
        } else {
            "APK скачан и проверен. Нажмите «Установить», чтобы открыть установщик Android."
        }
        is AppUpdateState.NeedsPermission -> if (isEn) {
            "Enable \"Allow from this source\" for Glint in Android settings, then return here. The install continues automatically."
        } else {
            "Включите «Разрешить установку» для Glint в настройках Android и вернитесь сюда — установка продолжится сама."
        }
        is AppUpdateState.Installing -> if (isEn) {
            "Tap Update in the Android dialog that appeared."
        } else {
            "Нажмите «Обновить» в системном окне Android."
        }
        is AppUpdateState.Failed -> state.message
    }

    val parsedNotes = remember(releaseInfo?.notes) {
        parseReleaseNotes(releaseInfo?.notes.orEmpty())
    }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 14.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                Text(
                    text = title,
                    fontSize = 15.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = if (state is AppUpdateState.Failed) Color(0xFFFF6B5E) else colors.text,
                )
                Text(
                    text = subtitle,
                    fontSize = 12.5.sp,
                    lineHeight = 17.sp,
                    color = colors.text2,
                )
            }
            if (state is AppUpdateState.Checking || state is AppUpdateState.Installing) {
                Box(modifier = Modifier.size(34.dp), contentAlignment = Alignment.Center) {
                    RuneSpinner(color = colors.text2, size = 18.dp, strokeWidth = 2.dp)
                }
            } else if (state is AppUpdateState.Idle || state is AppUpdateState.UpToDate) {
                SettingsPillButton(
                    label = if (isEn) "Check" else "Проверить",
                    onClick = onCheck,
                )
            }
        }

        if (state is AppUpdateState.Downloading) {
            val frac = if (state.totalBytes > 0L) (state.doneBytes.toFloat() / state.totalBytes.toFloat()).coerceIn(0f, 1f) else 0f
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(6.dp)
                    .clip(CircleShape)
                    .background(colors.chipFill),
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxHeight()
                        .fillMaxWidth(frac.coerceAtLeast(0.03f))
                        .clip(CircleShape)
                        .background(colors.solid),
                )
            }
        }

        if (!parsedNotes.isEmpty && (state is AppUpdateState.Available || state is AppUpdateState.Ready)) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(max = 220.dp)
                    .clip(RoundedCornerShape(12.dp))
                    .background(colors.chipFill.copy(alpha = 0.55f))
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 12.dp, vertical = 10.dp),
            ) {
                ReleaseNotesContent(notes = parsedNotes, compact = true)
            }
        }

        when (state) {
            is AppUpdateState.Available -> {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SettingsPillButton(
                        label = if (isEn) "Download update" else "Скачать обновление",
                        primary = true,
                        onClick = { onDownloadOrInstall(state.info) },
                    )
                    SettingsPillButton(
                        label = "GitHub",
                        onClick = { onOpenReleasePage(state.info.version) },
                    )
                }
            }
            is AppUpdateState.Ready -> {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SettingsPillButton(
                        label = if (isEn) "Install update" else "Установить обновление",
                        primary = true,
                        onClick = { onDownloadOrInstall(state.info) },
                    )
                    SettingsPillButton(
                        label = "GitHub",
                        onClick = { onOpenReleasePage(state.info.version) },
                    )
                }
            }
            is AppUpdateState.NeedsPermission -> {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SettingsPillButton(
                        label = if (isEn) "Open settings" else "Открыть настройки",
                        primary = true,
                        onClick = onOpenPermissionSettings,
                    )
                    SettingsPillButton(
                        label = if (isEn) "Install" else "Установить",
                        onClick = { onDownloadOrInstall(state.info) },
                    )
                }
            }
            is AppUpdateState.Failed -> {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SettingsPillButton(
                        label = if (isEn) "Try again" else "Повторить",
                        primary = true,
                        onClick = {
                            if (state.info != null) {
                                onDownloadOrInstall(state.info)
                            } else {
                                onCheck()
                            }
                        },
                    )
                    SettingsPillButton(
                        label = "GitHub",
                        onClick = { onOpenReleasePage(state.info?.version) },
                    )
                }
            }
            else -> Unit
        }
    }
}

@Composable
private fun SettingsGroupCard(
    title: String?,
    content: @Composable ColumnScope.() -> Unit,
) {
    val colors = GlintTheme.colors
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        if (!title.isNullOrBlank()) {
            Text(
                text = title,
                fontSize = 12.5.sp,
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
                .background(colors.blockFill),
            content = content,
        )
    }
}

@Composable
private fun SettingsSep() {
    HorizontalDivider(
        modifier = Modifier.padding(horizontal = 14.dp),
        thickness = 0.5.dp,
        color = GlintTheme.colors.blockSep,
    )
}

@Composable
private fun SettingsPillButton(
    label: String,
    primary: Boolean = false,
    destructive: Boolean = false,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = GlintTheme.colors
    val bg = when {
        destructive -> Color(0xFFFF5C5C).copy(alpha = 0.14f)
        primary -> colors.solid
        else -> colors.chipFill
    }
    val fg = when {
        destructive -> Color(0xFFFF6B5E)
        primary -> colors.onSolid
        else -> colors.text
    }
    Box(
        modifier = modifier
            .height(34.dp)
            .clip(CircleShape)
            .background(bg)
            .clickable {
                Haptics.tick()
                onClick()
            }
            .padding(horizontal = 14.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = fg, maxLines = 1)
    }
}

@Composable
private fun SettingsToggleRow(
    title: String,
    subtitle: String? = null,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable {
                Haptics.tick()
                onCheckedChange(!checked)
            }
            .padding(horizontal = 14.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, fontSize = 15.sp, fontWeight = FontWeight.Medium, color = colors.text)
            if (!subtitle.isNullOrBlank()) {
                Text(subtitle, fontSize = 12.5.sp, lineHeight = 16.5.sp, color = colors.text2)
            }
        }
        RuneSwitch(checked = checked)
    }
}

@Composable
private fun SettingsSegmentedRow(
    title: String,
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
) {
    val colors = GlintTheme.colors
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 14.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(9.dp),
    ) {
        Text(title, fontSize = 15.sp, fontWeight = FontWeight.Medium, color = colors.text)
        RuneSegmented(options = options, selectedIndex = selectedIndex, onSelect = onSelect)
    }
}

@Composable
private fun SettingsNavRow(
    title: String,
    value: String,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable {
                Haptics.tick()
                onClick()
            }
            .padding(horizontal = 14.dp, vertical = 13.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Text(title, fontSize = 15.sp, fontWeight = FontWeight.Medium, color = colors.text, modifier = Modifier.weight(1f))
        Text(value, fontSize = 13.5.sp, color = colors.text2, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Icon(GlintIcons.ChevronRight, null, tint = colors.text3, modifier = Modifier.size(16.dp))
    }
}

@Composable
private fun SettingsLinkRow(
    icon: ImageVector,
    title: String,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable {
                Haptics.tick()
                onClick()
            }
            .padding(horizontal = 14.dp, vertical = 13.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Icon(icon, null, tint = colors.text2, modifier = Modifier.size(18.dp))
        Text(title, fontSize = 15.sp, fontWeight = FontWeight.Medium, color = colors.text, modifier = Modifier.weight(1f))
        Icon(GlintIcons.External, null, tint = colors.text3, modifier = Modifier.size(15.dp))
    }
}

@Composable
private fun RuneSwitch(checked: Boolean) {
    val colors = GlintTheme.colors
    val thumbX by animateDpAsState(
        targetValue = if (checked) 20.dp else 2.dp,
        animationSpec = tween(160),
        label = "runeSwitchThumb",
    )
    val trackColor = if (checked) Color(0xFF30D158) else colors.chipFill
    val thumbColor = if (checked) Color.White else colors.text2
    Box(
        modifier = Modifier
            .size(width = 44.dp, height = 26.dp)
            .clip(CircleShape)
            .background(trackColor),
        contentAlignment = Alignment.CenterStart,
    ) {
        Box(
            modifier = Modifier
                .offset(x = thumbX)
                .size(22.dp)
                .clip(CircleShape)
                .background(thumbColor),
        )
    }
}

@Composable
private fun RuneSegmented(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
) {
    val colors = GlintTheme.colors
    val activeBg = if (colors.isLight) Color.White else Color.White.copy(alpha = 0.14f)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(18.dp))
            .background(colors.chipFill)
            .padding(3.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        options.forEachIndexed { idx, label ->
            val on = idx == selectedIndex
            Box(
                modifier = Modifier
                    .weight(1f)
                    .height(32.dp)
                    .clip(RoundedCornerShape(15.dp))
                    .background(if (on) activeBg else Color.Transparent)
                    .clickable {
                        Haptics.tick()
                        onSelect(idx)
                    }
                    .padding(horizontal = 4.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = label,
                    fontSize = 12.5.sp,
                    fontWeight = if (on) FontWeight.SemiBold else FontWeight.Normal,
                    color = if (on) colors.text else colors.text2,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
private fun VerticalEqBand(
    hz: String,
    gainDb: Float,
    onChange: (Float) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = GlintTheme.colors
    val valueTxt = when {
        abs(gainDb) < 0.05f -> "0"
        else -> "%+d".format(gainDb.roundToInt())
    }
    Column(
        modifier = modifier,
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Text(valueTxt, fontSize = 10.sp, fontWeight = FontWeight.Medium, color = colors.text2, maxLines = 1)
        Canvas(
            modifier = Modifier
                .width(28.dp)
                .height(128.dp)
                .pointerInput(Unit) {
                    detectVerticalDragGestures { change, _ ->
                        change.consume()
                        val pad = 10.dp.toPx()
                        val usable = (size.height - 2f * pad).coerceAtLeast(1f)
                        val frac = ((change.position.y - pad) / usable).coerceIn(0f, 1f)
                        var g = ((0.5f - frac) * 24f * 2f).roundToInt() / 2f
                        if (abs(g) <= 0.5f) g = 0f
                        onChange(g.coerceIn(-12f, 12f))
                    }
                },
        ) {
            val pad = 10.dp.toPx()
            val usable = (size.height - 2f * pad).coerceAtLeast(1f)
            val mx = size.width * 0.5f
            val midY = pad + usable * 0.5f
            val knobY = pad + (0.5f - gainDb / 24f) * usable
            val railColor = colors.text.copy(alpha = 0.12f)
            val tickColor = colors.text.copy(alpha = 0.24f)
            val activeColor = colors.text

            drawRoundRect(
                color = railColor,
                topLeft = Offset(mx - 1.dp.toPx(), pad),
                size = Size(2.dp.toPx(), usable),
                cornerRadius = CornerRadius(1.dp.toPx()),
            )
            drawLine(
                color = tickColor,
                start = Offset(mx - 5.dp.toPx(), midY),
                end = Offset(mx + 5.dp.toPx(), midY),
                strokeWidth = 1.dp.toPx(),
            )
            val top = minOf(knobY, midY)
            val h = abs(knobY - midY).coerceAtLeast(1f)
            drawRoundRect(
                color = activeColor,
                topLeft = Offset(mx - 1.5.dp.toPx(), top),
                size = Size(3.dp.toPx(), h),
                cornerRadius = CornerRadius(1.5.dp.toPx()),
            )
            drawCircle(
                color = activeColor,
                radius = 5.5.dp.toPx(),
                center = Offset(mx, knobY),
            )
        }
        Text(hz, fontSize = 10.sp, fontWeight = FontWeight.Medium, color = colors.text3, maxLines = 1)
    }
}

private fun eqPresetTitle(name: String, isEn: Boolean): String = when (name) {
    "Flat" -> if (isEn) "Flat" else "Ровный"
    "Bass Boost" -> if (isEn) "Bass" else "Бас"
    "Vocal" -> if (isEn) "Vocal" else "Вокал"
    "Electronic" -> if (isEn) "Electronic" else "Электроника"
    "Rock" -> if (isEn) "Rock" else "Рок"
    "Acoustic" -> if (isEn) "Acoustic" else "Акустика"
    "Late Night" -> if (isEn) "Night" else "Ночной"
    else -> name
}

private fun formatStorageBytes(bytes: Long, isEn: Boolean): String {
    val kb = 1024.0
    val mb = kb * 1024.0
    val gb = mb * 1024.0
    val b = bytes.toDouble()
    val (num, unit) = when {
        b >= gb -> "%.1f".format(b / gb) to if (isEn) "GB" else "ГБ"
        b >= mb -> "%.1f".format(b / mb) to if (isEn) "MB" else "МБ"
        b >= kb -> "%.0f".format(b / kb) to if (isEn) "KB" else "КБ"
        else -> "$bytes" to if (isEn) "B" else "Б"
    }
    return if (isEn) "$num $unit" else "${num.replace('.', ',')} $unit"
}
