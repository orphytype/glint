package io.github.orphytype.glint.ui.screens.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.orphytype.glint.BuildConfig
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.ui.components.GlintBottomSheet
import io.github.orphytype.glint.ui.components.GlintSheetHeader
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.theme.GlintTheme

enum class WhatsNewKind {
    NEW,
    CHANGED,
    FIXED,
}

data class WhatsNewSection(
    val kind: WhatsNewKind,
    val en: List<String>,
    val ru: List<String>,
)

/**
 * Short summary of the current release shown inside the app.
 * Keep this in sync with `packaging/release-notes.md` and `crates/glint/src/ui/settings/whats_new.rs`.
 */
val CURRENT_WHATS_NEW: List<WhatsNewSection> = listOf(
    WhatsNewSection(
        kind = WhatsNewKind.NEW,
        en = listOf(
            "In-app What's New dialog in Settings (About) with Russian and English summaries.",
            "FPS and 1% low counter overlay with a toggle in Settings.",
            "Playlist rename, visibility toggle, delete, create-from-picker, and a cleaner empty state.",
        ),
        ru = listOf(
            "Окно «Что нового» в настройках («О приложении») на русском и английском.",
            "Счётчик FPS и 1% low с переключателем в настройках.",
            "Переименование, приватность, удаление плейлиста, создание из пикера и аккуратный пустой экран.",
        ),
    ),
    WhatsNewSection(
        kind = WhatsNewKind.CHANGED,
        en = listOf(
            "Update notifications open Settings directly on the update block.",
            "Queue keeps the \"Now playing\" row anchored and headings visible during transitions.",
            "Track menus show playlist membership and toggle add/remove without closing.",
            "Dragged queue rows scale gently while sibling rows dim, with no white border or fill.",
        ),
        ru = listOf(
            "Уведомление об обновлении открывает настройки сразу у блока обновлений.",
            "В очереди строка «Сейчас играет» закреплена, а заголовки не пропадают при анимации.",
            "Меню трека показывает, в каких плейлистах он уже есть, и добавляет/удаляет без закрытия окна.",
            "При перетаскивании в очереди убрана белая обводка: строка слегка увеличивается, остальные приглушаются.",
        ),
    ),
    WhatsNewSection(
        kind = WhatsNewKind.FIXED,
        en = listOf(
            "My Wave source link opens the target page and updates its title when changing language.",
            "Clicking secondary artists now opens the right artist across screens.",
            "Fixed downloads getting stuck at 99%, queue gestures, lyrics jitter, Dynamic Island drag freeze, and double back haptic.",
        ),
        ru = listOf(
            "Источник «Моей волны» стал кликабельным и обновляет название после смены языка.",
            "Клик по второму и третьему артисту теперь открывает нужного артиста.",
            "Исправлены зависание загрузок на 99%, жесты очереди, дёрганье текста, зависание Dynamic Island и двойное вибро при жесте «Назад».",
        ),
    ),
)

@Composable
fun WhatsNewBottomSheet(
    onOpenReleasePage: () -> Unit,
    onDismiss: () -> Unit,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors

    GlintBottomSheet(onDismiss = onDismiss, scrollable = true) {
        GlintSheetHeader(
            title = strings.whatsNew,
            subtitle = "Glint v${BuildConfig.VERSION_NAME}",
        )
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 4.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            CURRENT_WHATS_NEW.forEach { section ->
                val items = if (strings.isEn) section.en else section.ru
                if (items.isNotEmpty()) {
                    val heading = when (section.kind) {
                        WhatsNewKind.NEW -> strings.whatsNewNew
                        WhatsNewKind.CHANGED -> strings.whatsNewChanged
                        WhatsNewKind.FIXED -> strings.whatsNewFixed
                    }
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(
                            text = heading,
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            letterSpacing = 0.2.sp,
                            color = colors.text3,
                            modifier = Modifier.padding(start = 8.dp),
                        )
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(16.dp))
                                .background(colors.blockFill)
                                .padding(horizontal = 14.dp, vertical = 12.dp),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            items.forEach { entry ->
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                                    verticalAlignment = Alignment.Top,
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .padding(top = 7.dp)
                                            .size(5.dp)
                                            .clip(CircleShape)
                                            .background(colors.text3),
                                    )
                                    Text(
                                        text = entry,
                                        fontSize = 13.5.sp,
                                        lineHeight = 19.sp,
                                        color = colors.text2,
                                        modifier = Modifier.weight(1f),
                                    )
                                }
                            }
                        }
                    }
                }
            }
            Spacer(modifier = Modifier.height(2.dp))
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 4.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                WhatsNewButton(
                    label = if (strings.isEn) "Release page" else "Страница релиза",
                    primary = false,
                    onClick = onOpenReleasePage,
                )
                WhatsNewButton(
                    label = if (strings.isEn) "Close" else "Закрыть",
                    primary = true,
                    onClick = onDismiss,
                )
            }
        }
    }
}

@Composable
private fun WhatsNewButton(
    label: String,
    primary: Boolean,
    onClick: () -> Unit,
) {
    val colors = GlintTheme.colors
    Box(
        modifier = Modifier
            .height(36.dp)
            .clip(CircleShape)
            .background(if (primary) colors.solid else colors.chipFill)
            .clickable {
                Haptics.tick()
                onClick()
            }
            .padding(horizontal = 16.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            fontSize = 13.sp,
            fontWeight = FontWeight.SemiBold,
            color = if (primary) colors.onSolid else colors.text,
            maxLines = 1,
        )
    }
}
