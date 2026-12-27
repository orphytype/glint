package io.github.orphytype.glint.data

import android.content.Context
import io.github.orphytype.glint.core.AndroidKeystoreCreds
import io.github.orphytype.glint.core.GlintSettings
import io.github.orphytype.glint.model.FfiCacheStats
import io.github.orphytype.glint.model.FfiTrack
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.io.File

@Serializable
data class SavedPlaybackSnapshot(
    val queue: List<FfiTrack> = emptyList(),
    val index: Int = 0,
    val posMs: Long = 0L,
    val wave: String? = null,
    val sourceTitle: String = "",
)

@Serializable
data class DownloadedTrackMeta(
    val track: FfiTrack,
    val fileName: String,
    val codec: String = "MP3",
    val bitrateKbps: Int = 0,
    val sizeBytes: Long = 0L,
    val savedAtMs: Long = System.currentTimeMillis(),
)

class LocalStorage(context: Context) {
    private val creds = AndroidKeystoreCreds(context)
    private val configDir = File(context.filesDir, "config/glint").apply { mkdirs() }
    val downloadsDir = File(context.filesDir, "downloads").apply { mkdirs() }
    val updatesDir = File(context.cacheDir, "updates").apply { mkdirs() }

    private val settingsFile = File(configDir, "settings.json")
    private val playbackFile = File(configDir, "playback_v2.json")
    private val downloadIndexFile = File(downloadsDir, "index_v2.json")

    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        isLenient = true
    }

    private val downloadLock = Any()
    private val downloadedMap = LinkedHashMap<String, DownloadedTrackMeta>()

    init {
        loadDownloadIndex()
    }

    fun loadToken(): String? {
        val raw = creds.read(CRED_SERVICE) ?: return null
        return raw.toString(Charsets.UTF_8).trim().takeIf { it.isNotEmpty() }
    }

    fun saveToken(token: String?) {
        if (token.isNullOrBlank()) {
            creds.delete(CRED_SERVICE)
        } else {
            creds.write(CRED_SERVICE, CRED_ACCOUNT, token.toByteArray(Charsets.UTF_8))
        }
    }

    fun hasToken(): Boolean = loadToken() != null

    fun loadSettings(): GlintSettings {
        if (!settingsFile.isFile) return GlintSettings()
        return runCatching { GlintSettings.decode(settingsFile.readText()) }.getOrDefault(GlintSettings())
    }

    fun saveSettings(settings: GlintSettings) {
        runCatching {
            val tmp = File(configDir, "settings.json.tmp")
            tmp.writeText(GlintSettings.encode(settings))
            tmp.renameTo(settingsFile)
        }
    }

    fun loadPlaybackSnapshot(): SavedPlaybackSnapshot? {
        if (!playbackFile.isFile) return null
        return runCatching { json.decodeFromString(SavedPlaybackSnapshot.serializer(), playbackFile.readText()) }.getOrNull()
    }

    fun savePlaybackSnapshot(snapshot: SavedPlaybackSnapshot) {
        runCatching {
            val tmp = File(configDir, "playback_v2.json.tmp")
            tmp.writeText(json.encodeToString(SavedPlaybackSnapshot.serializer(), snapshot))
            tmp.renameTo(playbackFile)
        }
    }

    private fun loadDownloadIndex() {
        synchronized(downloadLock) {
            downloadedMap.clear()
            if (!downloadIndexFile.isFile) return
            runCatching {
                val list = json.decodeFromString<List<DownloadedTrackMeta>>(downloadIndexFile.readText())
                for (item in list) {
                    val f = File(downloadsDir, item.fileName)
                    if (f.isFile && f.length() > 0L) {
                        downloadedMap[item.track.id] = item
                    }
                }
            }
        }
    }

    private fun persistDownloadIndexLocked() {
        runCatching {
            val tmp = File(downloadsDir, "index_v2.json.tmp")
            tmp.writeText(json.encodeToString(downloadedMap.values.toList()))
            tmp.renameTo(downloadIndexFile)
        }
    }

    fun getDownloadedMeta(trackId: String): DownloadedTrackMeta? = synchronized(downloadLock) {
        val meta = downloadedMap[trackId] ?: return null
        val file = File(downloadsDir, meta.fileName)
        if (file.isFile && file.length() > 0L) meta else null
    }

    fun getDownloadedFile(trackId: String): File? {
        val meta = getDownloadedMeta(trackId) ?: return null
        return File(downloadsDir, meta.fileName)
    }

    fun putDownloaded(meta: DownloadedTrackMeta) {
        synchronized(downloadLock) {
            downloadedMap[meta.track.id] = meta
            persistDownloadIndexLocked()
        }
    }

    fun removeDownloaded(trackId: String) {
        synchronized(downloadLock) {
            val removed = downloadedMap.remove(trackId)
            if (removed != null) {
                runCatching { File(downloadsDir, removed.fileName).delete() }
                persistDownloadIndexLocked()
            }
        }
    }

    fun clearAllDownloads() {
        synchronized(downloadLock) {
            for (meta in downloadedMap.values) {
                runCatching { File(downloadsDir, meta.fileName).delete() }
            }
            downloadedMap.clear()
            persistDownloadIndexLocked()
        }
    }

    fun downloadedTracks(): List<FfiTrack> = synchronized(downloadLock) {
        downloadedMap.values.sortedByDescending { it.savedAtMs }.map { it.track }
    }

    fun downloadedTrackIds(): Set<String> = synchronized(downloadLock) {
        downloadedMap.keys.toSet()
    }

    fun cacheStats(): FfiCacheStats = synchronized(downloadLock) {
        var bytes = 0L
        var count = 0
        for (meta in downloadedMap.values) {
            val f = File(downloadsDir, meta.fileName)
            if (f.isFile) {
                bytes += f.length()
                count++
            }
        }
        val metaBytes = if (downloadIndexFile.isFile) downloadIndexFile.length().coerceAtLeast(0L) else 0L
        FfiCacheStats(
            downloadedCount = count.toUInt(),
            downloadsAudioBytes = bytes.coerceAtLeast(0L).toULong(),
            downloadsMetaBytes = metaBytes.toULong(),
        )
    }

    private companion object {
        const val CRED_SERVICE = "io.github.orphytype.glint"
        const val CRED_ACCOUNT = "yandex-music"
    }
}
