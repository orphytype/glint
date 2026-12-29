package io.github.orphytype.glint.model

import kotlinx.serialization.Serializable
import java.util.Calendar

enum class FfiSeason {
    WINTER,
    SPRING,
    SUMMER,
    AUTUMN,
}

enum class FfiRepeat {
    OFF,
    ALL,
    ONE;

    fun next(): FfiRepeat = when (this) {
        OFF -> ALL
        ALL -> ONE
        ONE -> OFF
    }
}

enum class FfiQuality {
    SAVER,
    BALANCED,
    BEST;

    fun apiFileInfoName(): String = when (this) {
        SAVER -> "lq"
        BALANCED -> "nq"
        BEST -> "lossless"
    }
}

enum class FfiSearchKind(val apiType: String) {
    ALL("all"),
    TRACK("track"),
    ALBUM("album"),
    ARTIST("artist"),
    PLAYLIST("playlist"),
}

enum class FfiLikeable(val plural: String, val formKey: String, val prefix: String) {
    ALBUM("albums", "album-ids", "album"),
    ARTIST("artists", "artist-ids", "artist"),
    PLAYLIST("playlists", "playlist-ids", "playlist"),
}

enum class FfiWaveGroup {
    CHARACTER,
    MOOD,
    ACTIVITY,
    LANGUAGE,
}

data class FfiWavePreset(
    val id: String,
    val group: FfiWaveGroup,
    val station: String,
    val seeds: List<String>,
)

data class FfiEqPreset(
    val name: String,
    val gains: List<Float>,
)

data class FfiRgb(
    val r: Float,
    val g: Float,
    val b: Float,
)

data class FfiPalette(
    val colors: List<FfiRgb>,
    val accent: FfiRgb,
    val vibrance: Float,
    val waveHue: Float,
    val waveSat: Float,
    val waveLight: Float,
)

data class FfiAudioSignal(
    val level: Float = 0f,
    val kick: Float = 0f,
    val snare: Float = 0f,
    val hats: Float = 0f,
    val vocal: Float = 0f,
    val syllable: Float = 0f,
    val energy: Float = 0f,
    val onset: Float = 0f,
    val spectrum: List<Float> = emptyList(),
)

data class FfiAccount(
    val uid: Long = 0L,
    val login: String = "",
    val displayName: String = "",
    val hasPlus: Boolean = false,
    val avatarUrl: String? = null,
)

data class FfiArtistLink(
    val title: String,
    val href: String,
    val kind: String,
    val socialNetwork: String? = null,
    val isDonation: Boolean = false,
)

data class FfiArtist(
    val id: String = "",
    val name: String = "",
    val coverTemplate: String? = null,
    val coverUrl: String? = null,
    val genres: List<String> = emptyList(),
    val listeners: ULong? = null,
    val listenersDelta: Long? = null,
    val description: String? = null,
    val descriptionUri: String? = null,
    val links: List<FfiArtistLink> = emptyList(),
)

@Serializable
data class FfiTrack(
    val id: String = "",
    val realId: String? = null,
    val title: String = "",
    val version: String? = null,
    val fullTitle: String = "",
    val artistsLine: String = "",
    val artistIds: List<String> = emptyList(),
    val artistNames: List<String> = emptyList(),
    val artistCovers: List<String?> = emptyList(),
    val albumId: String? = null,
    val albumTitle: String? = null,
    val coverTemplate: String? = null,
    val coverUrl: String? = null,
    val durationMs: ULong = 0u,
    val available: Boolean = true,
    val explicit: Boolean = false,
    val hasSyncedLyrics: Boolean = false,
    val hasTextLyrics: Boolean = false,
    val r128GainLinear: Float = 1f,
    val genre: String? = null,
    val bpm: Float? = null,
    val energy: Float? = null,
    val hue: Float? = null,
) {
    fun primaryArtist(): String = artistNames.firstOrNull().orEmpty()
    fun sameTrack(other: FfiTrack): Boolean = id == other.id || (realId != null && realId == other.realId)
}

data class FfiAlbum(
    val id: String = "",
    val title: String = "",
    val version: String? = null,
    val year: Int? = null,
    val releaseDate: String? = null,
    val coverTemplate: String? = null,
    val coverUrl: String? = null,
    val genre: String? = null,
    val trackCount: UInt? = null,
    val kind: String? = null,
    val artistsLine: String = "",
    val artists: List<FfiArtist> = emptyList(),
    val tracks: List<FfiTrack> = emptyList(),
    val labels: List<String> = emptyList(),
    val likesCount: ULong? = null,
    val explicit: Boolean = false,
    val available: Boolean = true,
    val upcoming: Boolean = false,
    val alreadyReleased: Boolean = false,
)

data class FfiPlaylist(
    val uid: Long = 0L,
    val kind: Long = 0L,
    val key: String = "$uid:$kind",
    val title: String = "",
    val description: String? = null,
    val trackCount: UInt? = null,
    val durationMs: ULong? = null,
    val coverTemplate: String? = null,
    val coverUrl: String? = null,
    val customCover: Boolean = false,
    val ownerName: String? = null,
    val tracks: List<FfiTrack> = emptyList(),
    val generatedType: String? = null,
    val revision: Long = 1L,
    val visibility: String? = null,
)

data class FfiMixCard(
    val id: String,
    val title: String,
    val coverUrl: String? = null,
    val color: String? = null,
    val target: String,
)

enum class FfiShelfKind {
    PERSONAL,
    EDITORIAL,
    NEW_RELEASES,
    CHART,
    MIXES,
    CATALOG,
}

sealed interface FfiShelfItem {
    data class Playlist(val item: FfiPlaylist) : FfiShelfItem
    data class Album(val item: FfiAlbum) : FfiShelfItem
    data class Track(val item: FfiTrack) : FfiShelfItem
    data class Artist(val item: FfiArtist) : FfiShelfItem
    data class Mix(val item: FfiMixCard) : FfiShelfItem
}

data class FfiShelf(
    val kind: FfiShelfKind,
    val title: String? = null,
    val subtitle: String? = null,
    val playlistUid: Long? = null,
    val playlistKind: Long? = null,
    val items: List<FfiShelfItem> = emptyList(),
)

data class FfiWheelItem(
    val key: String,
    val name: String,
    val description: String = "",
    val coverUrl: String? = null,
    val round: Boolean = false,
    val controlAccent: Boolean = false,
    val color: FfiRgb? = null,
    val seeds: List<String> = emptyList(),
)

data class FfiSearchResult(
    val text: String = "",
    val tracks: List<FfiTrack> = emptyList(),
    val albums: List<FfiAlbum> = emptyList(),
    val artists: List<FfiArtist> = emptyList(),
    val playlists: List<FfiPlaylist> = emptyList(),
)

data class FfiOutLink(
    val title: String,
    val subtitle: String? = null,
    val url: String,
)

data class FfiArtistPage(
    val artist: FfiArtist,
    val popularTracks: List<FfiTrack> = emptyList(),
    val albums: List<FfiAlbum> = emptyList(),
    val upcomingAlbums: List<FfiAlbum> = emptyList(),
    val alsoAlbums: List<FfiAlbum> = emptyList(),
    val similarArtists: List<FfiArtist> = emptyList(),
    val listeners: ULong? = null,
    val listenersDelta: Long? = null,
    val photoUrls: List<String> = emptyList(),
    val bandlinkScanner: FfiOutLink? = null,
    val donationUrl: String? = null,
)

data class FfiTopArtist(
    val artist: FfiArtist,
    val seconds: ULong,
    val position: UInt,
    val progress: String,
)

data class FfiCredit(
    val title: String,
    val value: String,
)

data class FfiLyricWord(
    val startMs: UInt,
    val endMs: UInt,
    val text: String,
    val spaceAfter: Boolean,
)

data class FfiLyricLine(
    val timeMs: UInt? = null,
    val endMs: UInt? = null,
    val text: String,
    val words: List<FfiLyricWord> = emptyList(),
    val backingText: String = "",
    val part: String? = null,
)

enum class FfiLyricsSource {
    YANDEX,
    SPICY_LYRICS,
    MUSIXMATCH,
    LRCLIB,
    LRC_RED,
    DEMO,
}

data class FfiLyrics(
    val lines: List<FfiLyricLine> = emptyList(),
    val synced: Boolean = false,
    val wordSynced: Boolean = false,
    val instrumental: Boolean = false,
    val source: FfiLyricsSource = FfiLyricsSource.YANDEX,
    val writers: List<String> = emptyList(),
    val provider: String? = null,
    val link: String? = null,
)

data class FfiStreamQuality(
    val codec: String,
    val bitrateKbps: UInt,
    val fromDisk: Boolean = false,
    val clean: Boolean = false,
)

data class FfiPlaybackState(
    val current: FfiTrack? = null,
    val queueIndex: UInt? = null,
    val queueLen: UInt = 0u,
    val playing: Boolean = false,
    val loading: Boolean = false,
    val positionMs: ULong = 0u,
    val durationMs: ULong = 0u,
    val shuffle: Boolean = false,
    val repeat: FfiRepeat = FfiRepeat.OFF,
    val volume: Float = 0.8f,
    val quality: FfiQuality = FfiQuality.BALANCED,
    val streamQuality: FfiStreamQuality? = null,
    val isWave: Boolean = false,
    val wavePreset: String = "",
    val sourceTitle: String = "",
    val canNext: Boolean = false,
    val canPrev: Boolean = false,
)

enum class FfiDownloadStatus {
    QUEUED,
    DOWNLOADING,
    DONE,
    FAILED,
}

data class FfiDownloadItem(
    val trackId: String,
    val status: FfiDownloadStatus,
    val error: String? = null,
)

data class FfiCacheStats(
    val downloadedCount: UInt,
    val downloadsAudioBytes: ULong,
    val downloadsMetaBytes: ULong = 0u,
)

data class FfiUpdateInfo(
    val version: String,
    val notes: String,
    val assetName: String,
    val apkUrl: String,
    val sha256: String,
    val sizeBytes: ULong,
)

private val COVER_SIZES = intArrayOf(50, 100, 200, 300, 400, 460, 600, 800, 1000)

fun coverUrl(template: String, size: UInt): String {
    val px = size.toInt()
    val snapped = COVER_SIZES.firstOrNull { it >= px } ?: 1000
    val replaced = template.replace("%%", "${snapped}x${snapped}")
    return when {
        replaced.startsWith("https://") || replaced.startsWith("http://") -> replaced
        replaced.startsWith("//") -> "https:$replaced"
        else -> "https://$replaced"
    }
}

fun formatTime(ms: ULong): String {
    val totalSec = (ms / 1000uL).toLong().coerceAtLeast(0L)
    val h = totalSec / 3600L
    val m = (totalSec % 3600L) / 60L
    val s = totalSec % 60L
    return if (h > 0L) "%d:%02d:%02d".format(h, m, s) else "%d:%02d".format(m, s)
}

fun currentSeason(): FfiSeason {
    val month = Calendar.getInstance().get(Calendar.MONTH) + 1
    return when (month) {
        12, 1, 2 -> FfiSeason.WINTER
        3, 4, 5 -> FfiSeason.SPRING
        6, 7, 8 -> FfiSeason.SUMMER
        else -> FfiSeason.AUTUMN
    }
}

fun wavePresets(): List<FfiWavePreset> = listOf(
    FfiWavePreset("onyourwave", FfiWaveGroup.CHARACTER, "user:onyourwave", listOf("settingDiversity:default")),
    FfiWavePreset("favorite", FfiWaveGroup.CHARACTER, "user:onyourwave", listOf("settingDiversity:favorite")),
    FfiWavePreset("discover", FfiWaveGroup.CHARACTER, "user:onyourwave", listOf("settingDiversity:discover")),
    FfiWavePreset("popular", FfiWaveGroup.CHARACTER, "user:onyourwave", listOf("settingDiversity:popular")),
    FfiWavePreset("energetic", FfiWaveGroup.MOOD, "user:onyourwave", listOf("settingMoodEnergy:active")),
    FfiWavePreset("calm", FfiWaveGroup.MOOD, "user:onyourwave", listOf("settingMoodEnergy:calm")),
    FfiWavePreset("fun", FfiWaveGroup.MOOD, "user:onyourwave", listOf("settingMoodEnergy:fun")),
    FfiWavePreset("sad", FfiWaveGroup.MOOD, "user:onyourwave", listOf("settingMoodEnergy:sad")),
    FfiWavePreset("workbackground", FfiWaveGroup.ACTIVITY, "activity:workbackground", emptyList()),
    FfiWavePreset("without-words", FfiWaveGroup.LANGUAGE, "user:onyourwave", listOf("settingLanguage:without-words")),
    FfiWavePreset("russian", FfiWaveGroup.LANGUAGE, "user:onyourwave", listOf("settingLanguage:russian")),
    FfiWavePreset("not-russian", FfiWaveGroup.LANGUAGE, "user:onyourwave", listOf("settingLanguage:not-russian")),
)

fun eqBandHz(): List<Float> = listOf(32f, 64f, 125f, 250f, 500f, 1000f, 2000f, 4000f, 8000f, 16000f)

fun eqPresets(): List<FfiEqPreset> = listOf(
    FfiEqPreset("Flat", listOf(0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f)),
    FfiEqPreset("Bass Boost", listOf(5.5f, 4.5f, 3.0f, 1.0f, 0f, 0f, 0.5f, 1.0f, 1.5f, 1.5f)),
    FfiEqPreset("Vocal", listOf(-1.5f, -1.0f, 0f, 1.5f, 3.0f, 3.5f, 2.5f, 1.0f, 0f, -0.5f)),
    FfiEqPreset("Electronic", listOf(4.5f, 3.5f, 1.5f, 0f, -1.0f, 0.5f, 2.0f, 3.5f, 4.0f, 3.5f)),
    FfiEqPreset("Rock", listOf(4.0f, 3.0f, 1.5f, -0.5f, -1.5f, 0.5f, 2.5f, 3.5f, 3.5f, 3.0f)),
    FfiEqPreset("Acoustic", listOf(2.0f, 1.5f, 1.0f, 0.5f, 1.5f, 1.5f, 2.0f, 2.5f, 2.0f, 1.5f)),
    FfiEqPreset("Late Night", listOf(2.5f, 2.0f, 1.0f, 0f, -0.5f, 0f, 0.5f, -1.0f, -2.0f, -3.0f)),
)

fun isTrustedYandexHost(url: String): Boolean {
    val rest = url.removePrefix("https://")
    if (rest == url) return false
    val hostPort = rest.substringBefore('/').substringBefore('?').substringBefore('#')
    val host = hostPort.substringAfterLast('@').substringBefore(':')
    return host == "yandex.net" ||
        host.endsWith(".yandex.net") ||
        host.endsWith(".yandex.ru") ||
        host.endsWith(".yandex.com") ||
        host.endsWith(".yastatic.net")
}

fun authorizeUrl(): String =
    "https://oauth.yandex.ru/authorize?response_type=token&client_id=23cabbbdc6cd418abb4b39c32c41195d"

fun extractToken(pasted: String): String? {
    val s = pasted.trim().trim('"', '\'', '`', '<', '>').trim()
    val key = "access_token="
    val idx = s.indexOf(key)
    val candidate = if (idx >= 0) {
        val rest = s.substring(idx + key.length)
        val end = rest.indexOfFirst { it == '&' || it == '#' || it == ' ' || it == '"' || it == '\'' || it == '\r' || it == '\n' }
        if (end >= 0) rest.substring(0, end) else rest
    } else {
        s.removePrefix("OAuth ").removePrefix("oauth ").removePrefix("Bearer ").trim()
    }
    val ok = candidate.length in 20..512 && candidate.all { it.isLetterOrDigit() || it == '_' || it == '-' || it == '.' }
    return if (ok) candidate else null
}

fun upcomingNewYear(): Int {
    val cal = Calendar.getInstance()
    val year = cal.get(Calendar.YEAR)
    val month = cal.get(Calendar.MONTH) + 1
    return if (month == 1) year else year + 1
}
