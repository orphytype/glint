package io.github.orphytype.glint.data

import android.util.Base64
import io.github.orphytype.glint.model.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withPermit
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.*
import okhttp3.FormBody
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.MultipartBody
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.File
import java.io.FileOutputStream
import java.security.MessageDigest
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone
import java.util.concurrent.TimeUnit
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec
import kotlin.math.pow

data class ResolvedAudioStream(
    val urls: List<String>,
    val codec: String,
    val bitrateKbps: Int,
    val sizeBytes: Long,
    val aesKey: ByteArray? = null,
    val fromDisk: Boolean = false,
    val localFile: File? = null,
)

data class WaveBatchResult(
    val sessionId: String?,
    val batchId: String?,
    val tracks: List<FfiTrack>,
)

class YandexMusicApi(
    val http: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(12, TimeUnit.SECONDS)
        .readTimeout(28, TimeUnit.SECONDS)
        .writeTimeout(20, TimeUnit.SECONDS)
        .followRedirects(true)
        .followSslRedirects(true)
        .build(),
) {
    private val json = Json {
        ignoreUnknownKeys = true
        isLenient = true
    }

    @Volatile
    private var token: String? = null

    @Volatile
    private var lang: String = "ru"

    @Volatile
    private var lessAi: Boolean = false

    fun setToken(raw: String?) {
        token = raw?.trim()?.takeIf { it.isNotEmpty() }
    }

    fun hasToken(): Boolean = !token.isNullOrEmpty()

    fun setLanguage(code: String) {
        lang = if (code.equals("en", ignoreCase = true)) "en" else "ru"
    }

    fun setLessAi(enabled: Boolean) {
        lessAi = enabled
    }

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

    private fun apiRequest(
        path: String,
        query: List<Pair<String, String>> = emptyList(),
        desktop: Boolean = false,
        mobileClient: Boolean = false,
        aiRate: Boolean = false,
    ): Request.Builder {
        val urlBuilder = "$API$path".toHttpUrl().newBuilder()
        for ((k, v) in query) {
            urlBuilder.addQueryParameter(k, v)
        }
        val clientId = when {
            mobileClient -> MOBILE_CLIENT
            desktop -> FILE_INFO_CLIENT
            else -> CLIENT_ID
        }
        val rb = Request.Builder()
            .url(urlBuilder.build())
            .header("User-Agent", clientId)
            .header("X-Yandex-Music-Client", clientId)
            .header("Accept-Language", lang)
        if (desktop) {
            rb.header("X-Yandex-Music-Device", DESKTOP_DEVICE)
            rb.header("X-Yandex-Music-Without-Invocation-Info", "1")
        }
        if (aiRate && lessAi) {
            rb.header("X-Yandex-Music-AI-Content-Rate", "reduced")
        }
        token?.let { rb.header("Authorization", "OAuth $it") }
        return rb
    }

    private suspend fun executeJson(req: Request, unwrapEnvelope: Boolean = true): JsonElement = withContext(Dispatchers.IO) {
        http.newCall(req).execute().use { resp ->
            val code = resp.code
            val bodyStr = resp.body?.string().orEmpty()
            if (code == 401 || code == 403) {
                throw IllegalStateException("Unauthorized ($code)")
            }
            if (code !in 200..299) {
                throw IllegalStateException("HTTP $code: ${bodyStr.take(160)}")
            }
            val parsed = json.parseToJsonElement(bodyStr)
            if (!unwrapEnvelope) {
                val obj = parsed as? JsonObject
                return@use obj?.get("result") ?: parsed
            }
            val obj = parsed as? JsonObject ?: return@use parsed
            obj["error"]?.let { err ->
                val msg = (err as? JsonObject)?.str("message") ?: err.toString()
                throw IllegalStateException(msg)
            }
            obj["result"] ?: parsed
        }
    }

    private suspend fun getApi(
        path: String,
        query: List<Pair<String, String>> = emptyList(),
        desktop: Boolean = false,
        mobileClient: Boolean = false,
        aiRate: Boolean = false,
        flex: Boolean = false,
    ): JsonElement {
        val req = apiRequest(path, query, desktop, mobileClient, aiRate).get().build()
        return executeJson(req, unwrapEnvelope = !flex)
    }

    private suspend fun postForm(path: String, form: List<Pair<String, String>>): JsonElement {
        val fb = FormBody.Builder()
        for ((k, v) in form) fb.add(k, v)
        val req = apiRequest(path).post(fb.build()).build()
        return executeJson(req, unwrapEnvelope = true)
    }

    private suspend fun postJson(
        path: String,
        payload: JsonElement,
        desktop: Boolean = false,
        aiRate: Boolean = false,
        flex: Boolean = false,
    ): JsonElement {
        val body = payload.toString().toRequestBody(JSON_MEDIA)
        val req = apiRequest(path, desktop = desktop, aiRate = aiRate)
            .header("Cache-Control", "no-cache")
            .post(body)
            .build()
        return executeJson(req, unwrapEnvelope = !flex)
    }

    private suspend fun fetchText(url: String): String = withContext(Dispatchers.IO) {
        val req = Request.Builder().url(url).header("User-Agent", CLIENT_ID).get().build()
        http.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code}")
            resp.body?.string().orEmpty()
        }
    }

    suspend fun fetchAccount(): FfiAccount {
        val v = getApi("/account/status").obj() ?: throw IllegalStateException("Invalid account response")
        val acct = v["account"].obj() ?: throw IllegalStateException("Missing account")
        val uid = acct.long("uid")
        if (uid == 0L) throw IllegalStateException("Unauthorized")
        val login = acct.str("login").orEmpty()
        val displayName = acct.str("displayName") ?: acct.str("fullName") ?: login
        val hasPlus = v["plus"].obj()?.bool("hasPlus") ?: false
        val avatar = runCatching { fetchAvatar() }.getOrNull()
        return FfiAccount(uid = uid, login = login, displayName = displayName, hasPlus = hasPlus, avatarUrl = avatar)
    }

    private suspend fun fetchAvatar(): String? = withContext(Dispatchers.IO) {
        val tok = token ?: return@withContext null
        val req = Request.Builder()
            .url("https://login.yandex.ru/info?format=json")
            .header("User-Agent", APP_UA)
            .header("Authorization", "OAuth $tok")
            .get()
            .build()
        http.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) return@use null
            val obj = json.parseToJsonElement(resp.body?.string().orEmpty()).obj() ?: return@use null
            if (obj.bool("is_avatar_empty")) return@use null
            val id = obj.str("default_avatar_id")?.trim().orEmpty()
            if (id.isEmpty()) return@use null
            "https://avatars.yandex.net/get-yapic/$id/islands-200"
        }
    }

    suspend fun resolveAudioStream(trackId: String, quality: FfiQuality): ResolvedAudioStream {
        val cleanId = trackId.substringBefore(':')
        if (quality == FfiQuality.BEST) {
            val fi = runCatching { fetchFileInfo(cleanId, quality) }.getOrNull()
            if (fi != null && (fi.codec.contains("flac", ignoreCase = true) || fi.bitrateKbps >= 320)) {
                return fi
            }
            val legacy = runCatching { fetchLegacyStream(cleanId, quality) }.getOrNull()
            if (legacy != null && (fi == null || legacy.codec.contains("flac", ignoreCase = true) || legacy.bitrateKbps > fi.bitrateKbps)) {
                return legacy
            }
            if (fi != null) return fi
        }
        val legacy = runCatching { fetchLegacyStream(cleanId, quality) }.getOrNull()
        if (legacy != null) return legacy
        return fetchFileInfo(cleanId, quality)
    }

    private suspend fun fetchFileInfo(trackId: String, quality: FfiQuality): ResolvedAudioStream {

        val attempts = if (quality == FfiQuality.BEST) {
            listOf(
                Triple("/get-file-info", "raw", false),
                Triple("/get-file-info", "encraw", false),
                Triple("/get-file-info", "encraw", true),
                Triple("/resources/v2/file-info", "encraw", false),
            )
        } else {
            listOf(
                Triple("/get-file-info", "raw", false),
                Triple("/get-file-info", "encraw", false),
                Triple("/get-file-info", "encraw", true),
            )
        }

        var bestLossy: ResolvedAudioStream? = null
        var lastError: Throwable? = null
        val codecsList = if (quality == FfiQuality.BEST) CODECS_BEST else CODECS_LOSSY
        val qName = quality.apiFileInfoName()

        for ((path, transport, mobile) in attempts) {
            try {
                val ts = System.currentTimeMillis() / 1000L
                val sign = fileInfoSign(ts, trackId, qName, codecsList, transport)
                val v = getApi(
                    path = path,
                    query = listOf(
                        "ts" to ts.toString(),
                        "trackId" to trackId,
                        "quality" to qName,
                        "codecs" to codecsList.joinToString(","),
                        "transports" to transport,
                        "sign" to sign,
                    ),
                    desktop = !mobile,
                    mobileClient = mobile,
                ).obj() ?: continue

                val body = v["fileInfo"].obj() ?: v["downloadInfo"].obj() ?: v
                val info = parseFileInfo(body) ?: continue
                val isFlac = info.codec.contains("flac", ignoreCase = true)
                if (quality != FfiQuality.BEST || isFlac) {
                    return info
                }
                if (bestLossy == null || info.bitrateKbps > bestLossy.bitrateKbps) {
                    bestLossy = info
                }
            } catch (e: Throwable) {
                lastError = e
            }
        }
        return bestLossy ?: throw (lastError ?: IllegalStateException("Stream unavailable"))
    }

    private fun parseFileInfo(body: JsonObject): ResolvedAudioStream? {
        val transport = body.str("transport").orEmpty()
        val key = when (transport) {
            "", "raw" -> null
            "encraw" -> {
                val hex = body.str("key") ?: return null
                AesCtrCrypto.parseHexKey(hex) ?: return null
            }
            else -> return null
        }
        val urls = buildList {
            body["urls"].arr().forEach { el ->
                val u = el.strVal()?.let(::ensureHttps)
                if (!u.isNullOrBlank() && isTrustedYandexHost(u)) add(u)
            }
            body.str("url")?.let(::ensureHttps)?.let { u ->
                if (u.isNotBlank() && isTrustedYandexHost(u) && u !in this) add(u)
            }
        }
        if (urls.isEmpty()) return null
        val codecRaw = body.str("codec")?.takeIf { it.isNotBlank() } ?: body.str("quality").orEmpty()
        val bitrate = (body.long("bitrate").takeIf { it > 0L } ?: body.long("bitrateInKbps")).toInt()
        val size = body.long("size")
        return ResolvedAudioStream(
            urls = urls,
            codec = normalizeCodecLabel(codecRaw),
            bitrateKbps = bitrate,
            sizeBytes = size,
            aesKey = key,
        )
    }

    private suspend fun fetchLegacyStream(trackId: String, quality: FfiQuality): ResolvedAudioStream {
        val arr = getApi("/tracks/$trackId/download-info").arr()
        data class DlInfo(val codec: String, val bitrate: Int, val url: String, val preview: Boolean)
        val candidates = arr.mapNotNull { el ->
            val o = el.obj() ?: return@mapNotNull null
            val url = o.str("downloadInfoUrl") ?: return@mapNotNull null
            val preview = o.bool("preview")
            if (preview || url.isBlank()) return@mapNotNull null
            DlInfo(
                codec = o.str("codec").orEmpty().lowercase(),
                bitrate = o.long("bitrateInKbps").toInt(),
                url = ensureHttps(url),
                preview = preview,
            )
        }
        if (candidates.isEmpty()) throw IllegalStateException("Region restricted or unavailable")

        fun rank(c: String): Int = when {
            c.contains("flac") -> 0
            c.contains("mp3") -> 1
            c.contains("aac") -> 2
            else -> 3
        }
        val picked = when (quality) {
            FfiQuality.SAVER -> candidates.minWithOrNull(compareBy<DlInfo> { it.bitrate }.thenBy { rank(it.codec) })
            FfiQuality.BEST -> candidates.maxWithOrNull(compareBy<DlInfo> { it.bitrate }.thenByDescending { -rank(it.codec) })
            FfiQuality.BALANCED -> candidates.filter { it.bitrate <= 192 }
                .maxWithOrNull(compareBy<DlInfo> { it.bitrate }.thenByDescending { -rank(it.codec) })
                ?: candidates.minWithOrNull(compareBy<DlInfo> { it.bitrate }.thenBy { rank(it.codec) })
        } ?: throw IllegalStateException("No playable stream")

        if (!isTrustedYandexHost(picked.url)) throw IllegalStateException("Untrusted stream host")
        val xml = fetchText(picked.url)
        val host = xmlTag(xml, "host") ?: throw IllegalStateException("Missing host")
        val path = xmlTag(xml, "path") ?: throw IllegalStateException("Missing path")
        val ts = xmlTag(xml, "ts") ?: throw IllegalStateException("Missing ts")
        val s = xmlTag(xml, "s") ?: throw IllegalStateException("Missing s")
        val trimmedPath = path.removePrefix("/")
        val urls = STREAM_SALTS.map { salt ->
            val sign = md5Hex("$salt$trimmedPath$s")
            "https://$host/get-mp3/$sign/$ts/$trimmedPath"
        }
        return ResolvedAudioStream(
            urls = urls,
            codec = normalizeCodecLabel(picked.codec),
            bitrateKbps = picked.bitrate,
            sizeBytes = 0L,
            aesKey = null,
        )
    }

    suspend fun downloadAudioToFile(stream: ResolvedAudioStream, destFile: File): Long = withContext(Dispatchers.IO) {
        var lastErr: Throwable? = null
        for (url in stream.urls) {
            if (!isTrustedYandexHost(url)) continue
            val tmp = File(destFile.parentFile, "${destFile.name}.part")
            try {
                currentCoroutineContext().ensureActive()
                val req = Request.Builder().url(url).header("User-Agent", CLIENT_ID).get().build()
                http.newCall(req).execute().use { resp ->
                    if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code}")
                    val input = resp.body?.byteStream() ?: throw IllegalStateException("Empty body")
                    var total = 0L
                    FileOutputStream(tmp).use { out ->
                        val buf = ByteArray(32 * 1024)
                        while (true) {
                            currentCoroutineContext().ensureActive()
                            val n = input.read(buf)
                            if (n <= 0) break
                            stream.aesKey?.let { key ->
                                AesCtrCrypto.applyAt(key, total, buf, 0, n)
                            }
                            out.write(buf, 0, n)
                            total += n.toLong()
                        }
                        out.flush()
                    }
                    if (total <= 0L) {
                        tmp.delete()
                        throw IllegalStateException("Empty audio file")
                    }
                    if (!tmp.renameTo(destFile)) {
                        tmp.copyTo(destFile, overwrite = true)
                        tmp.delete()
                    }
                    return@withContext total
                }
            } catch (e: CancellationException) {
                tmp.delete()
                throw e
            } catch (e: Throwable) {
                tmp.delete()
                lastErr = e
            }
        }
        throw (lastErr ?: IllegalStateException("Download failed"))
    }

    suspend fun fetchHome(): List<FfiShelf> = coroutineScope {
        val dPersonal = async { runCatching { fetchPersonalPlaylists() }.getOrDefault(emptyList()) }
        val dReleases = async { runCatching { fetchNewReleases() }.getOrDefault(emptyList()) }
        val dChart = async { runCatching { fetchChart() }.getOrDefault(emptyList()) }
        val dEditorial = async { runCatching { fetchEditorialSkeleton() }.getOrDefault(emptyList()) }

        val out = mutableListOf<FfiShelf>()
        val personal = dPersonal.await()
        if (personal.isNotEmpty()) {
            out.add(FfiShelf(kind = FfiShelfKind.PERSONAL, items = personal.map { FfiShelfItem.Playlist(it) }))
        }
        val releases = dReleases.await()
        if (releases.isNotEmpty()) {
            out.add(FfiShelf(kind = FfiShelfKind.NEW_RELEASES, items = releases.map { FfiShelfItem.Album(it) }))
        }
        val chart = dChart.await()
        if (chart.isNotEmpty()) {
            out.add(FfiShelf(kind = FfiShelfKind.CHART, items = chart.map { FfiShelfItem.Track(it) }))
        }
        val editorial = dEditorial.await()
        if (editorial.isNotEmpty()) {
            out.addAll(editorial)
        } else {
            val fallback = runCatching { fetchLandingPlaylists("new-playlists") }.getOrDefault(emptyList())
            if (fallback.isNotEmpty()) {
                out.add(FfiShelf(kind = FfiShelfKind.EDITORIAL, items = fallback.map { FfiShelfItem.Playlist(it) }))
            }
        }
        out
    }

    private suspend fun fetchPersonalPlaylists(): List<FfiPlaylist> {
        val feed = runCatching { getApi("/feed").obj() }.getOrNull()
        if (feed != null) {
            val gen = feed["generatedPlaylists"].arr().mapNotNull { el ->
                el.obj()?.get("data").obj()?.let(::parsePlaylist)
            }.filter { it.title.isNotBlank() }
            if (gen.isNotEmpty()) return gen
        }
        return fetchLandingPlaylists("personal-playlists")
    }

    private suspend fun fetchLandingPlaylists(block: String): List<FfiPlaylist> {
        val v = getApi("/landing3", listOf("blocks" to block)).obj() ?: return emptyList()
        return extractLandingEntities(v).mapNotNull(::parsePlaylist).filter { it.title.isNotBlank() }
    }

    private suspend fun fetchNewReleases(): List<FfiAlbum> {
        val direct = runCatching { getApi("/landing3/new-releases").obj() }.getOrNull()
        if (direct != null) {
            val ids = direct["newReleases"].arr().take(36).mapNotNull { it.idStr() }.filter { it.isNotBlank() }
            if (ids.isNotEmpty()) {
                val albums = runCatching { fetchAlbumsByIds(ids) }.getOrDefault(emptyList())
                if (albums.isNotEmpty()) return albums
            }
        }
        val v = getApi("/landing3", listOf("blocks" to "new-releases")).obj() ?: return emptyList()
        return extractLandingEntities(v).mapNotNull(::parseAlbum).filter { it.id.isNotBlank() }
    }

    private suspend fun fetchChart(): List<FfiTrack> {
        val v = getApi("/landing3", listOf("blocks" to "chart")).obj() ?: return emptyList()
        val out = mutableListOf<FfiTrack>()
        for (block in v["blocks"].arr()) {
            for (entity in block.obj()?.get("entities").arr()) {
                val tr = entity.obj()?.get("data").obj()?.get("track").obj()?.let(::parseTrack)
                if (tr != null && tr.id.isNotBlank()) out.add(tr)
            }
        }
        return out
    }

    private suspend fun fetchEditorialSkeleton(): List<FfiShelf> {
        val sk = getApi("/landing/skeleton/main", desktop = true, flex = true).obj() ?: return emptyList()
        val specs = extractSkeletonBlocks(sk, tabId = "popular", limit = 16)
        return fetchSkeletonBlocks(specs)
    }

    suspend fun fetchMixCollection(target: String): List<FfiShelf> {
        val clean = target.trim()
        if (clean.startsWith("tag:")) {
            val tag = clean.removePrefix("tag:")
            val v = getApi("/tags/$tag/playlist-ids").obj() ?: return emptyList()
            val title = v["tag"].obj()?.str("name")?.trim()?.takeIf { it.isNotBlank() }
            val keys = v["ids"].arr().take(36).mapNotNull { el ->
                val o = el.obj() ?: return@mapNotNull null
                val uid = o.long("uid")
                val kind = o.long("kind")
                if (uid > 0L && kind > 0L) "$uid:$kind" else null
            }
            if (keys.isEmpty()) return emptyList()
            val playlists = fetchPlaylistsByKeys(keys).filter { it.title.isNotBlank() }
            if (playlists.isEmpty()) return emptyList()
            return listOf(FfiShelf(kind = FfiShelfKind.CATALOG, title = title, items = playlists.map { FfiShelfItem.Playlist(it) }))
        }
        if (clean.startsWith("skeleton:")) {
            val skId = clean.removePrefix("skeleton:")
            val sk = getApi("/landing/skeleton/$skId", desktop = true, flex = true).obj() ?: return emptyList()
            val specs = extractSkeletonBlocks(sk, tabId = null, limit = 12)
            return fetchSkeletonBlocks(specs)
        }
        return emptyList()
    }

    private data class SkeletonBlockSpec(val kind: String, val title: String, val subtitle: String?, val uri: String)

    private fun extractSkeletonBlocks(sk: JsonObject, tabId: String?, limit: Int): List<SkeletonBlockSpec> {
        val raw = mutableListOf<JsonObject>()
        for (b in sk["blocks"].arr()) {
            val obj = b.obj() ?: continue
            if (obj.str("type") == "TABS") {
                val tabs = obj["data"].obj()?.get("tabs").arr().mapNotNull { it.obj() }
                val picked = tabId?.let { want -> tabs.firstOrNull { it.str("id") == want } }
                val list = if (picked != null) listOf(picked) else tabs
                for (tab in list) {
                    tab["blocks"].arr().mapNotNull { it.obj() }.forEach { raw.add(it) }
                }
            } else {
                raw.add(obj)
            }
        }
        val supported = setOf(
            "MIXES_MUSIC", "OPEN_PLAYLIST", "EDITORIAL_NEW_RELEASES",
            "EDITORIAL_COMPILATION", "NEW_PLAYLISTS", "EDITORIAL_ARTISTS", "META_TAG_PLAYLISTS",
        )
        val out = mutableListOf<SkeletonBlockSpec>()
        val seen = HashSet<String>()
        for (b in raw) {
            if (out.size >= limit) break
            val ty = b.str("type") ?: continue
            if (ty !in supported) continue
            val data = b["data"].obj() ?: continue
            val uri = data["source"].obj()?.str("uri")?.trim() ?: continue
            if (!uri.startsWith('/') || uri.startsWith("//") || uri.contains("://") || uri.contains("..")) continue
            if (!seen.add(uri)) continue
            out.add(
                SkeletonBlockSpec(
                    kind = ty,
                    title = data.str("title")?.trim().orEmpty(),
                    subtitle = data.str("description")?.trim()?.takeIf { it.isNotBlank() },
                    uri = uri,
                ),
            )
        }
        return out
    }

    private suspend fun fetchSkeletonBlocks(specs: List<SkeletonBlockSpec>): List<FfiShelf> = coroutineScope {
        val sem = Semaphore(5)
        specs.map { spec ->
            async {
                sem.withPermit {
                    runCatching {
                        val v = getApi(spec.uri, desktop = true, flex = true).obj() ?: return@runCatching null
                        parseSkeletonBlock(spec, v)
                    }.getOrNull()
                }
            }
        }.awaitAll().filterNotNull()
    }

    private fun parseSkeletonBlock(spec: SkeletonBlockSpec, v: JsonObject): FfiShelf? {
        val items = mutableListOf<FfiShelfItem>()
        var playlistUid: Long? = null
        var playlistKind: Long? = null
        var title = spec.title.takeIf { it.isNotBlank() }
        val kind = if (spec.kind == "MIXES_MUSIC") FfiShelfKind.MIXES else FfiShelfKind.CATALOG

        when (spec.kind) {
            "MIXES_MUSIC" -> {
                for (el in v["items"].arr()) {
                    val d = el.obj()?.get("data").obj() ?: continue
                    val target = parseMixTarget(d) ?: continue
                    val name = d.str("title")?.trim().orEmpty()
                    if (name.isEmpty()) continue
                    val firstCov = d["covers"].arr().firstOrNull()?.obj()
                    val covUri = firstCov?.str("uri")?.takeIf { it.isNotBlank() }
                    val color = firstCov?.str("color")?.takeIf { it.isNotBlank() }
                    items.add(
                        FfiShelfItem.Mix(
                            FfiMixCard(
                                id = d["id"]?.idStr().orEmpty(),
                                title = name,
                                coverUrl = covUri?.let { coverUrl(it, 400u) },
                                color = color,
                                target = target,
                            ),
                        ),
                    )
                }
            }

            "OPEN_PLAYLIST" -> {
                v["playlist"].obj()?.let { pl ->
                    val u = pl.long("uid")
                    val k = pl.long("kind")
                    if (u > 0L && k > 0L) {
                        playlistUid = u
                        playlistKind = k
                    }
                    if (title == null) title = pl.str("title")?.trim()?.takeIf { it.isNotBlank() }
                }
                v["tracks"].arr().take(12).forEach { el ->
                    el.obj()?.let(::parseTrack)?.takeIf { it.id.isNotBlank() }?.let { items.add(FfiShelfItem.Track(it)) }
                }
            }

            "EDITORIAL_NEW_RELEASES" -> {
                v["newReleases"].arr().forEach { el ->
                    val o = el.obj() ?: return@forEach
                    parseAlbum(o["album"].obj() ?: o)?.takeIf { it.id.isNotBlank() }?.let { items.add(FfiShelfItem.Album(it)) }
                }
            }

            "EDITORIAL_ARTISTS" -> {
                v["items"].arr().forEach { el ->
                    val d = el.obj()?.get("data").obj() ?: el.obj() ?: return@forEach
                    parseArtist(d["artist"].obj() ?: d)?.takeIf { it.id.isNotBlank() }?.let { items.add(FfiShelfItem.Artist(it)) }
                }
            }

            else -> {
                v["items"].arr().forEach { el ->
                    val o = el.obj() ?: return@forEach
                    val ty = o.str("type").orEmpty()
                    val d = o["data"].obj() ?: o
                    when {
                        ty.contains("album") || (d["album"] != null && d["playlist"] == null) -> {
                            parseAlbum(d["album"].obj() ?: d)?.takeIf { it.id.isNotBlank() }?.let { items.add(FfiShelfItem.Album(it)) }
                        }
                        ty.contains("artist") || (d["artist"] != null && d["playlist"] == null) -> {
                            parseArtist(d["artist"].obj() ?: d)?.takeIf { it.id.isNotBlank() }?.let { items.add(FfiShelfItem.Artist(it)) }
                        }
                        else -> {
                            parsePlaylist(d["playlist"].obj() ?: d)?.takeIf { it.title.isNotBlank() }?.let { items.add(FfiShelfItem.Playlist(it)) }
                        }
                    }
                }
            }
        }

        if (items.isEmpty()) return null
        return FfiShelf(
            kind = kind,
            title = title,
            subtitle = spec.subtitle,
            playlistUid = playlistUid,
            playlistKind = playlistKind,
            items = items,
        )
    }

    private fun parseMixTarget(d: JsonObject): String? {
        val action = d["action"].obj() ?: return null
        val web = action.str("weblink").orEmpty()
        if (web.startsWith("/tag/") && !web.removePrefix("/tag/").contains('/')) return "tag:${web.removePrefix("/tag/")}"
        if (web.startsWith("/landing/") && !web.removePrefix("/landing/").contains('/')) return "skeleton:${web.removePrefix("/landing/")}"
        val deep = action.str("deeplink").orEmpty()
        if (deep.startsWith("yandexmusic://tag/")) return "tag:${deep.removePrefix("yandexmusic://tag/")}"
        if (deep.startsWith("yandexmusic://landing/")) return "skeleton:${deep.removePrefix("yandexmusic://landing/")}"
        return null
    }

    suspend fun fetchWheel(seeds: List<String> = emptyList()): List<FfiWheelItem> {
        val payload = if (seeds.isNotEmpty()) {
            buildJsonObject { putJsonArray("seeds") { seeds.forEach { add(it) } } }
        } else {
            JsonObject(emptyMap())
        }
        val v = postJson("/wheel/new", payload, desktop = true, aiRate = true, flex = true).obj() ?: return emptyList()
        return v["items"].arr().mapNotNull { el ->
            val it = el.obj() ?: return@mapNotNull null
            val d = it["data"].obj() ?: return@mapNotNull null
            val wave = d["wave"].obj() ?: return@mapNotNull null
            val name = wave.str("name")?.trim().orEmpty()
            if (name.isEmpty()) return@mapNotNull null
            val desc = it.str("description")?.trim()?.takeIf { s -> s.isNotEmpty() } ?: wave.str("description")?.trim().orEmpty()
            val agent = d["agent"].obj()
            val covObj = agent?.get("cover").obj()
            val covUri = covObj?.str("uri")?.takeIf { u -> u.isNotBlank() }
            val round = agent?.get("entity").obj()?.str("type") == "artist"
            val controlAccent = it.str("style") == "CONTROL_ACCENT"
            val rgb = covObj?.str("color")?.let(::parseHexRgb)
            val waveSeeds = wave["seeds"].arr().mapNotNull { s -> s.strVal() }
            val station = waveSeeds.firstOrNull { s -> s != "user:onyourwave" }?.let { s ->
                if (s.startsWith("artist-tracks:")) "artist:${s.removePrefix("artist-tracks:")}" else s
            }
            FfiWheelItem(
                key = station ?: "onyourwave",
                name = name,
                description = desc,
                coverUrl = covUri?.let { u -> coverUrl(u, 300u) },
                round = round,
                controlAccent = controlAccent,
                color = rgb,
                seeds = waveSeeds,
            )
        }
    }

    suspend fun fetchWaveBatch(
        preset: String,
        extraSeeds: List<String>,
        sessionId: String?,
        recentQueueIds: List<String>,
    ): WaveBatchResult {
        val allSeeds = resolveWaveSeeds(preset, extraSeeds)

        val sessionResult = runCatching {
            val v = if (!sessionId.isNullOrBlank()) {
                val body = buildJsonObject {
                    putJsonArray("queue") { recentQueueIds.forEach { add(it) } }
                }
                postJson("/rotor/session/$sessionId/tracks", body, desktop = true, aiRate = true, flex = true).obj()
            } else {
                val body = buildJsonObject {
                    putJsonArray("seeds") { allSeeds.forEach { add(it) } }
                    put("includeTracksInResponse", true)
                    put("includeWaveModel", true)
                    put("interactive", true)
                    if (recentQueueIds.isNotEmpty()) {
                        putJsonArray("queue") { recentQueueIds.forEach { add(it) } }
                    }
                }
                postJson("/rotor/session/new", body, desktop = true, aiRate = true, flex = true).obj()
            } ?: throw IllegalStateException("Empty rotor session")

            val sid = v.str("radioSessionId") ?: sessionId
            val batchId = v.str("batchId")
            val tracks = v["sequence"].arr().mapNotNull { item ->
                item.obj()?.get("track").obj()?.let(::parseTrack)
            }.filter { it.id.isNotBlank() }
            if (tracks.isEmpty()) throw IllegalStateException("Empty wave sequence")
            WaveBatchResult(sessionId = sid, batchId = batchId, tracks = tracks)
        }.getOrNull()

        if (sessionResult != null) return sessionResult

        val (station, baseSeeds) = stationOf(preset)
        val query = mutableListOf<Pair<String, String>>()
        (baseSeeds + extraSeeds).distinct().forEach { query.add("seeds" to it) }
        recentQueueIds.lastOrNull()?.let { query.add("queue" to it) }
        val v = getApi("/rotor/station/$station/tracks", query = query, aiRate = true).obj()
            ?: throw IllegalStateException("Empty rotor station")
        val batchId = v.str("batchId")
        val tracks = v["sequence"].arr().mapNotNull { item ->
            item.obj()?.get("track").obj()?.let(::parseTrack)
        }.filter { it.id.isNotBlank() }
        return WaveBatchResult(sessionId = null, batchId = batchId, tracks = tracks)
    }

    suspend fun sendWaveFeedback(
        preset: String,
        sessionId: String?,
        batchId: String?,
        eventType: String,
        trackId: String?,
        playedSecs: Double?,
    ) {
        val ts = iso8601Now()
        if (!sessionId.isNullOrBlank()) {
            val ev = buildJsonObject {
                put("type", eventType)
                put("timestamp", ts)
                if (!trackId.isNullOrBlank()) put("trackId", trackId)
                if (playedSecs != null) put("totalPlayedSeconds", playedSecs)
            }
            val body = buildJsonObject {
                put("event", ev)
                put("from", "desktop_win-radio-web-glint")
                if (!batchId.isNullOrBlank()) put("batchId", batchId)
            }
            runCatching { postJson("/rotor/session/$sessionId/feedback/", body, desktop = true, flex = true) }
        } else {
            val (station, _) = stationOf(preset)
            val body = buildJsonObject {
                put("type", eventType)
                put("timestamp", ts)
                if (!trackId.isNullOrBlank()) put("trackId", trackId)
                if (!batchId.isNullOrBlank()) put("batchId", batchId)
                if (playedSecs != null) put("totalPlayedSeconds", playedSecs)
            }
            runCatching { postJson("/rotor/station/$station/feedback", body) }
        }
    }

    private fun resolveWaveSeeds(preset: String, extra: List<String>): List<String> {
        val out = mutableListOf<String>()
        if (extra.isNotEmpty() && extra.first().contains(':')) {
            out.addAll(extra)
        } else {
            val (station, seeds) = stationOf(preset)
            out.add(station)
            out.addAll(seeds)
            out.addAll(extra)
        }
        return out.distinct()
    }

    private fun stationOf(id: String): Pair<String, List<String>> {
        if (id == "collection") return "user:onyourwave" to listOf("settingDiversity:favorite")
        val preset = wavePresets().firstOrNull { it.id == id }
        if (preset != null) return preset.station to preset.seeds
        if (id.contains(':')) return id to emptyList()
        return "user:onyourwave" to listOf("settingDiversity:default")
    }

    suspend fun fetchLikedTracks(uid: Long): List<FfiTrack> {
        val v = getApi("/users/$uid/likes/tracks").obj() ?: return emptyList()
        val refs = v["library"].obj()?.get("tracks").arr().mapNotNull { el ->
            val o = el.obj() ?: return@mapNotNull null
            val id = o["id"]?.idStr() ?: return@mapNotNull null
            val albumId = o["albumId"]?.idStr()
            val ts = o.str("timestamp").orEmpty()
            Triple(if (!albumId.isNullOrBlank()) "$id:$albumId" else id, id, ts)
        }.sortedByDescending { it.third }
        if (refs.isEmpty()) return emptyList()
        return fetchTracksByIds(refs.map { it.first })
    }

    suspend fun fetchLikedCover(uid: Long): String? {
        val arr = postForm("/playlists/list", listOf("playlistIds" to "$uid:3")).arr()
        val o = arr.firstOrNull()?.obj() ?: return null
        val covObj = o["cover"].obj()
        val own = covObj?.takeIf { it.str("type") != "mosaic" }?.str("uri")?.takeIf { it.isNotBlank() }
        val tpl = own ?: o.str("ogImage")?.takeIf { it.isNotBlank() } ?: return null
        return coverUrl(tpl, 1000u)
    }

    suspend fun fetchDislikedTracks(uid: Long): List<FfiTrack> {
        val v = getApi("/users/$uid/dislikes/tracks").obj() ?: return emptyList()
        val refs = v["library"].obj()?.get("tracks").arr().mapNotNull { el ->
            val o = el.obj() ?: return@mapNotNull null
            val id = o["id"]?.idStr() ?: return@mapNotNull null
            val ts = o.str("timestamp").orEmpty()
            id to ts
        }.sortedByDescending { it.second }
        if (refs.isEmpty()) return emptyList()
        return fetchTracksByIds(refs.map { it.first })
    }

    suspend fun fetchLikedAlbums(uid: Long): List<FfiAlbum> {
        val arr = getApi("/users/$uid/likes/albums", listOf("rich" to "true")).arr()
        return unwrapNewestFirst(arr, "album").mapNotNull(::parseAlbum)
    }

    suspend fun fetchLikedArtists(uid: Long): List<FfiArtist> {
        val arr = getApi("/users/$uid/likes/artists", listOf("with-timestamps" to "true")).arr()
        return unwrapNewestFirst(arr, "artist").mapNotNull(::parseArtist)
    }

    suspend fun fetchDislikedArtists(uid: Long): List<FfiArtist> {
        val arr = getApi("/users/$uid/dislikes/artists", listOf("with-timestamps" to "true")).arr()
        return unwrapNewestFirst(arr, "artist").mapNotNull(::parseArtist)
    }

    suspend fun fetchLikedPlaylists(uid: Long): List<FfiPlaylist> {
        val arr = getApi("/users/$uid/likes/playlists").arr()
        return unwrapNewestFirst(arr, "playlist").mapNotNull(::parsePlaylist)
    }

    suspend fun fetchUserPlaylists(uid: Long): List<FfiPlaylist> {
        val arr = getApi("/users/$uid/playlists/list").arr()
        return arr.mapNotNull { el ->
            val o = el.obj() ?: return@mapNotNull null
            val pl = parsePlaylist(o) ?: return@mapNotNull null
            pl to (o.str("modified") ?: o.str("created").orEmpty())
        }.sortedByDescending { it.second }.map { it.first }
    }

    suspend fun fetchTopArtists(count: Int = 12): List<FfiTopArtist> {
        val clamped = count.coerceIn(1, 50)
        val v = getApi("/personal/top/artists/month?count=$clamped", desktop = true, flex = true).obj() ?: return emptyList()
        val out = mutableListOf<FfiTopArtist>()
        for (el in v["artists"].arr()) {
            val item = el.obj() ?: continue
            val ar = item["artist"].obj()?.let(::parseArtist) ?: continue
            if (ar.id.isBlank() || ar.name.isBlank()) continue
            val secs = item.long("listenTimeSeconds").coerceAtLeast(0L).toULong()
            val top = item["top"].obj()
            val pos = (top?.long("position")?.takeIf { it > 0L } ?: (out.size + 1).toLong()).toUInt()
            val prog = top?.str("progress") ?: "same"
            out.add(FfiTopArtist(artist = ar, seconds = secs, position = pos, progress = prog))
        }
        return out
    }

    suspend fun fetchPresaves(uid: Long): List<FfiAlbum> {
        val v = getApi("/users/$uid/presaves").obj() ?: return emptyList()
        val out = mutableListOf<FfiAlbum>()
        val seen = HashSet<String>()
        for (key in listOf("upcomingAlbums", "presaves", "albums")) {
            for (el in v[key].arr()) {
                val raw = el.obj()?.get("album").obj() ?: el.obj() ?: continue
                val al = parseAlbum(raw) ?: continue
                if (al.id.isBlank() || al.alreadyReleased || !seen.add(al.id)) continue
                out.add(al.copy(upcoming = true))
            }
        }
        return out
    }

    suspend fun setPresave(uid: Long, albumId: String, add: Boolean) {
        if (add) {
            postForm("/users/$uid/presaves/add", listOf("album-id" to albumId, "like-after-release" to "true"))
        } else {
            postForm("/users/$uid/presaves/remove", listOf("album-id" to albumId))
        }
    }

    suspend fun fetchTracksByIds(ids: List<String>): List<FfiTrack> {
        if (ids.isEmpty()) return emptyList()
        val out = mutableListOf<FfiTrack>()
        for (chunk in ids.chunked(100)) {
            val form = listOf("track-ids" to chunk.joinToString(","))
            val arr = postForm("/tracks", form).arr()
            arr.mapNotNull { it.obj()?.let(::parseTrack) }.forEach { out.add(it) }
        }
        val order = HashMap<String, Int>(ids.size)
        ids.forEachIndexed { i, raw -> order.putIfAbsent(raw.substringBefore(':'), i) }
        return out.sortedBy { order[it.id] ?: Int.MAX_VALUE }
    }

    suspend fun fetchAlbumsByIds(ids: List<String>): List<FfiAlbum> {
        if (ids.isEmpty()) return emptyList()
        val out = mutableListOf<FfiAlbum>()
        for (chunk in ids.chunked(100)) {
            val arr = postForm("/albums", listOf("album-ids" to chunk.joinToString(","))).arr()
            arr.mapNotNull { it.obj()?.let(::parseAlbum) }.forEach { out.add(it) }
        }
        return out
    }

    suspend fun fetchPlaylistsByKeys(keys: List<String>): List<FfiPlaylist> {
        if (keys.isEmpty()) return emptyList()
        val out = mutableListOf<FfiPlaylist>()
        for (chunk in keys.chunked(50)) {
            val arr = postForm("/playlists/list", listOf("playlistIds" to chunk.joinToString(","))).arr()
            arr.mapNotNull { it.obj()?.let(::parsePlaylist) }.forEach { out.add(it) }
        }
        return out
    }

    suspend fun fetchAlbum(id: String): FfiAlbum {
        val v = getApi("/albums/$id/with-tracks").obj() ?: throw IllegalStateException("Album not found")
        return parseAlbum(v) ?: throw IllegalStateException("Failed to parse album")
    }

    suspend fun fetchPlaylist(uid: Long, kind: Long): FfiPlaylist {
        val v = getApi("/users/$uid/playlists/$kind", listOf("rich-tracks" to "true")).obj()
            ?: throw IllegalStateException("Playlist not found")
        val pl = parsePlaylist(v)?.let { if (it.uid == 0L) it.copy(uid = uid, key = "$uid:$kind") else it }
            ?: throw IllegalStateException("Failed to parse playlist")
        val missingIds = v["tracks"].arr().mapNotNull { el ->
            val o = el.obj() ?: return@mapNotNull null
            if (o["track"] == null) o["id"]?.idStr()?.takeIf { it.isNotBlank() } else null
        }
        if (missingIds.isNotEmpty() && pl.tracks.size < v["tracks"].arr().size) {
            val resolved = fetchTracksByIds(missingIds).associateBy { it.id }
            val fullTracks = v["tracks"].arr().mapNotNull { el ->
                val o = el.obj() ?: return@mapNotNull null
                o["track"].obj()?.let(::parseTrack) ?: o["id"]?.idStr()?.let { resolved[it.substringBefore(':')] }
            }
            return pl.copy(tracks = fullTracks)
        }
        return pl
    }

    suspend fun fetchArtist(id: String): FfiArtistPage = coroutineScope {
        val dBrief = async { getApi("/artists/$id/brief-info").obj() ?: throw IllegalStateException("Artist not found") }
        val dDirect = async { runCatching { fetchArtistDirectAlbums(id) }.getOrDefault(emptyList()) }
        val dAlso = async { runCatching { fetchArtistAlsoAlbums(id) }.getOrDefault(emptyList()) }

        val v = dBrief.await()
        val artistObj = v["artist"].obj() ?: throw IllegalStateException("Missing artist")
        val artist = parseArtist(artistObj) ?: throw IllegalStateException("Invalid artist")
        val popularTracks = v["popularTracks"].arr().mapNotNull { it.obj()?.let(::parseTrack) }
        val briefAlbums = v["albums"].arr().mapNotNull { it.obj()?.let(::parseAlbum) }
        val directAlbums = dDirect.await()

        val mergedAlbums = mutableListOf<FfiAlbum>()
        val seenIds = HashSet<String>()
        for (al in directAlbums + briefAlbums) {
            if (al.id.isNotBlank() && seenIds.add(al.id)) mergedAlbums.add(al)
        }

        val releasedIds = mergedAlbums.filter { !it.upcoming && (it.available || it.alreadyReleased) }.mapTo(HashSet()) { it.id }
        val stillUpcoming = mutableListOf<FfiAlbum>()
        for (el in v["upcomingAlbums"].arr()) {
            val al = el.obj()?.let(::parseAlbum) ?: continue
            if (al.id.isBlank()) continue
            if (al.id in releasedIds || al.alreadyReleased) {
                if (seenIds.add(al.id)) mergedAlbums.add(0, al.copy(upcoming = false))
            } else {
                stillUpcoming.add(al.copy(upcoming = true))
            }
        }

        val alsoAlbums = dAlso.await().filter { it.id !in seenIds }
        val similar = v["similarArtists"].arr().mapNotNull { it.obj()?.let(::parseArtist) }
        val stats = v["stats"].obj() ?: artistObj["stats"].obj()
        val listeners = stats?.long("lastMonthListeners")?.takeIf { it > 0L }?.toULong() ?: artist.listeners
        val delta = stats?.long("lastMonthListenersDelta") ?: artist.listenersDelta
        val photos = v["allCovers"].arr().mapNotNull { c ->
            c.obj()?.str("uri")?.takeIf { it.isNotBlank() }?.let { coverUrl(it, 1000u) }
        }.ifEmpty { listOfNotNull(artist.coverTemplate?.let { coverUrl(it, 1000u) }) }

        val donation = v["donations"].arr().firstOrNull()?.obj()?.str("url")
            ?: artist.links.firstOrNull { it.isDonation }?.href

        FfiArtistPage(
            artist = artist,
            popularTracks = popularTracks,
            albums = mergedAlbums,
            upcomingAlbums = stillUpcoming,
            alsoAlbums = alsoAlbums,
            similarArtists = similar,
            listeners = listeners,
            listenersDelta = delta,
            photoUrls = photos,
            donationUrl = donation,
        )
    }

    private suspend fun fetchArtistDirectAlbums(id: String): List<FfiAlbum> {
        val out = mutableListOf<FfiAlbum>()
        val seen = HashSet<String>()
        for (page in 0 until 8) {
            val v = getApi(
                "/artists/$id/direct-albums",
                listOf("page" to page.toString(), "page-size" to "100", "sort-by" to "year", "sort-order" to "desc"),
            ).obj() ?: break
            val batch = v["albums"].arr().mapNotNull { it.obj()?.let(::parseAlbum) }
            batch.forEach { if (it.id.isNotBlank() && seen.add(it.id)) out.add(it) }
            val total = v["pager"].obj()?.long("total")?.toInt() ?: 0
            if (batch.size < 100 || (total > 0 && (page + 1) * 100 >= total)) break
        }
        return out
    }

    private suspend fun fetchArtistAlsoAlbums(id: String): List<FfiAlbum> {
        val v = getApi(
            "/artists/$id/also-albums",
            listOf("page" to "0", "page-size" to "100", "sort-by" to "year", "sort-order" to "desc"),
        ).obj() ?: return emptyList()
        return v["albums"].arr().mapNotNull { it.obj()?.let(::parseAlbum) }
    }

    suspend fun fetchArtistTracks(id: String, limit: Int = 100): List<FfiTrack> {
        val v = getApi("/artists/$id/tracks", listOf("page" to "0", "page-size" to limit.coerceIn(1, 500).toString())).obj()
            ?: return emptyList()
        return v["tracks"].arr().mapNotNull { it.obj()?.let(::parseTrack) }
    }

    suspend fun fetchSearch(query: String, kind: FfiSearchKind): FfiSearchResult {
        val v = getApi(
            "/search",
            listOf(
                "text" to query,
                "type" to kind.apiType,
                "page" to "0",
                "nocorrect" to "false",
                "playlist-in-best" to "true",
            ),
        ).obj() ?: return FfiSearchResult(text = query)
        return FfiSearchResult(
            text = v.str("text") ?: query,
            tracks = v["tracks"].obj()?.get("results").arr().mapNotNull { it.obj()?.let(::parseTrack) },
            albums = v["albums"].obj()?.get("results").arr().mapNotNull { it.obj()?.let(::parseAlbum) },
            artists = v["artists"].obj()?.get("results").arr().mapNotNull { it.obj()?.let(::parseArtist) },
            playlists = v["playlists"].obj()?.get("results").arr().mapNotNull { it.obj()?.let(::parsePlaylist) },
        )
    }

    suspend fun fetchCredits(trackId: String): List<FfiCredit> {
        val base = trackId.substringBefore(':')
        val v = getApi("/tracks/$base/credits").obj() ?: return emptyList()
        return v["credits"].arr().mapNotNull { el ->
            val o = el.obj() ?: return@mapNotNull null
            val title = o.str("title")?.trim().orEmpty()
            val value = o.str("value")?.trim().orEmpty()
            if (title.isNotEmpty() && value.isNotEmpty()) FfiCredit(title, value) else null
        }
    }

    suspend fun setTrackLike(uid: Long, track: FfiTrack, like: Boolean) {
        val id = if (!track.albumId.isNullOrBlank()) "${track.id}:${track.albumId}" else track.id
        val path = if (like) "/users/$uid/likes/tracks/add-multiple" else "/users/$uid/likes/tracks/remove"
        postForm(path, listOf("track-ids" to id))
    }

    suspend fun setTrackDislike(uid: Long, track: FfiTrack) {
        val id = if (!track.albumId.isNullOrBlank()) "${track.id}:${track.albumId}" else track.id
        postForm("/users/$uid/dislikes/tracks/add-multiple", listOf("track-ids" to id))
    }

    suspend fun undislikeTrack(uid: Long, track: FfiTrack) {
        val id = if (!track.albumId.isNullOrBlank()) "${track.id}:${track.albumId}" else track.id
        postForm("/users/$uid/dislikes/tracks/remove", listOf("track-ids" to id))
    }

    suspend fun setArtistDislike(uid: Long, artistId: String) {
        postForm("/users/$uid/dislikes/artists/add-multiple", listOf("artist-ids" to artistId))
    }

    suspend fun undislikeArtist(uid: Long, artistId: String) {
        postForm("/users/$uid/dislikes/artists/remove", listOf("artist-ids" to artistId))
    }

    suspend fun setItemLike(uid: Long, kind: FfiLikeable, id: String, like: Boolean) {
        val action = if (like) "add-multiple" else "remove"
        postForm("/users/$uid/likes/${kind.plural}/$action", listOf(kind.formKey to id))
    }

    suspend fun createPlaylist(uid: Long, title: String): FfiPlaylist {
        val v = postForm("/users/$uid/playlists/create", listOf("title" to title, "visibility" to "public")).obj()
            ?: throw IllegalStateException("Failed to create playlist")
        return parsePlaylist(v) ?: throw IllegalStateException("Invalid playlist")
    }

    suspend fun renamePlaylist(uid: Long, kind: Long, title: String) {
        postForm("/users/$uid/playlists/$kind/name", listOf("value" to title))
    }

    suspend fun setPlaylistDescription(uid: Long, kind: Long, description: String) {
        postForm("/users/$uid/playlists/$kind/description", listOf("value" to description))
    }

    suspend fun uploadPlaylistCover(uid: Long, kind: Long, bytes: ByteArray, ext: String): FfiPlaylist? {
        val (safeExt, mime) = when (ext.lowercase()) {
            "png" -> "png" to "image/png"
            "webp" -> "webp" to "image/webp"
            else -> "jpg" to "image/jpeg"
        }
        val body = MultipartBody.Builder()
            .setType(MultipartBody.FORM)
            .addFormDataPart("image", "cover.$safeExt", bytes.toRequestBody(mime.toMediaType()))
            .build()
        val req = apiRequest("/users/$uid/playlists/$kind/cover/upload").post(body).build()
        return executeJson(req).obj()?.let(::parsePlaylist)
    }

    suspend fun clearPlaylistCover(uid: Long, kind: Long): FfiPlaylist? {
        return postForm("/users/$uid/playlists/$kind/cover/clear", emptyList()).obj()?.let(::parsePlaylist)
    }

    suspend fun setPlaylistVisibility(uid: Long, kind: Long, private: Boolean) {
        val value = if (private) "private" else "public"
        postForm("/users/$uid/playlists/$kind/visibility", listOf("value" to value))
    }

    suspend fun deletePlaylist(uid: Long, kind: Long) {
        postForm("/users/$uid/playlists/$kind/delete", emptyList())
    }

    suspend fun fetchPlaylistTrackIds(uid: Long, kind: Long): Set<String> {
        val v = getApi("/users/$uid/playlists/$kind", listOf("rich-tracks" to "false")).obj()
            ?: return emptySet()
        return v["tracks"].arr().mapNotNullTo(HashSet()) { el ->
            val o = el.obj() ?: return@mapNotNullTo null
            val rawId = o["id"]?.idStr() ?: o["track"].obj()?.get("id")?.idStr()
            rawId?.substringBefore(':')?.takeIf { it.isNotBlank() }
        }
    }

    suspend fun addTrackToPlaylist(uid: Long, kind: Long, track: FfiTrack): Boolean {
        val pl = fetchPlaylist(uid, kind)
        if (pl.tracks.any { it.id == track.id }) return false
        val item = buildJsonObject {
            put("id", track.id)
            if (!track.albumId.isNullOrBlank()) put("albumId", track.albumId)
        }
        val diff = buildJsonArray {
            add(buildJsonObject {
                put("op", "insert")
                put("at", 0)
                putJsonArray("tracks") { add(item) }
            })
        }
        postForm(
            "/users/$uid/playlists/$kind/change",
            listOf("kind" to kind.toString(), "revision" to pl.revision.toString(), "diff" to diff.toString()),
        )
        return true
    }

    suspend fun removeTrackFromPlaylist(uid: Long, kind: Long, trackId: String): Boolean {
        val v = getApi("/users/$uid/playlists/$kind", listOf("rich-tracks" to "false")).obj()
            ?: return false
        val revision = v.long("revision")
        val indices = v["tracks"].arr().mapIndexedNotNull { idx, el ->
            val o = el.obj() ?: return@mapIndexedNotNull null
            val rawId = o["id"]?.idStr() ?: o["track"].obj()?.get("id")?.idStr()
            val clean = rawId?.substringBefore(':')
            if (clean == trackId) idx else null
        }
        if (indices.isEmpty()) return false
        val diff = buildJsonArray {
            for (idx in indices.asReversed()) {
                add(buildJsonObject {
                    put("op", "delete")
                    put("from", idx)
                    put("to", idx + 1)
                })
            }
        }
        postForm(
            "/users/$uid/playlists/$kind/change",
            listOf("kind" to kind.toString(), "revision" to revision.toString(), "diff" to diff.toString()),
        )
        return true
    }

    suspend fun reportPlay(uid: Long, track: FfiTrack, playedSecs: Double, endSecs: Double, from: String) {
        if (playedSecs < 1.0) return
        val now = iso8601Now()
        val form = mutableListOf(
            "track-id" to track.id,
            "from-cache" to "false",
            "from" to from,
            "play-id" to "${System.currentTimeMillis()}-${track.id}",
            "uid" to uid.toString(),
            "timestamp" to now,
            "track-length-seconds" to "%.3f".format(Locale.US, track.durationMs.toDouble() / 1000.0),
            "total-played-seconds" to "%.3f".format(Locale.US, playedSecs),
            "end-position-seconds" to "%.3f".format(Locale.US, endSecs),
            "client-now" to now,
        )
        track.albumId?.takeIf { it.isNotBlank() }?.let { form.add("album-id" to it) }
        runCatching { postForm("/play-audio", form) }
    }

    suspend fun fetchLyrics(track: FfiTrack): FfiLyrics? = coroutineScope {
        val ymLrc = async { runCatching { fetchYandexLyrics(track.id, "LRC") }.getOrNull() }
        val lrcLib = async { runCatching { fetchLrclibLyrics(track) }.getOrNull() }

        val ym = ymLrc.await()
        if (ym != null && (ym.synced || ym.instrumental)) {
            return@coroutineScope ym
        }

        val ext = lrcLib.await()
        if (ext != null && (ext.synced || ext.instrumental)) {
            val writers = ym?.writers.orEmpty()
            return@coroutineScope if (ext.writers.isEmpty() && writers.isNotEmpty()) ext.copy(writers = writers) else ext
        }

        val ymText = runCatching { fetchYandexLyrics(track.id, "TEXT") }.getOrNull()
        ymText ?: ym ?: ext
    }

    private suspend fun fetchYandexLyrics(trackId: String, format: String): FfiLyrics? {
        if (!hasToken() || trackId.isBlank()) return null
        val cleanId = trackId.substringBefore(':')
        val ts = System.currentTimeMillis() / 1000L
        val sign = lyricsSign(cleanId, ts)
        val v = getApi(
            "/tracks/$cleanId/lyrics",
            listOf("format" to format, "timeStamp" to ts.toString(), "sign" to sign),
        ).obj() ?: return null
        val url = v.str("downloadUrl")?.let(::ensureHttps) ?: return null
        if (!isTrustedYandexHost(url)) return null
        val raw = fetchText(url)
        val writers = v["writers"].arr().mapNotNull { it.strVal()?.trim()?.takeIf { s -> s.isNotEmpty() } }
        val provider = v["major"].obj()?.let { m -> m.str("prettyName") ?: m.str("name") }?.trim()?.takeIf { it.isNotEmpty() }
        val parsed = LyricsParser.parseLrc(raw, FfiLyricsSource.YANDEX, writers = writers, provider = provider)
        return parsed.takeIf { it.lines.isNotEmpty() || it.instrumental }
    }

    private suspend fun fetchLrclibLyrics(track: FfiTrack): FfiLyrics? = withContext(Dispatchers.IO) {
        val title = track.title.trim()
        val artist = track.primaryArtist().trim()
        if (title.isEmpty()) return@withContext null
        val urlBuilder = "https://lrclib.net/api/get".toHttpUrl().newBuilder()
            .addQueryParameter("track_name", title)
        if (artist.isNotEmpty()) urlBuilder.addQueryParameter("artist_name", artist)
        track.albumTitle?.takeIf { it.isNotBlank() }?.let { urlBuilder.addQueryParameter("album_name", it) }
        val secs = track.durationMs.toLong() / 1000L
        if (secs > 0L) urlBuilder.addQueryParameter("duration", secs.toString())

        val req = Request.Builder().url(urlBuilder.build()).header("User-Agent", APP_UA).get().build()
        http.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) return@use null
            val o = json.parseToJsonElement(resp.body?.string().orEmpty()).obj() ?: return@use null
            if (o.bool("instrumental")) {
                return@use FfiLyrics(instrumental = true, source = FfiLyricsSource.LRCLIB, provider = "LRCLIB")
            }
            val synced = o.str("syncedLyrics")?.takeIf { it.isNotBlank() }
            if (synced != null) {
                return@use LyricsParser.parseLrc(synced, FfiLyricsSource.LRCLIB, provider = "LRCLIB")
            }
            val plain = o.str("plainLyrics")?.takeIf { it.isNotBlank() }
            if (plain != null) {
                return@use LyricsParser.parseLrc(plain, FfiLyricsSource.LRCLIB, provider = "LRCLIB")
            }
            null
        }
    }

    suspend fun checkGithubUpdate(currentVersion: String): FfiUpdateInfo? = withContext(Dispatchers.IO) {
        val req = Request.Builder()
            .url("https://api.github.com/repos/OrphyType/glint/releases/latest")
            .header("User-Agent", APP_UA)
            .header("Accept", "application/vnd.github+json")
            .get()
            .build()
        http.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code}")
            val obj = json.parseToJsonElement(resp.body?.string().orEmpty()).obj() ?: return@use null
            val tag = obj.str("tag_name")?.removePrefix("v")?.trim().orEmpty()
            if (tag.isEmpty() || !isNewerVersion(tag, currentVersion)) return@use null
            val assets = obj["assets"].arr().mapNotNull { it.obj() }
            val apk = assets.firstOrNull { a ->
                val n = a.str("name").orEmpty().lowercase()
                n.contains("native") && n.endsWith(".apk")
            } ?: return@use null
            val dlUrl = apk.str("browser_download_url") ?: return@use null
            val sha256 = apk.str("digest")?.removePrefix("sha256:")?.trim()?.lowercase().orEmpty()
            FfiUpdateInfo(
                version = tag,
                notes = obj.str("body").orEmpty(),
                assetName = apk.str("name").orEmpty(),
                apkUrl = dlUrl,
                sha256 = sha256,
                sizeBytes = apk.long("size").coerceAtLeast(0L).toULong(),
            )
        }
    }

    fun isUpdateApkReady(info: FfiUpdateInfo, destDir: File): File? {
        val dest = File(destDir, info.assetName.ifBlank { "glint-${info.version}.apk" })
        if (!dest.isFile) return null
        val expectedSize = info.sizeBytes.toLong()
        if (expectedSize > 0L && dest.length() != expectedSize) return null
        if (info.sha256.length == 64) {
            val digest = java.security.MessageDigest.getInstance("SHA-256")
            dest.inputStream().use { input ->
                val buf = ByteArray(64 * 1024)
                while (true) {
                    val n = input.read(buf)
                    if (n <= 0) break
                    digest.update(buf, 0, n)
                }
            }
            val hex = digest.digest().joinToString("") { "%02x".format(it) }
            if (hex != info.sha256) return null
        }
        return dest
    }

    suspend fun downloadUpdateApk(
        info: FfiUpdateInfo,
        destDir: File,
        onProgress: (done: Long, total: Long) -> Unit = { _, _ -> },
    ): File = withContext(Dispatchers.IO) {
        destDir.mkdirs()
        isUpdateApkReady(info, destDir)?.let { existing ->
            val len = existing.length()
            onProgress(len, len)
            return@withContext existing
        }
        val dest = File(destDir, info.assetName.ifBlank { "glint-${info.version}.apk" })
        destDir.listFiles()?.forEach { f ->
            if (f != dest && (f.name.endsWith(".apk", ignoreCase = true) || f.name.endsWith(".part", ignoreCase = true))) {
                runCatching { f.delete() }
            }
        }
        val part = File(destDir, "${dest.name}.part")
        val req = Request.Builder().url(info.apkUrl).header("User-Agent", APP_UA).get().build()
        try {
            http.newCall(req).execute().use { resp ->
                if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code}")
                val body = resp.body ?: throw IllegalStateException("Empty APK stream")
                val total = body.contentLength().takeIf { it > 0L } ?: info.sizeBytes.toLong()
                val digest = if (info.sha256.length == 64) java.security.MessageDigest.getInstance("SHA-256") else null
                var done = 0L
                var lastReport = 0L
                body.byteStream().use { input ->
                    FileOutputStream(part).use { out ->
                        val buf = ByteArray(64 * 1024)
                        while (true) {
                            val read = input.read(buf)
                            if (read <= 0) break
                            out.write(buf, 0, read)
                            digest?.update(buf, 0, read)
                            done += read
                            val now = System.currentTimeMillis()
                            if (now - lastReport >= 120L || (total > 0L && done >= total)) {
                                lastReport = now
                                onProgress(done, total)
                            }
                        }
                        out.flush()
                    }
                }
                if (digest != null) {
                    val hex = digest.digest().joinToString("") { "%02x".format(it) }
                    if (hex != info.sha256) {
                        throw IllegalStateException("Checksum mismatch")
                    }
                }
            }
            if (dest.exists()) dest.delete()
            if (!part.renameTo(dest)) {
                part.copyTo(dest, overwrite = true)
                part.delete()
            }
            dest
        } catch (e: Throwable) {
            runCatching { part.delete() }
            throw e
        }
    }

    private fun extractLandingEntities(v: JsonObject): List<JsonObject> {
        val out = mutableListOf<JsonObject>()
        for (block in v["blocks"].arr()) {
            for (entity in block.obj()?.get("entities").arr()) {
                val data = entity.obj()?.get("data").obj() ?: continue
                val inner = data["data"].obj() ?: data
                out.add(inner)
            }
        }
        return out
    }

    private fun unwrapNewestFirst(arr: JsonArray, field: String): List<JsonObject> {
        val list = arr.mapNotNull { el ->
            val o = el.obj() ?: return@mapNotNull null
            val inner = o[field].obj() ?: o
            inner to o.str("timestamp").orEmpty()
        }
        return if (list.any { it.second.isNotEmpty() }) {
            list.sortedByDescending { it.second }.map { it.first }
        } else {
            list.map { it.first }
        }
    }

    private fun parseTrack(o: JsonObject): FfiTrack? {
        val id = o["id"]?.idStr()?.takeIf { it.isNotBlank() } ?: return null
        val realId = o["realId"]?.idStr()?.takeIf { it.isNotBlank() }
        val title = o.str("title").orEmpty()
        val version = o.str("version")?.takeIf { it.isNotBlank() }
        val fullTitle = if (version != null && !title.contains(version, ignoreCase = true)) "$title ($version)" else title

        val alignedArtists = o["artists"].arr().mapNotNull { it.obj() }.mapNotNull { a ->
            val name = a.str("name")?.takeIf { s -> s.isNotBlank() } ?: return@mapNotNull null
            val artistId = a["id"]?.idStr()?.takeIf { s -> s.isNotBlank() }.orEmpty()
            val uri = a["cover"].obj()?.str("uri") ?: a.str("ogImage")
            val artistCover = uri?.takeIf { s -> s.isNotBlank() }?.let { coverUrl(it, 100u) }
            Triple(artistId, name, artistCover)
        }
        val artistIds = alignedArtists.map { it.first }
        val artistNames = alignedArtists.map { it.second }
        val artistCovers = alignedArtists.map { it.third }
        val artistsLine = artistNames.joinToString(", ")

        val firstAlbum = o["albums"].arr().firstOrNull()?.obj()
        val albumId = firstAlbum?.get("id")?.idStr()?.takeIf { it.isNotBlank() }
        val albumTitle = firstAlbum?.str("title")?.takeIf { it.isNotBlank() }
        val covTpl = o.str("coverUri") ?: o.str("ogImage") ?: firstAlbum?.str("coverUri") ?: firstAlbum?.str("ogImage")
        val durMs = o.long("durationMs").coerceAtLeast(0L).toULong()
        val available = o["available"]?.jsonPrimitive?.booleanOrNull ?: true
        val contentWarning = o.str("contentWarning").orEmpty()
        val disclaimers = o["disclaimers"].arr().mapNotNull { it.strVal() }
        val explicit = contentWarning.equals("explicit", ignoreCase = true) || disclaimers.any { it.equals("explicit", ignoreCase = true) }

        val lyricsInfo = o["lyricsInfo"].obj()
        val hasSynced = lyricsInfo?.bool("hasAvailableSyncLyrics") ?: false
        val hasText = lyricsInfo?.bool("hasAvailableTextLyrics") ?: false
        val genre = o["albums"].arr().firstNotNullOfOrNull { it.obj()?.str("genre")?.trim()?.takeIf { g -> g.isNotEmpty() } }
        val params = o["trackParameters"].obj()
        val bpm = params?.get("bpm")?.jsonPrimitive?.floatOrNull
        val energy = params?.get("energy")?.jsonPrimitive?.floatOrNull
        val hue = params?.get("hue")?.jsonPrimitive?.floatOrNull

        val r128Gain = o["r128"].obj()?.double("i")?.let { lufs ->
            val deltaDb = (-14.0 - lufs).coerceIn(-12.0, 6.0)
            10.0.pow(deltaDb / 20.0).toFloat().coerceIn(0.25f, 1.5f)
        } ?: 1f

        return FfiTrack(
            id = id,
            realId = realId,
            title = title,
            version = version,
            fullTitle = fullTitle,
            artistsLine = artistsLine,
            artistIds = artistIds,
            artistNames = artistNames,
            artistCovers = artistCovers,
            albumId = albumId,
            albumTitle = albumTitle,
            coverTemplate = covTpl?.takeIf { it.isNotBlank() },
            coverUrl = covTpl?.takeIf { it.isNotBlank() }?.let { coverUrl(it, 400u) },
            durationMs = durMs,
            available = available,
            explicit = explicit,
            hasSyncedLyrics = hasSynced,
            hasTextLyrics = hasText,
            r128GainLinear = r128Gain,
            genre = genre,
            bpm = bpm,
            energy = energy,
            hue = hue,
        )
    }

    private fun parseArtist(o: JsonObject): FfiArtist? {
        val id = o["id"]?.idStr()?.takeIf { it.isNotBlank() } ?: return null
        val name = o.str("name").orEmpty()
        val covTpl = o["cover"].obj()?.str("uri") ?: o.str("ogImage")
        val genres = o["genres"].arr().mapNotNull { it.strVal() }
        val stats = o["stats"].obj()
        val listeners = stats?.long("lastMonthListeners")?.takeIf { it > 0L }?.toULong()
        val delta = stats?.long("lastMonthListenersDelta")
        val descObj = o["description"].obj()
        val links = o["links"].arr().mapNotNull { el ->
            val l = el.obj() ?: return@mapNotNull null
            val href = l.str("href")?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
            val kind = l.str("type").orEmpty()
            FfiArtistLink(
                title = l.str("title") ?: kind,
                href = href,
                kind = kind,
                socialNetwork = l.str("socialNetwork"),
                isDonation = kind.contains("donat", ignoreCase = true) || href.contains("tips", ignoreCase = true),
            )
        }
        return FfiArtist(
            id = id,
            name = name,
            coverTemplate = covTpl?.takeIf { it.isNotBlank() },
            coverUrl = covTpl?.takeIf { it.isNotBlank() }?.let { coverUrl(it, 400u) },
            genres = genres,
            listeners = listeners,
            listenersDelta = delta,
            description = descObj?.str("text")?.takeIf { it.isNotBlank() },
            descriptionUri = descObj?.str("uri")?.takeIf { it.isNotBlank() },
            links = links,
        )
    }

    private fun parseAlbum(o: JsonObject): FfiAlbum? {
        val id = o["id"]?.idStr()?.takeIf { it.isNotBlank() } ?: return null
        val title = o.str("title").orEmpty()
        val version = o.str("version")?.takeIf { it.isNotBlank() }
        val year = o.long("year").takeIf { it > 0L }?.toInt()
        val releaseDate = o.str("releaseDate")?.takeIf { it.isNotBlank() }
        val covTpl = o.str("coverUri") ?: o.str("ogImage") ?: o["cover"].obj()?.str("uri")
        val artists = o["artists"].arr().mapNotNull { it.obj()?.let(::parseArtist) }
        val artistsLine = artists.filter { it.name.isNotBlank() }.joinToString(", ") { it.name }

        val tracks = mutableListOf<FfiTrack>()
        for (vol in o["volumes"].arr()) {
            for (trEl in vol.arr()) {
                trEl.obj()?.let(::parseTrack)?.let { tracks.add(it) }
            }
        }
        val labels = o["labels"].arr().mapNotNull { el ->
            el.obj()?.str("name") ?: el.strVal()
        }.filter { it.isNotBlank() }

        val contentWarning = o.str("contentWarning").orEmpty()
        val explicit = contentWarning.equals("explicit", ignoreCase = true) ||
            o["disclaimers"].arr().any { it.strVal().equals("explicit", ignoreCase = true) }
        val available = o["available"]?.jsonPrimitive?.booleanOrNull ?: true
        val alreadyReleased = isDateInPast(releaseDate)

        return FfiAlbum(
            id = id,
            title = title,
            version = version,
            year = year,
            releaseDate = releaseDate,
            coverTemplate = covTpl?.takeIf { it.isNotBlank() },
            coverUrl = covTpl?.takeIf { it.isNotBlank() }?.let { coverUrl(it, 400u) },
            genre = o.str("genre")?.takeIf { it.isNotBlank() },
            trackCount = o.long("trackCount").takeIf { it > 0L }?.toUInt(),
            kind = o.str("type")?.takeIf { it.isNotBlank() },
            artistsLine = artistsLine,
            artists = artists,
            tracks = tracks,
            labels = labels,
            likesCount = o.long("likesCount").takeIf { it > 0L }?.toULong(),
            explicit = explicit,
            available = available,
            upcoming = !available && !alreadyReleased && releaseDate != null,
            alreadyReleased = alreadyReleased,
        )
    }

    private fun parsePlaylist(o: JsonObject): FfiPlaylist? {
        val owner = o["owner"].obj()
        val uid = o.long("uid").takeIf { it != 0L } ?: owner?.long("uid") ?: 0L
        val kind = o.long("kind")
        val title = o.str("title").orEmpty()
        if (title.isBlank() && kind == 0L) return null
        val covObj = o["cover"].obj()
        val covTpl = covObj?.str("uri")
            ?: covObj?.get("itemsUri")?.arr()?.firstOrNull()?.strVal()
            ?: o.str("ogImage")
        val ownerName = owner?.str("name")?.takeIf { it.isNotBlank() }
            ?: owner?.str("login")?.takeIf { it.isNotBlank() }
        val tracks = o["tracks"].arr().mapNotNull { el ->
            val item = el.obj() ?: return@mapNotNull null
            (item["track"].obj() ?: item).let(::parseTrack)
        }
        return FfiPlaylist(
            uid = uid,
            kind = kind,
            key = "$uid:$kind",
            title = title,
            description = o.str("description")?.takeIf { it.isNotBlank() },
            trackCount = o.long("trackCount").takeIf { it > 0L }?.toUInt(),
            durationMs = o.long("durationMs").takeIf { it > 0L }?.toULong(),
            coverTemplate = covTpl?.takeIf { it.isNotBlank() },
            coverUrl = covTpl?.takeIf { it.isNotBlank() }?.let { coverUrl(it, 400u) },
            customCover = covObj?.bool("custom") ?: false,
            ownerName = ownerName,
            tracks = tracks,
            generatedType = o.str("generatedPlaylistType")?.takeIf { it.isNotBlank() },
            revision = o.long("revision").coerceAtLeast(1L),
            visibility = o.str("visibility"),
        )
    }

    private fun md5Hex(input: String): String {
        val bytes = MessageDigest.getInstance("MD5").digest(input.toByteArray(Charsets.UTF_8))
        return bytes.joinToString("") { "%02x".format(it) }
    }

    private fun hmacSha256(key: ByteArray, msg: String): ByteArray {
        val mac = Mac.getInstance("HmacSHA256")
        mac.init(SecretKeySpec(key, "HmacSHA256"))
        return mac.doFinal(msg.toByteArray(Charsets.UTF_8))
    }

    private fun lyricsSign(trackId: String, unixTs: Long): String {
        val raw = hmacSha256(SIGN_KEY, "$trackId$unixTs")
        return Base64.encodeToString(raw, Base64.NO_WRAP)
    }

    private fun fileInfoSign(ts: Long, trackId: String, quality: String, codecs: List<String>, transport: String): String {
        val msg = "$ts$trackId$quality${codecs.joinToString("")}$transport"
        val b64 = Base64.encodeToString(hmacSha256(SIGN_KEY, msg), Base64.NO_WRAP)
        return if (b64.isNotEmpty()) b64.dropLast(1) else b64
    }

    private fun xmlTag(xml: String, name: String): String? {
        val open = "<$name>"
        val close = "</$name>"
        val start = xml.indexOf(open).takeIf { it >= 0 }?.plus(open.length) ?: return null
        val end = xml.indexOf(close, start).takeIf { it >= 0 } ?: return null
        return xml.substring(start, end).trim()
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .takeIf { it.isNotEmpty() }
    }

    private fun normalizeCodecLabel(raw: String): String {
        val c = raw.lowercase()
        return when {
            c.contains("flac") -> "FLAC"
            c.contains("aac") || c.contains("mp4") || c.contains("m4a") -> "AAC"
            c.contains("mp3") -> "MP3"
            else -> raw.uppercase().ifBlank { "MP3" }
        }
    }

    private fun ensureHttps(url: String): String = when {
        url.startsWith("https://") -> url
        url.startsWith("http://") -> "https://${url.removePrefix("http://")}"
        url.startsWith("//") -> "https:$url"
        else -> "https://$url"
    }

    private fun parseHexRgb(hex: String): FfiRgb? {
        val c = hex.trim().removePrefix("#")
        if (c.length != 6) return null
        val r = c.substring(0, 2).toIntOrNull(16) ?: return null
        val g = c.substring(2, 4).toIntOrNull(16) ?: return null
        val b = c.substring(4, 6).toIntOrNull(16) ?: return null
        return FfiRgb(r / 255f, g / 255f, b / 255f)
    }

    private fun isDateInPast(iso: String?): Boolean {
        if (iso.isNullOrBlank()) return false
        val day = iso.take(10)
        return runCatching {
            val fmt = SimpleDateFormat("yyyy-MM-dd", Locale.US).apply { timeZone = TimeZone.getTimeZone("UTC") }
            val parsed = fmt.parse(day) ?: return@runCatching false
            parsed.time <= System.currentTimeMillis()
        }.getOrDefault(false)
    }

    private fun isNewerVersion(remote: String, local: String): Boolean {
        val r = remote.substringBefore('-').split('.').map { it.toIntOrNull() ?: 0 }
        val l = local.substringBefore('-').split('.').map { it.toIntOrNull() ?: 0 }
        for (i in 0 until 3) {
            val rv = r.getOrElse(i) { 0 }
            val lv = l.getOrElse(i) { 0 }
            if (rv != lv) return rv > lv
        }
        return false
    }

    private fun iso8601Now(): String {
        val fmt = SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss.SSS'Z'", Locale.US)
        fmt.timeZone = TimeZone.getTimeZone("UTC")
        return fmt.format(Date())
    }

    private companion object {
        const val API = "https://api.music.yandex.net"
        const val CLIENT_ID = "YandexMusicDesktopAppWindows/5.29.1"
        const val FILE_INFO_CLIENT = "YandexMusicDesktopAppWindows/5.126.1"
        const val MOBILE_CLIENT = "YandexMusicAndroid/24023621"
        const val DESKTOP_DEVICE = "manufacturer=; model=; uuid=7f2c9a10-4b8d-4e3a-9c5f-1a2b3c4d5e6f; os=win32; os_version=; device_id=7f2c9a104b8d4e3a9c5f1a2b3c4d5e6f; clid=0"
        const val APP_UA = "Glint/0.19.2 (Android)"
        val SIGN_KEY = "p93jhgh689SBReK6ghtw62".toByteArray(Charsets.UTF_8)
        val STREAM_SALTS = listOf("XDXFnebAaaWaytaSession", "XGRlBW9FXlekgbPrRHuSiA")
        val CODECS_BEST = listOf("flac", "flac-mp4", "aac-mp4", "he-aac-mp4", "aac", "he-aac", "mp3")
        val CODECS_LOSSY = listOf("aac-mp4", "he-aac-mp4", "aac", "he-aac", "mp3")
        val JSON_MEDIA = "application/json; charset=utf-8".toMediaType()
    }
}

private fun JsonElement?.obj(): JsonObject? = this as? JsonObject
private fun JsonElement?.arr(): JsonArray = this as? JsonArray ?: JsonArray(emptyList())
private fun JsonElement?.strVal(): String? = (this as? JsonPrimitive)?.takeIf { it !is JsonNull }?.content
private fun JsonElement?.idStr(): String? = (this as? JsonPrimitive)?.takeIf { it !is JsonNull }?.content
private fun JsonObject.str(key: String): String? = this[key].strVal()
private fun JsonObject.bool(key: String): Boolean = (this[key] as? JsonPrimitive)?.booleanOrNull ?: false
private fun JsonObject.long(key: String): Long = (this[key] as? JsonPrimitive)?.let { it.longOrNull ?: it.content.toLongOrNull() } ?: 0L
private fun JsonObject.double(key: String): Double? = (this[key] as? JsonPrimitive)?.doubleOrNull
