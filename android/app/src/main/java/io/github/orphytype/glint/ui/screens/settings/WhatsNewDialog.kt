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
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.orphytype.glint.BuildConfig
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.ui.components.GlintBottomSheet
import io.github.orphytype.glint.ui.components.GlintSheetHeader
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.theme.GlintTheme

enum class NoteKind {
    NEW,
    CHANGED,
    FIXED,
    OTHER,
}

data class NoteSection(
    val kind: NoteKind,
    val heading: String,
    val items: List<String>,
)

data class ParsedReleaseNotes(
    val summary: String? = null,
    val sections: List<NoteSection> = emptyList(),
) {
    val isEmpty: Boolean get() = summary.isNullOrBlank() && sections.isEmpty()
}

fun parseReleaseNotes(raw: String): ParsedReleaseNotes {
    val summaryLines = mutableListOf<String>()
    val sections = mutableListOf<NoteSection>()
    var currentKind: NoteKind? = null
    var currentHeading = ""
    var currentItems = mutableListOf<String>()
    var sawSection = false

    fun flushSection() {
        val kind = currentKind ?: return
        if (currentItems.isNotEmpty()) {
            sections.add(NoteSection(kind, currentHeading, currentItems.toList()))
        }
        currentKind = null
        currentHeading = ""
        currentItems = mutableListOf()
    }

    for (line in raw.lineSequence()) {
        val trimmed = line.trim()
        if (trimmed.isEmpty()) continue
        val lower = trimmed.lowercase()
        if (lower.startsWith("which file to download") || lower.startsWith("signing in uses your yandex")) {
            break
        }
        val heading = parseNoteHeading(trimmed)
        if (heading != null) {
            flushSection()
            sawSection = true
            currentKind = heading.first
            currentHeading = heading.second
            continue
        }
        val bullet = when {
            trimmed.startsWith("- ") -> trimmed.removePrefix("- ")
            trimmed.startsWith("* ") -> trimmed.removePrefix("* ")
            else -> null
        }
        if (bullet != null) {
            val cleaned = cleanNoteInline(bullet)
            if (cleaned.isEmpty() || isDownloadBullet(cleaned)) continue
            if (currentKind != null) {
                currentItems.add(cleaned)
            } else {
                sawSection = true
                sections.add(NoteSection(NoteKind.OTHER, "", listOf(cleaned)))
            }
            continue
        }
        val cleaned = cleanNoteInline(trimmed)
        if (cleaned.isEmpty() || isDownloadBullet(cleaned)) continue
        if (!sawSection) {
            summaryLines.add(cleaned)
        } else if (currentItems.isNotEmpty()) {
            currentItems[currentItems.lastIndex] = currentItems.last() + " " + cleaned
        }
    }
    flushSection()

    val summary = summaryLines.takeIf { it.isNotEmpty() }?.joinToString(" ")
    return ParsedReleaseNotes(summary = summary, sections = sections)
}

private fun parseNoteHeading(line: String): Pair<NoteKind, String>? {
    val mdHeading = line.startsWith('#')
    val bare = line.trimStart('#').trim()
    val colonHeading = bare.endsWith(':') && !bare.contains(". ")
    if (!mdHeading && !colonHeading) return null
    val name = bare.trimEnd(':').trim()
    if (name.isEmpty() || name.length > 40) return null
    val kind = when (name.lowercase()) {
        "new", "added", "features" -> NoteKind.NEW
        "changed", "updated", "improvements" -> NoteKind.CHANGED
        "fixed", "bug fixes", "fixes" -> NoteKind.FIXED
        else -> if (mdHeading) NoteKind.OTHER else return null
    }
    return kind to name
}

private fun isDownloadBullet(text: String): Boolean {
    val lower = text.lowercase()
    return lower.contains(".exe") ||
        lower.contains(".dmg") ||
        lower.contains(".appimage") ||
        lower.contains(".deb") ||
        lower.contains(".rpm")
}

private fun cleanNoteInline(text: String): String =
    text.replace("**", "").replace("`", "").trim()

@Composable
fun ReleaseNotesContent(
    notes: ParsedReleaseNotes,
    compact: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors

    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(if (compact) 10.dp else 16.dp),
    ) {
        if (!compact && !notes.summary.isNullOrBlank()) {
            Text(
                text = notes.summary,
                fontSize = 13.sp,
                lineHeight = 18.5.sp,
                color = colors.text2,
                modifier = Modifier.padding(horizontal = 4.dp),
            )
        }
        notes.sections.forEach { section ->
            if (section.items.isNotEmpty()) {
                val heading = when (section.kind) {
                    NoteKind.NEW -> strings.whatsNewNew
                    NoteKind.CHANGED -> strings.whatsNewChanged
                    NoteKind.FIXED -> strings.whatsNewFixed
                    NoteKind.OTHER -> section.heading
                }
                Column(verticalArrangement = Arrangement.spacedBy(if (compact) 5.dp else 8.dp)) {
                    if (heading.isNotBlank()) {
                        Text(
                            text = heading,
                            fontSize = if (compact) 11.5.sp else 12.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            letterSpacing = 0.2.sp,
                            color = colors.text3,
                            modifier = Modifier.padding(start = if (compact) 0.dp else 8.dp),
                        )
                    }
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .then(
                                if (compact) {
                                    Modifier
                                } else {
                                    Modifier
                                        .clip(RoundedCornerShape(16.dp))
                                        .background(colors.blockFill)
                                        .padding(horizontal = 14.dp, vertical = 12.dp)
                                },
                            ),
                        verticalArrangement = Arrangement.spacedBy(if (compact) 6.dp else 10.dp),
                    ) {
                        section.items.forEach { entry ->
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(if (compact) 8.dp else 10.dp),
                                verticalAlignment = Alignment.Top,
                            ) {
                                Box(
                                    modifier = Modifier
                                        .padding(top = if (compact) 6.dp else 7.dp)
                                        .size(if (compact) 4.dp else 5.dp)
                                        .clip(CircleShape)
                                        .background(colors.text3),
                                )
                                Text(
                                    text = entry,
                                    fontSize = if (compact) 12.5.sp else 13.5.sp,
                                    lineHeight = if (compact) 17.5.sp else 19.sp,
                                    color = colors.text2,
                                    modifier = Modifier.weight(1f),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun WhatsNewBottomSheet(
    onOpenReleasePage: () -> Unit,
    onDismiss: () -> Unit,
) {
    val strings = LocalStrings.current
    val context = LocalContext.current
    val notes = remember {
        val raw = runCatching {
            context.assets.open("release-notes.md").bufferedReader(Charsets.UTF_8).use { it.readText() }
        }.getOrDefault("")
        parseReleaseNotes(raw)
    }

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
            ReleaseNotesContent(notes = notes, compact = false)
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
