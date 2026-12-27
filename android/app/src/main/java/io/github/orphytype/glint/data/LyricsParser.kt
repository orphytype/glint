package io.github.orphytype.glint.data

import io.github.orphytype.glint.model.FfiLyricLine
import io.github.orphytype.glint.model.FfiLyricWord
import io.github.orphytype.glint.model.FfiLyrics
import io.github.orphytype.glint.model.FfiLyricsSource

object LyricsParser {

    private val LINE_TS_REGEX = Regex("""\[(\d{1,3}):(\d{2})(?:[.:](\d{1,3}))?]""")
    private val WORD_TS_REGEX = Regex("""<(\d{1,3}):(\d{2})(?:[.:](\d{1,3}))?>""")
    private val META_TAG_REGEX = Regex("""^\[(ti|ar|al|au|by|re|ve|length|offset|id):.*]$""", RegexOption.IGNORE_CASE)
    private val PART_HEADER_REGEX = Regex("""^\[(verse|chorus|pre-chorus|post-chorus|bridge|intro|outro|hook|refrain|interlude|drop|solo|breakdown|куплет|припев|бридж|интро|аутро)([^]]*)]$""", RegexOption.IGNORE_CASE)

    fun parseLrc(
        raw: String,
        source: FfiLyricsSource,
        writers: List<String> = emptyList(),
        provider: String? = null,
    ): FfiLyrics {
        val text = raw.replace("\r\n", "\n").replace('\r', '\n').trim()
        if (text.isEmpty()) return FfiLyrics(source = source, writers = writers, provider = provider)

        val lower = text.lowercase()
        if (lower == "instrumental" || lower == "[instrumental]" || lower == "инструментал") {
            return FfiLyrics(instrumental = true, source = source, writers = writers, provider = provider)
        }

        val timedEntries = mutableListOf<Triple<Long, String, String?>>()
        val plainLines = mutableListOf<Pair<String, String?>>()
        var currentPart: String? = null
        var hasWordSync = false

        for (rawLine in text.lineSequence()) {
            val trimmed = rawLine.trim()
            if (trimmed.isEmpty()) continue
            if (META_TAG_REGEX.matches(trimmed)) continue

            val partMatch = PART_HEADER_REGEX.matchEntire(trimmed)
            if (partMatch != null) {
                currentPart = "${partMatch.groupValues[1]} ${partMatch.groupValues[2]}".trim()
                continue
            }

            val tsMatches = LINE_TS_REGEX.findAll(trimmed).toList()
            if (tsMatches.isNotEmpty()) {
                val content = LINE_TS_REGEX.replace(trimmed, "").trim()
                val partInline = PART_HEADER_REGEX.matchEntire(content)
                if (partInline != null) {
                    currentPart = "${partInline.groupValues[1]} ${partInline.groupValues[2]}".trim()
                    continue
                }
                for (m in tsMatches) {
                    val ms = parseTimestampMs(m.groupValues[1], m.groupValues[2], m.groupValues[3])
                    timedEntries.add(Triple(ms, content, currentPart))
                }
            } else {
                plainLines.add(trimmed to currentPart)
            }
        }

        if (timedEntries.isNotEmpty()) {
            timedEntries.sortBy { it.first }
            val lines = mutableListOf<FfiLyricLine>()
            for (i in timedEntries.indices) {
                val (startMs, rawBody, part) = timedEntries[i]
                val nextStartMs = timedEntries.getOrNull(i + 1)?.first ?: (startMs + 4500L)
                val (cleanBody, words) = parseEnhancedWords(rawBody, startMs, nextStartMs)
                if (words.isNotEmpty()) hasWordSync = true

                if (cleanBody.isBlank() && words.isEmpty()) continue

                val (mainText, backingText) = splitBacking(cleanBody)
                lines.add(
                    FfiLyricLine(
                        timeMs = startMs.coerceAtLeast(0L).toUInt(),
                        endMs = nextStartMs.coerceAtLeast(startMs).toUInt(),
                        text = mainText,
                        words = words,
                        backingText = backingText,
                        part = part,
                    ),
                )
            }
            return FfiLyrics(
                lines = lines,
                synced = lines.isNotEmpty(),
                wordSynced = hasWordSync,
                instrumental = false,
                source = source,
                writers = writers,
                provider = provider,
            )
        }

        val lines = plainLines.map { (body, part) ->
            val (mainText, backingText) = splitBacking(body)
            FfiLyricLine(
                timeMs = null,
                endMs = null,
                text = mainText,
                words = emptyList(),
                backingText = backingText,
                part = part,
            )
        }
        return FfiLyrics(
            lines = lines,
            synced = false,
            wordSynced = false,
            instrumental = false,
            source = source,
            writers = writers,
            provider = provider,
        )
    }

    private fun parseEnhancedWords(
        body: String,
        lineStartMs: Long,
        lineEndMs: Long,
    ): Pair<String, List<FfiLyricWord>> {
        val matches = WORD_TS_REGEX.findAll(body).toList()
        if (matches.isEmpty()) return body to emptyList()

        val words = mutableListOf<FfiLyricWord>()
        val cleanBuilder = StringBuilder()

        val prefix = body.substring(0, matches.first().range.first).trim()
        if (prefix.isNotEmpty()) {
            val firstWordStart = parseTimestampMs(
                matches.first().groupValues[1],
                matches.first().groupValues[2],
                matches.first().groupValues[3],
            )
            cleanBuilder.append(prefix)
            words.add(
                FfiLyricWord(
                    startMs = lineStartMs.toUInt(),
                    endMs = firstWordStart.coerceAtLeast(lineStartMs + 80L).toUInt(),
                    text = prefix,
                    spaceAfter = true,
                ),
            )
        }

        for (i in matches.indices) {
            val m = matches[i]
            val wStart = parseTimestampMs(m.groupValues[1], m.groupValues[2], m.groupValues[3])
            val segStart = m.range.last + 1
            val segEnd = matches.getOrNull(i + 1)?.range?.first ?: body.length
            val rawSeg = body.substring(segStart, segEnd)
            val wordText = rawSeg.trim()
            if (wordText.isEmpty()) continue
            val spaceAfter = rawSeg.endsWith(' ') || i < matches.lastIndex
            val wEnd = matches.getOrNull(i + 1)?.let { next ->
                parseTimestampMs(next.groupValues[1], next.groupValues[2], next.groupValues[3])
            } ?: lineEndMs.coerceAtLeast(wStart + 250L)

            if (cleanBuilder.isNotEmpty()) cleanBuilder.append(' ')
            cleanBuilder.append(wordText)
            words.add(
                FfiLyricWord(
                    startMs = wStart.coerceAtLeast(0L).toUInt(),
                    endMs = wEnd.coerceAtLeast(wStart + 40L).toUInt(),
                    text = wordText,
                    spaceAfter = spaceAfter,
                ),
            )
        }

        return cleanBuilder.toString() to words
    }

    private fun splitBacking(line: String): Pair<String, String> {
        val t = line.trim()
        if (t.endsWith(')') && t.contains('(')) {
            val open = t.lastIndexOf('(')
            if (open > 2) {
                val main = t.substring(0, open).trim()
                val back = t.substring(open + 1, t.length - 1).trim()
                if (main.isNotEmpty() && back.isNotEmpty() && back.length <= main.length + 12) {
                    return main to back
                }
            }
        }
        return t to ""
    }

    private fun parseTimestampMs(minStr: String, secStr: String, fracStr: String): Long {
        val mins = minStr.toLongOrNull() ?: 0L
        val secs = secStr.toLongOrNull() ?: 0L
        val fracMs = when (fracStr.length) {
            0 -> 0L
            1 -> (fracStr.toLongOrNull() ?: 0L) * 100L
            2 -> (fracStr.toLongOrNull() ?: 0L) * 10L
            else -> fracStr.take(3).toLongOrNull() ?: 0L
        }
        return mins * 60_000L + secs * 1_000L + fracMs
    }
}
