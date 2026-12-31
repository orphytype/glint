package io.github.orphytype.glint.core

import android.content.Context
import android.graphics.Bitmap
import android.media.audiofx.Equalizer
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.Uri
import android.util.LruCache
import androidx.annotation.OptIn
import androidx.compose.ui.graphics.Color
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.datasource.okhttp.OkHttpDataSource
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import coil3.ImageLoader
import coil3.request.ImageRequest
import coil3.request.allowHardware
import coil3.toBitmap
import io.github.orphytype.glint.BuildConfig
import io.github.orphytype.glint.data.DownloadedTrackMeta
import io.github.orphytype.glint.data.LocalStorage
import io.github.orphytype.glint.data.SavedPlaybackSnapshot
import io.github.orphytype.glint.data.YandexAesDataSource
import io.github.orphytype.glint.data.YandexMusicApi
import io.github.orphytype.glint.model.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.util.concurrent.ConcurrentHashMap
import kotlin.math.abs
import kotlin.math.pow
import kotlin.math.sin

sealed interface SessionState {
    data object Checking : SessionState
    data class LoggedOut(val error: String? = null) : SessionState
    data class LoggedIn(val account: FfiAccount) : SessionState
}

sealed interface AppUpdateState {
    data object Idle : AppUpdateState
    data object Checking : AppUpdateState
    data object UpToDate : AppUpdateState
    data class Available(val info: FfiUpdateInfo) : AppUpdateState
    data class Downloading(val info: FfiUpdateInfo, val doneBytes: Long, val totalBytes: Long) : AppUpdateState
    data class Ready(val info: FfiUpdateInfo, val apkPath: String) : AppUpdateState
    data class NeedsPermission(val info: FfiUpdateInfo, val apkPath: String) : AppUpdateState
    data class Installing(val info: FfiUpdateInfo, val apkPath: String) : AppUpdateState
    data class Failed(val message: String, val info: FfiUpdateInfo? = null, val apkPath: String? = null) : AppUpdateState
}

data class CoverPalette(
    val deep: Color,
    val mid: Color,
    val hi: Color,
    val accent: Color,
) {
    companion object {
        val Default = fromFfi(PaletteExtractor.fromHue(250f))

        fun fromFfi(p: FfiPalette): CoverPalette {
            fun toColor(i: Int): Color {
                val c = p.colors.getOrNull(i) ?: p.accent
                return Color(c.r.coerceIn(0f, 1f), c.g.coerceIn(0f, 1f), c.b.coerceIn(0f, 1f), 1f)
            }
            return CoverPalette(
                deep = toColor(0),
                mid = toColor(2),
                hi = toColor(4),
                accent = Color(p.accent.r.coerceIn(0f, 1f), p.accent.g.coerceIn(0f, 1f), p.accent.b.coerceIn(0f, 1f), 1f),
            )
        }
    }
}

enum class ToastKind {
    INFO,
    SUCCESS,
    DISLIKE,
    ERROR,
}

data class ToastMessage(
    val text: String,
    val isError: Boolean = false,
    val kind: ToastKind = if (isError) ToastKind.ERROR else ToastKind.INFO,
    val undoLabel: String? = null,
    val onUndo: (() -> Unit)? = null,
    val onTap: (() -> Unit)? = null,
    val id: Long = System.nanoTime(),
)

@OptIn(UnstableApi::class)
class GlintController(
    private val context: Context,
    val imageLoader: ImageLoader,
) {
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    val api = YandexMusicApi()
    val storage = LocalStorage(context)

    private val streamAesKeys = ConcurrentHashMap<String, ByteArray>()

    val exoPlayer: ExoPlayer = run {
        val okHttpFactory = OkHttpDataSource.Factory(api.http)
            .setUserAgent("YandexMusicDesktopAppWindows/5.29.1")
        val aesFactory = YandexAesDataSource.Factory(okHttpFactory) { uri ->
            streamAesKeys[uri.toString()]
        }
        val dataSourceFactory = DefaultDataSource.Factory(context, aesFactory)
        val audioAttrs = AudioAttributes.Builder()
            .setUsage(C.USAGE_MEDIA)
            .setContentType(C.AUDIO_CONTENT_TYPE_MUSIC)
            .build()
        ExoPlayer.Builder(context)
            .setMediaSourceFactory(DefaultMediaSourceFactory(dataSourceFactory))
            .setAudioAttributes(audioAttrs,  true)
            .setHandleAudioBecomingNoisy(true)
            .setWakeMode(C.WAKE_MODE_NETWORK)
            .build()
    }

    private var hardwareEq: Equalizer? = null
    private var hardwareEqSessionId: Int = C.AUDIO_SESSION_ID_UNSET

    private val _isOnline = MutableStateFlow(true)
    val isOnline: StateFlow<Boolean> = _isOnline.asStateFlow()

    private val _session = MutableStateFlow<SessionState>(SessionState.Checking)
    val session: StateFlow<SessionState> = _session.asStateFlow()

    private val _settings = MutableStateFlow(GlintSettings())
    val settings: StateFlow<GlintSettings> = _settings.asStateFlow()

    private val _playback = MutableStateFlow(FfiPlaybackState())
    val playback: StateFlow<FfiPlaybackState> = _playback.asStateFlow()

    private val _positionMs = MutableStateFlow(0L)
    val positionMs: StateFlow<Long> = _positionMs.asStateFlow()

    private val _queue = MutableStateFlow<List<FfiTrack>>(emptyList())
    val queue: StateFlow<List<FfiTrack>> = _queue.asStateFlow()

    private val _waveform = MutableStateFlow<List<Float>>(emptyList())
    val waveform: StateFlow<List<Float>> = _waveform.asStateFlow()

    private val _likedTracks = MutableStateFlow<Set<String>>(emptySet())
    val likedTracks: StateFlow<Set<String>> = _likedTracks.asStateFlow()

    private val _dislikedTracks = MutableStateFlow<Set<String>>(emptySet())
    val dislikedTracks: StateFlow<Set<String>> = _dislikedTracks.asStateFlow()

    private val _dislikedArtists = MutableStateFlow<Set<String>>(emptySet())
    val dislikedArtists: StateFlow<Set<String>> = _dislikedArtists.asStateFlow()

    private val _likedItems = MutableStateFlow<Set<String>>(emptySet())
    val likedItems: StateFlow<Set<String>> = _likedItems.asStateFlow()

    private val _downloads = MutableStateFlow<Map<String, FfiDownloadItem>>(emptyMap())
    val downloads: StateFlow<Map<String, FfiDownloadItem>> = _downloads.asStateFlow()

    private val _queuedDownloadTracks = MutableStateFlow<Map<String, FfiTrack>>(emptyMap())
    val queuedDownloadTracks: StateFlow<Map<String, FfiTrack>> = _queuedDownloadTracks.asStateFlow()

    private val _downloadProgressTotal = MutableStateFlow(0)
    val downloadProgressTotal: StateFlow<Int> = _downloadProgressTotal.asStateFlow()

    private val _downloadProgressDone = MutableStateFlow(0)
    val downloadProgressDone: StateFlow<Int> = _downloadProgressDone.asStateFlow()

    private val _activeDownloadsCount = MutableStateFlow(0)
    val activeDownloadsCount: StateFlow<Int> = _activeDownloadsCount.asStateFlow()

    private val _pendingDownloadPrompt = MutableStateFlow<List<FfiTrack>?>(null)
    val pendingDownloadPrompt: StateFlow<List<FfiTrack>?> = _pendingDownloadPrompt.asStateFlow()

    private val _homeShelves = MutableStateFlow<List<FfiShelf>>(emptyList())
    val homeShelves: StateFlow<List<FfiShelf>> = _homeShelves.asStateFlow()

    private val _homeLoading = MutableStateFlow(false)
    val homeLoading: StateFlow<Boolean> = _homeLoading.asStateFlow()

    private val _wheelItems = MutableStateFlow<List<FfiWheelItem>>(emptyList())
    val wheelItems: StateFlow<List<FfiWheelItem>> = _wheelItems.asStateFlow()

    private val _libraryLoaded = MutableStateFlow(false)
    val libraryLoaded: StateFlow<Boolean> = _libraryLoaded.asStateFlow()

    private val _libraryLoading = MutableStateFlow(false)
    val libraryLoading: StateFlow<Boolean> = _libraryLoading.asStateFlow()

    private val _likedTracksList = MutableStateFlow<List<FfiTrack>>(emptyList())
    val likedTracksList: StateFlow<List<FfiTrack>> = _likedTracksList.asStateFlow()

    private val _likedCoverUrl = MutableStateFlow<String?>(null)
    val likedCoverUrl: StateFlow<String?> = _likedCoverUrl.asStateFlow()

    private val _topArtistsList = MutableStateFlow<List<FfiTopArtist>>(emptyList())
    val topArtistsList: StateFlow<List<FfiTopArtist>> = _topArtistsList.asStateFlow()

    private val _ownPlaylistsList = MutableStateFlow<List<FfiPlaylist>>(emptyList())
    val ownPlaylistsList: StateFlow<List<FfiPlaylist>> = _ownPlaylistsList.asStateFlow()

    private val _playlistTrackIds = MutableStateFlow<Map<Long, Set<String>>>(emptyMap())
    val playlistTrackIds: StateFlow<Map<Long, Set<String>>> = _playlistTrackIds.asStateFlow()

    private val _likedPlaylistsList = MutableStateFlow<List<FfiPlaylist>>(emptyList())
    val likedPlaylistsList: StateFlow<List<FfiPlaylist>> = _likedPlaylistsList.asStateFlow()

    private val _likedAlbumsList = MutableStateFlow<List<FfiAlbum>>(emptyList())
    val likedAlbumsList: StateFlow<List<FfiAlbum>> = _likedAlbumsList.asStateFlow()

    private val _likedArtistsList = MutableStateFlow<List<FfiArtist>>(emptyList())
    val likedArtistsList: StateFlow<List<FfiArtist>> = _likedArtistsList.asStateFlow()

    private val _presavesList = MutableStateFlow<List<FfiAlbum>>(emptyList())
    val presavesList: StateFlow<List<FfiAlbum>> = _presavesList.asStateFlow()

    private val _dislikedTracksList = MutableStateFlow<List<FfiTrack>>(emptyList())
    val dislikedTracksList: StateFlow<List<FfiTrack>> = _dislikedTracksList.asStateFlow()

    private val _dislikedArtistsList = MutableStateFlow<List<FfiArtist>>(emptyList())
    val dislikedArtistsList: StateFlow<List<FfiArtist>> = _dislikedArtistsList.asStateFlow()

    private val _currentLyrics = MutableStateFlow<Pair<String, FfiLyrics?>?>(null)
    val currentLyrics: StateFlow<Pair<String, FfiLyrics?>?> = _currentLyrics.asStateFlow()

    private val _lyricsLoading = MutableStateFlow(false)
    val lyricsLoading: StateFlow<Boolean> = _lyricsLoading.asStateFlow()

    private val _paletteMap = MutableStateFlow<Map<String, CoverPalette>>(emptyMap())
    val paletteMap: StateFlow<Map<String, CoverPalette>> = _paletteMap.asStateFlow()

    private val _toasts = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 8)
    val toasts: SharedFlow<ToastMessage> = _toasts.asSharedFlow()

    private val _openSettingsToUpdates = MutableStateFlow(false)
    val openSettingsToUpdates: StateFlow<Boolean> = _openSettingsToUpdates.asStateFlow()

    fun requestOpenSettingsUpdates() {
        _openSettingsToUpdates.value = true
    }

    fun consumeOpenSettingsUpdates() {
        _openSettingsToUpdates.value = false
    }

    private val _pendingDeepLink = MutableStateFlow<String?>(null)
    val pendingDeepLink: StateFlow<String?> = _pendingDeepLink.asStateFlow()

    private val _updateInfo = MutableStateFlow<FfiUpdateInfo?>(null)
    val updateInfo: StateFlow<FfiUpdateInfo?> = _updateInfo.asStateFlow()

    private val _updateState = MutableStateFlow<AppUpdateState>(AppUpdateState.Idle)
    val updateState: StateFlow<AppUpdateState> = _updateState.asStateFlow()

    private var updateJob: Job? = null
    private var toastedUpdateVersion: String? = null

    private val paletteCache = LruCache<String, CoverPalette>(64)

    val allWavePresets: List<FfiWavePreset> by lazy { wavePresets() }
    val allEqBands: List<Float> by lazy { eqBandHz() }
    val allEqPresets: List<FfiEqPreset> by lazy { eqPresets() }

    private var accountUid: Long? = null
    private var originalQueue: List<FfiTrack> = emptyList()
    private var currentQueue: MutableList<FfiTrack> = mutableListOf()
    private var currentIndex: Int? = null
    private var shuffleEnabled: Boolean = false
    private var repeatMode: FfiRepeat = FfiRepeat.OFF
    private var volumeLevel: Float = 0.8f
    private var qualityPref: FfiQuality = FfiQuality.BALANCED
    private var streamQuality: FfiStreamQuality? = null
    private var isWaveMode: Boolean = false
    private var wavePresetKey: String = ""
    private var waveExtraSeeds: List<String> = emptyList()
    private var waveSessionId: String? = null
    private var waveBatchId: String? = null
    private var waveFetching: Boolean = false
    private var waveGen: Long = 0L
    private var queueCleared: Boolean = false
    private var sourceTitle: String = ""
    private var loadGeneration: Long = 0L
    private var loadJob: Job? = null
    private var loadedMediaToken: Long = 0L
    private var isLoadingStream: Boolean = false
    private var wantPlaying: Boolean = false
    private var currentTrackStartedAtMs: Long = 0L
    private var currentTrackPlayedMs: Long = 0L

    private var downloadJob: Job? = null
    private val downloadQueueLock = Any()
    private var downloadWorkerRunning = false
    private val pendingDownloadTracks = ArrayDeque<Pair<FfiTrack, FfiQuality>>()

    init {
        val loaded = storage.loadSettings()
        val savedSettings = if (loaded.offlineMode) loaded.copy(offlineMode = false) else loaded
        _settings.value = savedSettings
        if (loaded.offlineMode) {
            scope.launch(Dispatchers.IO) { storage.saveSettings(savedSettings) }
        }
        shuffleEnabled = savedSettings.shuffle
        repeatMode = when (savedSettings.repeat.lowercase()) {
            "all" -> FfiRepeat.ALL
            "one" -> FfiRepeat.ONE
            else -> FfiRepeat.OFF
        }
        volumeLevel = savedSettings.volume.coerceIn(0f, 1f)
        qualityPref = when (savedSettings.quality.lowercase()) {
            "saver" -> FfiQuality.SAVER
            "best" -> FfiQuality.BEST
            else -> FfiQuality.BALANCED
        }
        api.setLessAi(savedSettings.lessAi)
        api.setLanguage(savedSettings.lang ?: "ru")
        SeasonalIconManager.setEnabled(context, savedSettings.seasonalIcon)

        _downloads.value = storage.downloadedTrackIds().associateWith { id ->
            FfiDownloadItem(trackId = id, status = FfiDownloadStatus.DONE, error = null)
        }

        storage.loadPlaybackSnapshot()?.let { snap ->
            if (snap.queue.isNotEmpty() && snap.index in snap.queue.indices) {
                originalQueue = snap.queue
                currentQueue = snap.queue.toMutableList()
                currentIndex = snap.index
                _positionMs.value = snap.posMs.coerceAtLeast(0L)
                isWaveMode = !snap.wave.isNullOrBlank()
                wavePresetKey = snap.wave.orEmpty()
                sourceTitle = snap.sourceTitle
                _queue.value = currentQueue.toList()
                publishPlaybackState()
            }
        }

        attachConnectivityMonitor()
        attachExoPlayerListener()
        startPositionTicker()
        restoreSession()
    }

    private fun checkNetworkOnline(cm: ConnectivityManager?): Boolean {
        if (cm == null) return true
        return runCatching {
            val net = cm.activeNetwork ?: return@runCatching false
            val caps = cm.getNetworkCapabilities(net) ?: return@runCatching false
            caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) &&
                caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED)
        }.getOrDefault(true)
    }

    private fun attachConnectivityMonitor() {
        val cm = context.getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager ?: return
        _isOnline.value = checkNetworkOnline(cm)
        runCatching {
            cm.registerDefaultNetworkCallback(object : ConnectivityManager.NetworkCallback() {
                override fun onAvailable(network: Network) {
                    onNetworkStateChanged(online = true)
                }

                override fun onCapabilitiesChanged(network: Network, networkCapabilities: NetworkCapabilities) {
                    val hasNet = networkCapabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) &&
                        networkCapabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED)
                    onNetworkStateChanged(online = hasNet)
                }

                override fun onLost(network: Network) {
                    onNetworkStateChanged(online = checkNetworkOnline(cm))
                }
            })
        }
    }

    private fun onNetworkStateChanged(online: Boolean) {
        val wasOnline = _isOnline.value
        _isOnline.value = online
        if (!wasOnline && online) {
            scope.launch {
                val sess = _session.value
                val isOfflinePlaceholder = sess is SessionState.LoggedIn && sess.account.uid == 0L
                if (isOfflinePlaceholder || (sess is SessionState.LoggedOut && sess.error != null)) {
                    restoreSession()
                } else if (sess is SessionState.LoggedIn) {
                    if (_homeShelves.value.isEmpty()) refreshHome()
                    refreshLibrary(force = true)
                }
            }
        }
    }

    private fun attachExoPlayerListener() {
        exoPlayer.addListener(object : Player.Listener {
            override fun onPlaybackStateChanged(state: Int) {
                when (state) {
                    Player.STATE_BUFFERING -> {
                        publishPlaybackState(buffering = true)
                    }
                    Player.STATE_READY -> {
                        isLoadingStream = false
                        val dur = exoPlayer.duration
                        if (dur > 0L) {
                            publishPlaybackState(buffering = false, overrideDurationMs = dur)
                        } else {
                            publishPlaybackState(buffering = false)
                        }
                        applyHardwareEq(_settings.value.eqEnabled, _settings.value.eqPreamp, _settings.value.eqGains)
                    }
                    Player.STATE_ENDED -> {
                        handleTrackEnded()
                    }
                    Player.STATE_IDLE -> {
                        publishPlaybackState()
                    }
                }
            }

            override fun onIsPlayingChanged(isPlaying: Boolean) {
                if (isPlaying) {
                    currentTrackStartedAtMs = System.currentTimeMillis()
                } else if (currentTrackStartedAtMs > 0L) {
                    currentTrackPlayedMs += (System.currentTimeMillis() - currentTrackStartedAtMs).coerceAtLeast(0L)
                    currentTrackStartedAtMs = 0L
                }
                publishPlaybackState()
            }

            override fun onPlayWhenReadyChanged(playWhenReady: Boolean, reason: Int) {
                wantPlaying = playWhenReady
                publishPlaybackState()
            }

            override fun onPlayerError(error: PlaybackException) {
                android.util.Log.e("GlintExo", "ExoPlayer error: ${error.errorCodeName}: ${error.message}", error)
                isLoadingStream = false
                wantPlaying = false
                publishPlaybackState()
                emitToast(error.localizedMessage ?: "Playback error", isError = true)
            }
        })
    }

    private fun startPositionTicker() {
        scope.launch {
            var tickCount = 0
            while (true) {
                delay(200)
                if (loadedMediaToken != 0L && exoPlayer.playbackState != Player.STATE_IDLE) {
                    val pos = exoPlayer.currentPosition.coerceAtLeast(0L)
                    if (pos != _positionMs.value) {
                        _positionMs.value = pos
                    }
                    val dur = exoPlayer.duration
                    if (dur > 0L && dur.toULong() != _playback.value.durationMs) {
                        publishPlaybackState(overrideDurationMs = dur)
                    }
                }
                tickCount++
                if (tickCount % 50 == 0 && currentIndex != null) {
                    persistSnapshotAsync()
                }
            }
        }
    }

    fun restoreSession() {
        scope.launch {
            _session.value = SessionState.Checking
            val savedToken = withContext(Dispatchers.IO) { storage.loadToken() }
            if (savedToken.isNullOrBlank()) {
                _session.value = SessionState.LoggedOut()
                return@launch
            }
            api.setToken(savedToken)
            try {
                val acc = api.fetchAccount()
                accountUid = acc.uid
                _session.value = SessionState.LoggedIn(acc)
                onLoggedIn()
            } catch (e: Throwable) {
                if (!_isOnline.value) {

                    _session.value = SessionState.LoggedIn(
                        FfiAccount(uid = 0L, login = "offline", displayName = "Glint", avatarUrl = null),
                    )
                } else {
                    _session.value = SessionState.LoggedOut(e.message)
                }
            }
        }
    }

    fun loginWithToken(raw: String) {
        scope.launch {
            _session.value = SessionState.Checking
            val extracted = api.extractToken(raw)
            if (extracted == null) {
                Haptics.heavy()
                _session.value = SessionState.LoggedOut("Invalid token")
                return@launch
            }
            api.setToken(extracted)
            try {
                val acc = api.fetchAccount()
                withContext(Dispatchers.IO) { storage.saveToken(extracted) }
                accountUid = acc.uid
                _session.value = SessionState.LoggedIn(acc)
                Haptics.success()
                onLoggedIn()
            } catch (e: Throwable) {
                api.setToken(null)
                Haptics.heavy()
                _session.value = SessionState.LoggedOut(e.message ?: "Auth failed")
            }
        }
    }

    fun logout() {
        scope.launch {
            stopPlayback()
            withContext(Dispatchers.IO) { storage.saveToken(null) }
            api.setToken(null)
            accountUid = null
            _homeShelves.value = emptyList()
            _wheelItems.value = emptyList()
            _libraryLoaded.value = false
            _likedTracksList.value = emptyList()
            _topArtistsList.value = emptyList()
            _ownPlaylistsList.value = emptyList()
            _playlistTrackIds.value = emptyMap()
            _likedPlaylistsList.value = emptyList()
            _likedAlbumsList.value = emptyList()
            _likedArtistsList.value = emptyList()
            _presavesList.value = emptyList()
            _dislikedTracksList.value = emptyList()
            _dislikedArtistsList.value = emptyList()
            _likedTracks.value = emptySet()
            _dislikedTracks.value = emptySet()
            _dislikedArtists.value = emptySet()
            _likedItems.value = emptySet()
            _currentLyrics.value = null
            _session.value = SessionState.LoggedOut()
        }
    }

    private fun onLoggedIn() {
        refreshHome()
        refreshLibrary(force = true)
        currentTrack()?.let { onActiveTrackChanged(it) }
        if (_settings.value.autoUpdate) {
            checkForUpdates()
        }
    }

    fun refreshHome() {
        scope.launch {
            _homeLoading.value = true
            try {
                val shelves = api.fetchHome()
                _homeShelves.value = shelves
                val seeds = if (isWaveMode && wavePresetKey.isNotBlank() && wavePresetKey != "onyourwave" && wavePresetKey != "user:onyourwave") {
                    waveExtraSeeds
                } else {
                    emptyList()
                }
                val wheel = runCatching { api.fetchWheel(seeds) }.getOrDefault(emptyList())
                if (wheel.isNotEmpty()) {
                    _wheelItems.value = wheel
                    syncWaveTitleFromWheel(wheel)
                }
            } catch (e: Throwable) {
                emitToast(e.message ?: "Network error", isError = true)
            } finally {
                _homeLoading.value = false
            }
        }
    }

    fun refreshWheel(seeds: List<String> = emptyList()) {
        scope.launch {
            val wheel = runCatching { api.fetchWheel(seeds) }.getOrDefault(emptyList())
            if (wheel.isNotEmpty()) {
                _wheelItems.value = wheel
                syncWaveTitleFromWheel(wheel)
            }
        }
    }

    sealed interface WaveSourceTarget {
        data class Artist(val id: String) : WaveSourceTarget
        data class Album(val id: String) : WaveSourceTarget
        data class Playlist(val uid: Long, val kind: Long) : WaveSourceTarget
        data object Library : WaveSourceTarget
    }

    fun waveSourceTarget(key: String): WaveSourceTarget? {
        val k = key.trim()
        if (k.isEmpty() || k == "onyourwave" || k == "user:onyourwave") return null
        if (k == "collection" || k == "user:collection") return WaveSourceTarget.Library
        if (k.startsWith("artist:")) {
            val id = k.removePrefix("artist:")
            if (id.isNotEmpty()) return WaveSourceTarget.Artist(id)
        }
        if (k.startsWith("artist-tracks:")) {
            val id = k.removePrefix("artist-tracks:")
            if (id.isNotEmpty()) return WaveSourceTarget.Artist(id)
        }
        if (k.startsWith("album:")) {
            val id = k.removePrefix("album:")
            if (id.isNotEmpty()) return WaveSourceTarget.Album(id)
        }
        if (k.startsWith("playlist:")) {
            val parts = k.removePrefix("playlist:").split(':')
            if (parts.size >= 2) {
                val uid = parts[0].toLongOrNull()
                val kind = parts[1].toLongOrNull()
                if (uid != null && kind != null && uid > 0L && kind > 0L) {
                    return WaveSourceTarget.Playlist(uid, kind)
                }
            }
        }
        if (k.startsWith("track:")) {
            val id = k.removePrefix("track:")
            if (id.isNotEmpty()) {
                val track = currentQueue.firstOrNull { it.id == id }
                    ?: _likedTracksList.value.firstOrNull { it.id == id }
                    ?: currentTrack()?.takeIf { it.id == id }
                val albumId = track?.albumId?.takeIf { it.isNotBlank() }
                if (albumId != null) return WaveSourceTarget.Album(albumId)
            }
        }
        return null
    }

    private fun builtInWaveLabel(key: String, isEn: Boolean): String? = when (key) {
        "", "onyourwave", "user:onyourwave", "diversity:default" -> if (isEn) "My Wave" else "Моя волна"
        "collection", "user:collection" -> if (isEn) "Wave by library" else "Волна по коллекции"
        "favorite", "diversity:favorite" -> if (isEn) "Favorites" else "Любимое"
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
        else -> null
    }

    private fun isDefaultWaveTitle(title: String): Boolean {
        val low = title.trim().lowercase()
        return low.isEmpty() || low == "my wave" || low == "on your wave" || low == "моя волна"
    }

    private fun syncWaveTitleForLang(isEn: Boolean) {
        if (!isWaveMode) return
        val nextTitle = when {
            wavePresetKey.isBlank() || wavePresetKey == "onyourwave" || wavePresetKey == "user:onyourwave" -> {
                if (isEn) "My Wave" else "Моя волна"
            }
            else -> builtInWaveLabel(wavePresetKey, isEn)
                ?: if (isDefaultWaveTitle(sourceTitle)) {
                    if (isEn) "My Wave" else "Моя волна"
                } else {
                    null
                }
        }
        if (nextTitle != null && nextTitle != sourceTitle) {
            sourceTitle = nextTitle
            publishPlaybackState()
        }
    }

    private fun syncWaveTitleFromWheel(items: List<FfiWheelItem>) {
        if (!isWaveMode || wavePresetKey.isBlank() || wavePresetKey == "onyourwave" || wavePresetKey == "user:onyourwave") return
        val matched = items.firstOrNull { it.key == wavePresetKey } ?: return
        if (matched.name.isNotBlank() && matched.name != sourceTitle) {
            sourceTitle = matched.name
            publishPlaybackState()
        }
    }

    fun refreshLibrary(force: Boolean = false) {
        val uid = accountUid ?: return
        if (!force && (_libraryLoaded.value || _libraryLoading.value)) return
        scope.launch {
            _libraryLoading.value = true
            try {
                coroutineScope {
                    val dLiked = async { runCatching { api.fetchLikedTracks(uid) }.getOrNull() }
                    val dLikedCover = async { runCatching { api.fetchLikedCover(uid) }.getOrNull() }
                    val dTop = async { runCatching { api.fetchTopArtists(12) }.getOrNull() }
                    val dOwnPl = async { runCatching { api.fetchUserPlaylists(uid) }.getOrNull() }
                    val dLikedPl = async { runCatching { api.fetchLikedPlaylists(uid) }.getOrNull() }
                    val dAlbums = async { runCatching { api.fetchLikedAlbums(uid) }.getOrNull() }
                    val dArtists = async { runCatching { api.fetchLikedArtists(uid) }.getOrNull() }
                    val dPresaves = async { runCatching { api.fetchPresaves(uid) }.getOrNull() }
                    val dDisT = async { runCatching { api.fetchDislikedTracks(uid) }.getOrNull() }
                    val dDisA = async { runCatching { api.fetchDislikedArtists(uid) }.getOrNull() }

                    dLiked.await()?.let { tracks ->
                        _likedTracksList.value = tracks
                        _likedTracks.value = tracks.mapTo(HashSet()) { it.id }
                        tracks.firstOrNull()?.coverUrl?.let { ensurePalette(it) }
                    }
                    dLikedCover.await()?.let { _likedCoverUrl.value = it }
                    dTop.await()?.let { _topArtistsList.value = it }
                    dOwnPl.await()?.let { _ownPlaylistsList.value = it }
                    val likedPl = dLikedPl.await()
                    if (likedPl != null) _likedPlaylistsList.value = likedPl
                    val likedAl = dAlbums.await()
                    if (likedAl != null) _likedAlbumsList.value = likedAl
                    val likedAr = dArtists.await()
                    if (likedAr != null) _likedArtistsList.value = likedAr
                    dPresaves.await()?.let { _presavesList.value = it }
                    dDisT.await()?.let { tracks ->
                        _dislikedTracksList.value = tracks
                        _dislikedTracks.value = tracks.mapTo(HashSet()) { it.id }
                    }
                    dDisA.await()?.let { artists ->
                        _dislikedArtistsList.value = artists
                        _dislikedArtists.value = artists.mapTo(HashSet()) { it.id }
                    }

                    val itemKeys = HashSet<String>()
                    likedAl?.forEach { itemKeys.add("album:${it.id}") }
                    likedAr?.forEach { itemKeys.add("artist:${it.id}") }
                    likedPl?.forEach { itemKeys.add("playlist:${it.key}") }
                    if (itemKeys.isNotEmpty()) _likedItems.value = itemKeys
                }
                _libraryLoaded.value = true
            } finally {
                _libraryLoading.value = false
            }
        }
    }

    fun prependCreatedPlaylist(pl: FfiPlaylist) {
        _ownPlaylistsList.update { list -> listOf(pl) + list.filterNot { it.key == pl.key } }
    }

    fun updateSettings(transform: (GlintSettings) -> GlintSettings) {
        val prev = _settings.value
        val next = transform(prev)
        val langChanged = !prev.lang.equals(next.lang, ignoreCase = true)
        _settings.value = next
        api.setLessAi(next.lessAi)
        api.setLanguage(next.lang)
        if (langChanged) {
            syncWaveTitleForLang(next.lang.equals("en", ignoreCase = true))
            if (_session.value is SessionState.LoggedIn) {
                val seeds = if (isWaveMode && wavePresetKey.isNotBlank() && wavePresetKey != "onyourwave" && wavePresetKey != "user:onyourwave") {
                    waveExtraSeeds
                } else {
                    emptyList()
                }
                refreshWheel(seeds)
            }
        }
        SeasonalIconManager.setEnabled(context, next.seasonalIcon)
        applyVolumeForTrack(currentTrack())
        applyHardwareEq(next.eqEnabled, next.eqPreamp, next.eqGains)
        scope.launch(Dispatchers.IO) {
            storage.saveSettings(next)
        }
    }

    fun setEq(enabled: Boolean, preamp: Float, gains: List<Float>) {
        val cleanGains = List(10) { i -> gains.getOrElse(i) { 0f }.coerceIn(-12f, 12f) }
        val cleanPreamp = preamp.coerceIn(-12f, 12f)
        updateSettings { it.copy(eqEnabled = enabled, eqPreamp = cleanPreamp, eqGains = cleanGains) }
    }

    private fun applyHardwareEq(enabled: Boolean, preampDb: Float, gainsDb: List<Float>) {
        val sessionId = exoPlayer.audioSessionId
        if (sessionId == C.AUDIO_SESSION_ID_UNSET || sessionId == 0) return
        runCatching {
            if (hardwareEq != null && hardwareEqSessionId != sessionId) {
                runCatching { hardwareEq?.release() }
                hardwareEq = null
            }
            val eq = hardwareEq ?: Equalizer(0, sessionId).also {
                hardwareEq = it
                hardwareEqSessionId = sessionId
            }
            eq.enabled = enabled
            if (!enabled) return
            val bandCount = eq.numberOfBands.toInt().coerceAtLeast(1)
            val range = eq.bandLevelRange
            if (range.size < 2) return
            val minMb = range[0].toInt()
            val maxMb = range[1].toInt()
            val refBands = allEqBands
            for (b in 0 until bandCount) {
                val centerHz = eq.getCenterFreq(b.toShort()) / 1000f
                val nearestIdx = refBands.indices.minByOrNull { abs(refBands[it] - centerHz) } ?: 0
                val gainDb = (gainsDb.getOrElse(nearestIdx) { 0f } + preampDb * 0.5f).coerceIn(-12f, 12f)
                val levelMb = (gainDb * 100f).toInt().coerceIn(minMb, maxMb).toShort()
                eq.setBandLevel(b.toShort(), levelMb)
            }
        }
    }

    fun ynisonPush() {
        emitToast(if (_settings.value.lang == "en") "Sync is active" else "Синхронизация обновлена")
    }

    fun emitToast(
        text: String,
        isError: Boolean = false,
        kind: ToastKind = if (isError) ToastKind.ERROR else ToastKind.INFO,
        undoLabel: String? = null,
        onUndo: (() -> Unit)? = null,
        onTap: (() -> Unit)? = null,
    ) {
        _toasts.tryEmit(ToastMessage(text, isError, kind, undoLabel, onUndo, onTap))
    }

    fun deliverDeepLink(url: String) {
        _pendingDeepLink.value = url
    }

    fun consumeDeepLink() {
        _pendingDeepLink.value = null
    }

    private fun onActiveTrackChanged(track: FfiTrack) {
        _waveform.value = emptyList()
        track.coverUrl?.let { ensurePalette(it) }
        val idx = currentIndex
        if (idx != null) {
            currentQueue.getOrNull(idx - 1)?.coverUrl?.let { ensurePalette(it) }
            currentQueue.getOrNull(idx + 1)?.coverUrl?.let { ensurePalette(it) }
        }
        loadLyricsFor(track)
    }

    fun loadLyricsFor(track: FfiTrack) {
        scope.launch {
            _lyricsLoading.value = true
            try {
                val lyrics = runCatching { api.fetchLyrics(track) }.getOrNull()
                if (currentTrack()?.id == track.id) {
                    val hasContent = lyrics != null && (lyrics.lines.isNotEmpty() || lyrics.instrumental)
                    _currentLyrics.value = track.id to (if (hasContent) lyrics else null)
                }
            } finally {
                _lyricsLoading.value = false
            }
        }
    }

    fun paletteFor(coverUrl: String?): CoverPalette {
        if (coverUrl.isNullOrBlank()) return CoverPalette.Default
        return paletteCache.get(coverUrl) ?: _paletteMap.value[coverUrl] ?: CoverPalette.Default
    }

    fun ensurePalette(coverUrl: String) {
        if (paletteCache.get(coverUrl) != null) return
        scope.launch(Dispatchers.IO) {
            runCatching {
                val req = ImageRequest.Builder(context)
                    .data(coverUrl)
                    .size(64, 64)
                    .allowHardware(false)
                    .build()
                val res = imageLoader.execute(req)
                val bmp = res.image?.toBitmap()?.copy(Bitmap.Config.ARGB_8888, false) ?: return@runCatching
                val pal = CoverPalette.fromFfi(PaletteExtractor.extract(bmp))
                paletteCache.put(coverUrl, pal)
                _paletteMap.update { map ->
                    if (map.size > 64) mapOf(coverUrl to pal) else map + (coverUrl to pal)
                }
            }
        }
    }

    fun audioSignal(): FfiAudioSignal {
        if (!exoPlayer.isPlaying) return FfiAudioSignal()
        val t = exoPlayer.currentPosition / 1000f
        val kick = (0.35f + 0.45f * abs(sin(t * 6.4f))).coerceIn(0f, 1f)
        val level = (0.42f + 0.35f * abs(sin(t * 3.7f + 0.9f))).coerceIn(0f, 1f)
        val energy = (0.40f + 0.40f * abs(sin(t * 2.1f + 1.7f))).coerceIn(0f, 1f)
        return FfiAudioSignal(level = level, kick = kick, energy = energy)
    }

    private fun currentTrack(): FfiTrack? = currentIndex?.let { currentQueue.getOrNull(it) }

    private fun flushPlayReport() {
        val uid = accountUid ?: return
        val track = currentTrack() ?: return
        if (currentTrackStartedAtMs > 0L) {
            currentTrackPlayedMs += (System.currentTimeMillis() - currentTrackStartedAtMs).coerceAtLeast(0L)
            currentTrackStartedAtMs = 0L
        }
        val playedSecs = currentTrackPlayedMs / 1000.0
        val endSecs = _positionMs.value / 1000.0
        currentTrackPlayedMs = 0L
        if (playedSecs >= 2.0) {
            val from = if (isWaveMode) "android-wave-$wavePresetKey" else "android-glint"
            scope.launch(Dispatchers.IO) { api.reportPlay(uid, track, playedSecs, endSecs, from) }
        }
    }

    private fun sendWaveFeedbackAsync(eventType: String, trackId: String, playedSecs: Double? = null) {
        if (!isWaveMode) return
        val preset = wavePresetKey
        val sid = waveSessionId
        val bid = waveBatchId
        scope.launch(Dispatchers.IO) {
            api.sendWaveFeedback(preset, sid, bid, eventType, trackId, playedSecs)
        }
    }

    private fun applyVolumeForTrack(track: FfiTrack?) {
        val norm = if (_settings.value.normalizeVolume) (track?.r128GainLinear ?: 1f) else 1f
        val v = (volumeLevel * volumeLevel * norm).coerceIn(0f, 1f)
        exoPlayer.volume = v
    }

    private fun loadCurrent(play: Boolean, startMs: Long = 0L) {
        val track = currentTrack() ?: return
        flushPlayReport()
        loadJob?.cancel()
        val gen = ++loadGeneration
        loadedMediaToken = 0L
        isLoadingStream = true
        wantPlaying = play
        streamQuality = null
        _positionMs.value = startMs.coerceAtLeast(0L)
        exoPlayer.stop()
        exoPlayer.clearMediaItems()
        _queue.value = currentQueue.toList()
        publishPlaybackState(buffering = true)
        onActiveTrackChanged(track)

        loadJob = scope.launch {
            try {

                val localMeta = withContext(Dispatchers.IO) { storage.getDownloadedMeta(track.id) }
                val localFile = localMeta?.let { File(storage.downloadsDir, it.fileName) }?.takeIf { it.isFile && it.length() > 0L }

                if (gen != loadGeneration) return@launch

                if (localFile != null && localMeta != null) {
                    streamQuality = FfiStreamQuality(
                        codec = localMeta.codec,
                        bitrateKbps = localMeta.bitrateKbps.coerceAtLeast(0).toUInt(),
                        fromDisk = true,
                        clean = false,
                    )
                    applyVolumeForTrack(track)
                    exoPlayer.setMediaItem(MediaItem.fromUri(Uri.fromFile(localFile)), startMs.coerceAtLeast(0L))
                    exoPlayer.prepare()
                    exoPlayer.playWhenReady = wantPlaying
                    loadedMediaToken = gen
                    isLoadingStream = false
                    publishPlaybackState()
                    sendWaveFeedbackAsync("trackStarted", track.id)
                    maybeTopUpWave()
                    persistSnapshotAsync()
                    return@launch
                }

                if (!_isOnline.value) {
                    isLoadingStream = false
                    wantPlaying = false
                    publishPlaybackState()
                    val isEn = _settings.value.lang == "en"
                    emitToast(
                        if (isEn) "No internet connection" else "Нет подключения к интернету",
                        isError = true,
                    )
                    return@launch
                }

                val resolved = api.resolveAudioStream(track.id, qualityPref)
                if (gen != loadGeneration) return@launch

                val primaryUrl = resolved.urls.first()
                if (resolved.aesKey != null) {
                    if (streamAesKeys.size > 16) streamAesKeys.clear()
                    streamAesKeys[primaryUrl] = resolved.aesKey
                } else {
                    streamAesKeys.remove(primaryUrl)
                }

                streamQuality = FfiStreamQuality(
                    codec = resolved.codec,
                    bitrateKbps = resolved.bitrateKbps.coerceAtLeast(0).toUInt(),
                    fromDisk = false,
                    clean = false,
                )
                applyVolumeForTrack(track)
                exoPlayer.setMediaItem(MediaItem.fromUri(primaryUrl), startMs.coerceAtLeast(0L))
                exoPlayer.prepare()
                exoPlayer.playWhenReady = wantPlaying
                loadedMediaToken = gen
                isLoadingStream = false
                publishPlaybackState()
                sendWaveFeedbackAsync("trackStarted", track.id)
                maybeTopUpWave()
                persistSnapshotAsync()
            } catch (e: Throwable) {
                if (gen != loadGeneration) return@launch
                isLoadingStream = false
                wantPlaying = false
                publishPlaybackState()
                emitToast(e.message ?: "Failed to load track", isError = true)
            }
        }
    }

    private fun handleTrackEnded() {
        val cur = currentTrack()
        if (cur != null) {
            val played = (currentTrackPlayedMs / 1000.0).coerceAtLeast(cur.durationMs.toDouble() / 1000.0)
            sendWaveFeedbackAsync("trackFinished", cur.id, played)
        }
        flushPlayReport()
        if (repeatMode == FfiRepeat.ONE) {
            exoPlayer.seekTo(0L)
            exoPlayer.playWhenReady = true
            return
        }
        val nextIdx = nextPlayableIndex(currentIndex ?: 0, wrap = repeatMode == FfiRepeat.ALL)
        if (nextIdx != null) {
            currentIndex = nextIdx
            loadCurrent(play = true, startMs = 0L)
        } else {
            wantPlaying = false
            publishPlaybackState()
        }
    }

    private fun nextPlayableIndex(from: Int, wrap: Boolean): Int? {
        if (currentQueue.isEmpty()) return null
        val disliked = _dislikedTracks.value
        for (i in (from + 1) until currentQueue.size) {
            val t = currentQueue[i]
            if (t.available && t.id !in disliked) return i
        }
        if (wrap) {
            for (i in 0..from.coerceAtMost(currentQueue.lastIndex)) {
                val t = currentQueue[i]
                if (t.available && t.id !in disliked) return i
            }
        }
        return null
    }

    private fun prevPlayableIndex(from: Int, wrap: Boolean): Int? {
        if (currentQueue.isEmpty()) return null
        val disliked = _dislikedTracks.value
        for (i in (from - 1) downTo 0) {
            val t = currentQueue[i]
            if (t.available && t.id !in disliked) return i
        }
        if (wrap) {
            for (i in currentQueue.lastIndex downTo from.coerceAtLeast(0)) {
                val t = currentQueue[i]
                if (t.available && t.id !in disliked) return i
            }
        }
        return null
    }

    private fun maybeTopUpWave() {
        if (!isWaveMode || queueCleared || waveFetching || currentQueue.isEmpty()) return
        val cur = currentIndex ?: return
        val remaining = currentQueue.size - (cur + 1)
        if (remaining > 8) return
        waveFetching = true
        val myGen = waveGen
        val recent = currentQueue.subList((cur - 9).coerceAtLeast(0), (cur + 1).coerceAtMost(currentQueue.size)).map { it.id }
        scope.launch {
            try {
                val batch = api.fetchWaveBatch(wavePresetKey, waveExtraSeeds, waveSessionId, recent)
                if (waveGen != myGen || queueCleared) return@launch
                waveSessionId = batch.sessionId ?: waveSessionId
                waveBatchId = batch.batchId
                val disliked = _dislikedTracks.value
                var added = false
                for (t in batch.tracks) {
                    if (t.available && t.id !in disliked && currentQueue.none { it.sameTrack(t) }) {
                        currentQueue.add(t)
                        originalQueue = originalQueue + t
                        added = true
                    }
                }
                if (added) {
                    _queue.value = currentQueue.toList()
                    publishPlaybackState()
                }
            } catch (_: Throwable) {
            } finally {
                if (waveGen == myGen) waveFetching = false
            }
        }
    }

    private fun publishPlaybackState(
        buffering: Boolean = false,
        overrideDurationMs: Long? = null,
    ) {
        val cur = currentTrack()
        val idx = currentIndex
        val dur = overrideDurationMs
            ?: exoPlayer.duration.takeIf { loadedMediaToken != 0L && it > 0L }
            ?: cur?.durationMs?.toLong()
            ?: 0L
        val hasNext = idx != null && (idx + 1 < currentQueue.size || repeatMode == FfiRepeat.ALL || isWaveMode)
        val hasPrev = idx != null && (idx > 0 || _positionMs.value > 3_000L || repeatMode == FfiRepeat.ALL)
        val isBusy = isLoadingStream || (buffering && wantPlaying)

        _playback.value = FfiPlaybackState(
            current = cur,
            queueIndex = idx?.toUInt(),
            queueLen = currentQueue.size.toUInt(),
            playing = wantPlaying,
            loading = isBusy,
            positionMs = _positionMs.value.coerceAtLeast(0L).toULong(),
            durationMs = dur.coerceAtLeast(0L).toULong(),
            shuffle = shuffleEnabled,
            repeat = repeatMode,
            volume = volumeLevel,
            quality = qualityPref,
            streamQuality = streamQuality,
            isWave = isWaveMode,
            wavePreset = wavePresetKey,
            sourceTitle = sourceTitle,
            canNext = hasNext,
            canPrev = hasPrev,
        )
    }

    private fun persistSnapshotAsync() {
        val idx = currentIndex ?: return
        if (idx !in currentQueue.indices) return
        val from = (idx - 40).coerceAtLeast(0)
        val to = (idx + 80).coerceAtMost(currentQueue.size)
        val snap = SavedPlaybackSnapshot(
            queue = currentQueue.subList(from, to).toList(),
            index = idx - from,
            posMs = _positionMs.value,
            wave = if (isWaveMode) wavePresetKey else null,
            sourceTitle = sourceTitle,
        )
        scope.launch(Dispatchers.IO) { storage.savePlaybackSnapshot(snap) }
    }

    fun playQueue(tracks: List<FfiTrack>, startIndex: Int, sourceTitle: String) {
        val playable = tracks.filter { it.available }
        if (playable.isEmpty()) return
        Haptics.light()
        val start = startIndex.coerceIn(0, playable.lastIndex)
        waveGen++
        waveFetching = false
        queueCleared = false
        isWaveMode = false
        wavePresetKey = ""
        waveExtraSeeds = emptyList()
        waveSessionId = null
        waveBatchId = null
        this.sourceTitle = sourceTitle
        originalQueue = playable
        if (shuffleEnabled) {
            val first = playable[start]
            val rest = playable.filterIndexed { i, _ -> i != start }.shuffled()
            currentQueue = (listOf(first) + rest).toMutableList()
            currentIndex = 0
        } else {
            currentQueue = playable.toMutableList()
            currentIndex = start
        }
        loadCurrent(play = true, startMs = 0L)
    }

    fun playIndex(index: Int) {
        if (index !in currentQueue.indices) return
        Haptics.tick()
        currentIndex = index
        loadCurrent(play = true, startMs = 0L)
    }

    fun play() {
        if (currentIndex == null) {
            if (currentQueue.isNotEmpty()) {
                currentIndex = 0
                loadCurrent(play = true, startMs = 0L)
            }
            return
        }
        wantPlaying = true
        if (isLoadingStream) {
            publishPlaybackState(buffering = true)
            return
        }
        if (loadedMediaToken == 0L || exoPlayer.playbackState == Player.STATE_IDLE) {
            loadCurrent(play = true, startMs = _positionMs.value)
        } else {
            if (exoPlayer.playbackState == Player.STATE_ENDED) {
                exoPlayer.seekTo(0L)
            }
            exoPlayer.playWhenReady = true
            publishPlaybackState()
        }
    }

    fun pause() {
        wantPlaying = false
        exoPlayer.playWhenReady = false
        publishPlaybackState()
        persistSnapshotAsync()
    }

    fun togglePlay() {
        Haptics.light()
        if (wantPlaying) pause() else play()
    }

    fun stopPlayback() {
        loadJob?.cancel()
        loadGeneration++
        loadedMediaToken = 0L
        isLoadingStream = false
        wantPlaying = false
        _positionMs.value = 0L
        exoPlayer.stop()
        exoPlayer.clearMediaItems()
        publishPlaybackState()
    }

    fun next() {
        Haptics.light()
        val cur = currentTrack()
        if (cur != null) {
            sendWaveFeedbackAsync("skip", cur.id, _positionMs.value / 1000.0)
        }
        val idx = currentIndex ?: return
        val nextIdx = nextPlayableIndex(idx, wrap = repeatMode == FfiRepeat.ALL)
        if (nextIdx != null) {
            currentIndex = nextIdx
            loadCurrent(play = true, startMs = 0L)
        } else if (isWaveMode && !queueCleared) {
            maybeTopUpWave()
        }
    }

    fun prev() {
        Haptics.light()
        if (_positionMs.value > 3_000L && !isLoadingStream) {
            seekMs(0L)
            return
        }
        prevTrackForced()
    }

    fun prevTrackForced() {
        Haptics.light()
        val idx = currentIndex ?: return
        val prevIdx = prevPlayableIndex(idx, wrap = repeatMode == FfiRepeat.ALL)
        if (prevIdx != null) {
            currentIndex = prevIdx
            loadCurrent(play = true, startMs = 0L)
        } else {
            seekMs(0L)
        }
    }

    fun adjacentTracks(
        queue: List<FfiTrack>,
        index: Int?,
        repeat: FfiRepeat,
        disliked: Set<String>,
    ): Pair<FfiTrack?, FfiTrack?> {
        if (queue.isEmpty() || index == null || index !in queue.indices) return null to null
        val wrap = repeat == FfiRepeat.ALL
        var prev: FfiTrack? = null
        var i = index - 1
        while (i >= 0) {
            val t = queue[i]
            if (t.available && t.id !in disliked) {
                prev = t
                break
            }
            i--
        }
        if (prev == null && wrap) {
            i = queue.lastIndex
            while (i > index) {
                val t = queue[i]
                if (t.available && t.id !in disliked) {
                    prev = t
                    break
                }
                i--
            }
        }
        var next: FfiTrack? = null
        i = index + 1
        while (i < queue.size) {
            val t = queue[i]
            if (t.available && t.id !in disliked) {
                next = t
                break
            }
            i++
        }
        if (next == null && wrap) {
            i = 0
            while (i < index) {
                val t = queue[i]
                if (t.available && t.id !in disliked) {
                    next = t
                    break
                }
                i++
            }
        }
        return prev to next
    }

    fun seekMs(ms: Long) {
        val dur = _playback.value.durationMs.toLong()
        val clamped = if (dur > 0L) ms.coerceIn(0L, dur) else ms.coerceAtLeast(0L)
        _positionMs.value = clamped
        if (loadedMediaToken != 0L && exoPlayer.playbackState != Player.STATE_IDLE) {
            exoPlayer.seekTo(clamped)
        }
        publishPlaybackState()
    }

    fun startWave(preset: String, seeds: List<String> = emptyList(), title: String = "Моя волна") {
        Haptics.medium()
        val myGen = ++waveGen
        waveFetching = true
        isLoadingStream = true
        publishPlaybackState(buffering = true)
        scope.launch {
            try {
                val batch = api.fetchWaveBatch(preset, seeds, null, emptyList())
                if (waveGen != myGen) return@launch
                val disliked = _dislikedTracks.value
                val tracks = batch.tracks.filter { it.available && it.id !in disliked }
                if (tracks.isEmpty()) {
                    waveFetching = false
                    isLoadingStream = false
                    publishPlaybackState()
                    emitToast("Wave returned no tracks", isError = true)
                    return@launch
                }
                waveFetching = false
                queueCleared = false
                isWaveMode = true
                wavePresetKey = preset
                waveExtraSeeds = seeds
                waveSessionId = batch.sessionId
                waveBatchId = batch.batchId
                sourceTitle = title
                originalQueue = tracks
                currentQueue = tracks.toMutableList()
                currentIndex = 0
                loadCurrent(play = true, startMs = 0L)
                sendWaveFeedbackAsync("radioStarted", tracks.first().id)
            } catch (e: Throwable) {
                if (waveGen != myGen) return@launch
                waveFetching = false
                isLoadingStream = false
                publishPlaybackState()
                emitToast(e.message ?: "Wave error", isError = true)
            }
        }
    }

    fun toggleShuffle() {
        Haptics.tick()
        shuffleEnabled = !shuffleEnabled
        val cur = currentTrack()
        if (shuffleEnabled && cur != null) {
            val rest = currentQueue.filterIndexed { i, _ -> i != currentIndex }.shuffled()
            currentQueue = (listOf(cur) + rest).toMutableList()
            currentIndex = 0
        } else if (!shuffleEnabled && originalQueue.isNotEmpty()) {
            currentQueue = originalQueue.toMutableList()
            currentIndex = cur?.let { c -> currentQueue.indexOfFirst { it.sameTrack(c) }.takeIf { it >= 0 } } ?: 0
        }
        updateSettings { it.copy(shuffle = shuffleEnabled) }
        _queue.value = currentQueue.toList()
        publishPlaybackState()
    }

    fun cycleRepeat() {
        Haptics.tick()
        repeatMode = repeatMode.next()
        val repStr = when (repeatMode) {
            FfiRepeat.OFF -> "Off"
            FfiRepeat.ALL -> "All"
            FfiRepeat.ONE -> "One"
        }
        updateSettings { it.copy(repeat = repStr) }
        publishPlaybackState()
    }

    fun setQuality(quality: FfiQuality) {
        Haptics.tick()
        qualityPref = quality
        val qStr = when (quality) {
            FfiQuality.SAVER -> "Saver"
            FfiQuality.BALANCED -> "Balanced"
            FfiQuality.BEST -> "Best"
        }
        updateSettings { it.copy(quality = qStr) }
        if (currentIndex != null) {
            loadCurrent(play = wantPlaying, startMs = _positionMs.value)
        } else {
            publishPlaybackState()
        }
    }

    fun queueInsertNext(track: FfiTrack) {
        Haptics.light()
        if (currentQueue.isEmpty() || currentIndex == null) {
            playQueue(listOf(track), 0, "")
            return
        }
        var curIdx = currentIndex ?: 0

        val existingIdx = currentQueue.indexOfFirst { it.sameTrack(track) }
        if (existingIdx >= 0 && existingIdx != curIdx) {
            currentQueue.removeAt(existingIdx)
            if (existingIdx < curIdx) curIdx--
        }
        val insertAt = (curIdx + 1).coerceIn(0, currentQueue.size)
        currentQueue.add(insertAt, track)
        currentIndex = curIdx
        queueCleared = false
        _queue.value = currentQueue.toList()
        publishPlaybackState()
    }

    fun queuePushLast(track: FfiTrack) {
        Haptics.light()
        if (currentQueue.isEmpty() || currentIndex == null) {
            playQueue(listOf(track), 0, "")
            return
        }
        currentQueue.add(track)
        queueCleared = false
        _queue.value = currentQueue.toList()
        publishPlaybackState()
    }

fun queueReorder(from: Int, to: Int) {
        if (from !in currentQueue.indices || to !in currentQueue.indices || from == to) return
        Haptics.tick()
        val item = currentQueue.removeAt(from)
        currentQueue.add(to, item)
        val cur = currentIndex
        if (cur != null) {
            currentIndex = when {
                cur == from -> to
                from < cur && to >= cur -> cur - 1
                from > cur && to <= cur -> cur + 1
                else -> cur
            }
        }
        syncOriginalQueueMove(item, from, to)
        _queue.value = currentQueue.toList()
        publishPlaybackState()
    }

    private fun syncOriginalQueueMove(item: FfiTrack, from: Int, to: Int) {
        val origFrom = originalQueue.indexOfFirst { it.sameTrack(item) }
        if (origFrom < 0) return
        val next = originalQueue.toMutableList()
        val moved = next.removeAt(origFrom)
        next.add(to.coerceIn(0, next.size), moved)
        originalQueue = next
    }

    private fun syncOriginalQueueRemoval(item: FfiTrack) {
        val idx = originalQueue.indexOfFirst { it.sameTrack(item) }
        if (idx >= 0) originalQueue = originalQueue.filterIndexed { i, _ -> i != idx }
    }

    fun moveInQueueNext(index: Int) {
        val cur = currentIndex ?: return
        if (index !in currentQueue.indices || index == cur) return
        if (index == cur + 1) {
            Haptics.tick()
            return
        }
        val chosen = currentQueue[index]
        var adjusted = index
        var removed = 0
        var i = cur + 1
        while (i < currentQueue.size) {
            if (i != adjusted && currentQueue[i].sameTrack(chosen)) {
                syncOriginalQueueRemoval(currentQueue.removeAt(i))
                if (i < adjusted) adjusted--
                removed++
            } else i++
        }
        if (removed > 0) {
            _queue.value = currentQueue.toList()
            publishPlaybackState()
        }
        val target = (cur + 1).coerceAtMost(currentQueue.lastIndex)
        if (adjusted != target) queueReorder(adjusted, target)
        val isEn = _settings.value.lang.equals("en", ignoreCase = true)
        emitToast(if (isEn) "Will play next" else "Сыграет следующим")
    }

    fun queueClearUpNext() {
        val cur = currentIndex ?: return
        if (cur + 1 >= currentQueue.size) return
        Haptics.medium()
        while (currentQueue.size > cur + 1) {
            val removed = currentQueue.removeAt(currentQueue.lastIndex)
            syncOriginalQueueRemoval(removed)
        }
        queueCleared = true
        _queue.value = currentQueue.toList()
        publishPlaybackState()
        val isEn = _settings.value.lang.equals("en", ignoreCase = true)
        emitToast(if (isEn) "Queue cleared" else "Очередь очищена")
    }

    fun removeFromQueue(index: Int, undoText: String, removedText: String) {
        if (index !in currentQueue.indices || index == currentIndex) return
        Haptics.medium()
        val removed = currentQueue.removeAt(index)
        syncOriginalQueueRemoval(removed)
        val cur = currentIndex
        if (cur != null && index < cur) {
            currentIndex = cur - 1
        }
        _queue.value = currentQueue.toList()
        publishPlaybackState()
        emitToast(
            text = removedText,
            undoLabel = undoText,
            onUndo = {
                Haptics.light()
                val at = index.coerceIn(0, currentQueue.size)
                currentQueue.add(at, removed)
                if (originalQueue.none { it.sameTrack(removed) }) {
                    originalQueue = originalQueue.toMutableList().also { it.add(at.coerceIn(0, it.size), removed) }
                }
                val c = currentIndex
                if (c != null && at <= c) currentIndex = c + 1
                _queue.value = currentQueue.toList()
                publishPlaybackState()
            },
        )
    }

    fun toggleLikeTrack(track: FfiTrack) {
        val uid = accountUid ?: return
        val currentlyLiked = _likedTracks.value.contains(track.id)
        if (!currentlyLiked) Haptics.success() else Haptics.tick()
        _likedTracks.update { set -> if (currentlyLiked) set - track.id else set + track.id }
        if (!currentlyLiked) {
            _likedTracksList.update { list -> listOf(track) + list.filterNot { it.id == track.id } }
        } else {
            _likedTracksList.update { list -> list.filterNot { it.id == track.id } }
        }
        scope.launch(Dispatchers.IO) {
            runCatching { api.setTrackLike(uid, track, !currentlyLiked) }
        }
    }

    fun dislikeTrack(track: FfiTrack) {
        val uid = accountUid ?: return
        Haptics.medium()
        _dislikedTracks.update { it + track.id }
        _likedTracks.update { it - track.id }
        _dislikedTracksList.update { list -> listOf(track) + list.filterNot { it.id == track.id } }
        scope.launch(Dispatchers.IO) {
            runCatching { api.setTrackDislike(uid, track) }
        }
        if (currentTrack()?.id == track.id) {
            next()
        }
    }

    fun undislikeTrack(track: FfiTrack) {
        val uid = accountUid ?: return
        Haptics.light()
        _dislikedTracks.update { it - track.id }
        _dislikedTracksList.update { list -> list.filterNot { it.id == track.id } }
        scope.launch(Dispatchers.IO) {
            runCatching { api.undislikeTrack(uid, track) }
        }
    }

    fun toggleDislikeArtist(artist: FfiArtist) {
        val uid = accountUid ?: return
        val currentlyDisliked = _dislikedArtists.value.contains(artist.id)
        val isEn = _settings.value.lang == "en"
        if (currentlyDisliked) {
            Haptics.light()
            _dislikedArtists.update { it - artist.id }
            _dislikedArtistsList.update { list -> list.filterNot { it.id == artist.id } }
            emitToast(if (isEn) "Removed from dislikes" else "Убрано из «Не нравится»", kind = ToastKind.SUCCESS)
            scope.launch(Dispatchers.IO) {
                runCatching { api.undislikeArtist(uid, artist.id) }
            }
        } else {
            Haptics.medium()
            _dislikedArtists.update { it + artist.id }
            _dislikedArtistsList.update { list -> listOf(artist) + list.filterNot { it.id == artist.id } }
            _likedItems.update { it - "artist:${artist.id}" }
            _likedArtistsList.update { list -> list.filterNot { it.id == artist.id } }
            emitToast(if (isEn) "Artist hidden from recommendations" else "Исполнитель добавлен в «Не нравится»", kind = ToastKind.DISLIKE)
            scope.launch(Dispatchers.IO) {
                runCatching { api.setArtistDislike(uid, artist.id) }
            }
        }
    }

    fun undislikeArtist(artist: FfiArtist) {
        val uid = accountUid ?: return
        Haptics.light()
        _dislikedArtists.update { it - artist.id }
        _dislikedArtistsList.update { list -> list.filterNot { it.id == artist.id } }
        scope.launch(Dispatchers.IO) {
            runCatching { api.undislikeArtist(uid, artist.id) }
        }
    }

    fun toggleItemLike(kind: FfiLikeable, id: String) {
        val uid = accountUid ?: return
        val key = "${kind.prefix}:$id"
        val liked = _likedItems.value.contains(key)
        Haptics.light()
        _likedItems.update { set -> if (liked) set - key else set + key }
        if (!liked && kind == FfiLikeable.ARTIST) {
            _dislikedArtists.update { it - id }
            _dislikedArtistsList.update { list -> list.filterNot { it.id == id } }
        }
        scope.launch(Dispatchers.IO) {
            runCatching { api.setItemLike(uid, kind, id, !liked) }
        }
    }

    fun askDownload(tracks: List<FfiTrack>) {
        val unique = tracks.distinctBy { trackDownloadKey(it) }
        val notDone = unique.filter { !isDownloaded(it) }
        val pending = notDone.filter {
            it.available && !isQueuedOrDownloading(trackDownloadKey(it)) && !isQueuedOrDownloading(it.id)
        }
        if (pending.isEmpty()) {
            val isEn = _settings.value.lang.equals("en", ignoreCase = true)
            val hasActive = notDone.any { isQueuedOrDownloading(it.id) }
            val hasUnavailable = notDone.any { !it.available }
            Haptics.tick()
            when {
                hasActive -> emitToast(
                    if (isEn) "Already in download queue" else "Уже в очереди загрузки",
                )
                hasUnavailable -> emitToast(
                    if (unique.size == 1) {
                        if (isEn) "Track is unavailable for download" else "Трек недоступен для скачивания"
                    } else {
                        if (isEn) "Remaining tracks are unavailable for download" else "Оставшиеся треки недоступны для скачивания"
                    },
                )
            }
            return
        }
        Haptics.light()
        _pendingDownloadPrompt.value = pending
    }

    fun confirmDownload(quality: FfiQuality) {
        val pending = _pendingDownloadPrompt.value ?: return
        _pendingDownloadPrompt.value = null
        downloadTracks(pending, quality)
    }

    fun cancelDownloadPrompt() {
        _pendingDownloadPrompt.value = null
    }

    fun downloadTracks(tracks: List<FfiTrack>, quality: FfiQuality = qualityPref) {
        Haptics.light()
        val seen = HashSet<String>()
        val toQueue = tracks.filter {
            it.available && seen.add(trackDownloadKey(it)) && !isDownloaded(it) &&
                !isQueuedOrDownloading(trackDownloadKey(it)) && !isQueuedOrDownloading(it.id)
        }
        if (toQueue.isEmpty()) return
        if (_activeDownloadsCount.value == 0) {
            _downloadProgressDone.value = 0
            _downloadProgressTotal.value = toQueue.size
        } else {
            _downloadProgressTotal.update { it + toQueue.size }
        }
        val metaAdditions = toQueue.associateBy { it.id }
        _queuedDownloadTracks.update { it + metaAdditions }
        synchronized(downloadQueueLock) {
            for (t in toQueue) {
                pendingDownloadTracks.addLast(t to quality)
            }
        }
        _downloads.update { map ->
            val next = map.toMutableMap()
            for (t in toQueue) {
                next[t.id] = FfiDownloadItem(t.id, FfiDownloadStatus.QUEUED)
            }
            next
        }
        updateActiveDownloadsCount()
        ensureDownloadWorker()
    }

    fun cancelSingleDownload(trackId: String) {
        Haptics.tick()
        synchronized(downloadQueueLock) {
            val iter = pendingDownloadTracks.iterator()
            while (iter.hasNext()) {
                if (iter.next().first.id == trackId) iter.remove()
            }
        }
        _downloads.update { map ->
            if (map[trackId]?.status == FfiDownloadStatus.DONE) map else map - trackId
        }
        _queuedDownloadTracks.update { it - trackId }
        updateActiveDownloadsCount()
    }

    fun retryDownload(trackId: String) {
        val track = _queuedDownloadTracks.value[trackId] ?: return
        _downloads.update { it - trackId }
        downloadTracks(listOf(track), qualityPref)
    }

    fun retryAllFailedDownloads() {
        val failedIds = _downloads.value.values.filter { it.status == FfiDownloadStatus.FAILED }.map { it.trackId }
        val tracks = failedIds.mapNotNull { _queuedDownloadTracks.value[it] }
        if (tracks.isEmpty()) return
        _downloads.update { map -> map.filterKeys { it !in failedIds.toSet() } }
        downloadTracks(tracks, qualityPref)
    }

    private fun ensureDownloadWorker() {
        synchronized(downloadQueueLock) {
            if (downloadWorkerRunning && downloadJob?.isActive == true) return
            downloadWorkerRunning = true
            downloadJob = scope.launch(Dispatchers.IO) {
                try {
                    while (true) {
                        currentCoroutineContext().ensureActive()
                        val next = synchronized(downloadQueueLock) {
                            if (pendingDownloadTracks.isEmpty()) {
                                downloadWorkerRunning = false
                                null
                            } else {
                                pendingDownloadTracks.removeFirst()
                            }
                        } ?: break
                        val (track, q) = next
                        if (_downloads.value[track.id]?.status != FfiDownloadStatus.QUEUED) continue
                        _downloads.update { it + (track.id to FfiDownloadItem(track.id, FfiDownloadStatus.DOWNLOADING)) }
                        updateActiveDownloadsCount()
                        try {
                            val stream = api.resolveAudioStream(track.id, q)
                            currentCoroutineContext().ensureActive()
                            val ext = when {
                                stream.codec.equals("FLAC", ignoreCase = true) -> "flac"
                                stream.codec.equals("AAC", ignoreCase = true) -> "m4a"
                                else -> "mp3"
                            }
                            val fileName = "${track.id.replace(Regex("[^a-zA-Z0-9_-]"), "_")}.$ext"
                            val dest = File(storage.downloadsDir, fileName)
                            val size = api.downloadAudioToFile(stream, dest)
                            storage.putDownloaded(
                                DownloadedTrackMeta(
                                    track = track,
                                    fileName = fileName,
                                    codec = stream.codec,
                                    bitrateKbps = stream.bitrateKbps,
                                    sizeBytes = size,
                                ),
                            )
                            _downloads.update { it + (track.id to FfiDownloadItem(track.id, FfiDownloadStatus.DONE)) }
                            _queuedDownloadTracks.update { it - track.id }
                            _downloadProgressDone.update { it + 1 }
                        } catch (e: CancellationException) {
                            throw e
                        } catch (e: Throwable) {
                            _downloads.update { it + (track.id to FfiDownloadItem(track.id, FfiDownloadStatus.FAILED, e.message)) }
                        }
                        updateActiveDownloadsCount()
                    }
                } finally {
                    val myJob = currentCoroutineContext()[Job]
                    synchronized(downloadQueueLock) {
                        if (downloadJob === myJob) {
                            downloadWorkerRunning = false
                        }
                    }
                }
            }
        }
    }

    private fun updateActiveDownloadsCount() {
        val count = _downloads.value.values.count {
            it.status == FfiDownloadStatus.QUEUED || it.status == FfiDownloadStatus.DOWNLOADING
        }
        _activeDownloadsCount.value = count
        if (count == 0) {
            _downloadProgressTotal.value = 0
            _downloadProgressDone.value = 0
        }
    }

    fun cancelDownloads() {
        synchronized(downloadQueueLock) {
            downloadJob?.cancel()
            downloadJob = null
            downloadWorkerRunning = false
            pendingDownloadTracks.clear()
        }
        _downloads.update { map ->
            map.filterValues { it.status == FfiDownloadStatus.DONE }
        }
        _queuedDownloadTracks.value = emptyMap()
        updateActiveDownloadsCount()
    }

    fun deleteDownload(trackId: String) {
        synchronized(downloadQueueLock) {
            val iter = pendingDownloadTracks.iterator()
            while (iter.hasNext()) {
                if (iter.next().first.id == trackId) iter.remove()
            }
        }
        _queuedDownloadTracks.update { it - trackId }
        scope.launch(Dispatchers.IO) {
            storage.removeDownloaded(trackId)
            _downloads.update { it - trackId }
            updateActiveDownloadsCount()
        }
    }

    fun deleteDownloads(tracks: List<FfiTrack>) {
        if (tracks.isEmpty()) return
        Haptics.light()
        val ids = tracks.mapTo(HashSet()) { it.id }
        synchronized(downloadQueueLock) {
            val iter = pendingDownloadTracks.iterator()
            while (iter.hasNext()) {
                if (iter.next().first.id in ids) iter.remove()
            }
        }
        _queuedDownloadTracks.update { map -> map.filterKeys { it !in ids } }
        scope.launch(Dispatchers.IO) {
            ids.forEach { storage.removeDownloaded(it) }
            _downloads.update { map -> map.filterKeys { it !in ids } }
            updateActiveDownloadsCount()
        }
    }

    fun togglePresave(album: FfiAlbum) {
        val uid = accountUid ?: return
        val exists = _presavesList.value.any { it.id == album.id }
        Haptics.light()
        _presavesList.update { list ->
            if (exists) list.filterNot { it.id == album.id } else listOf(album.copy(upcoming = true)) + list
        }
        scope.launch(Dispatchers.IO) {
            runCatching { api.setPresave(uid, album.id, !exists) }
        }
    }

    /** Canonical id shared by "12345" and "12345:67890" track representations. */
    fun trackDownloadKey(track: FfiTrack): String =
        (track.realId?.takeIf { it.isNotBlank() } ?: track.id).substringBefore(':').ifBlank { track.id }

    fun isDownloaded(track: FfiTrack): Boolean {
        val key = trackDownloadKey(track)
        val status = _downloads.value[key]?.status ?: _downloads.value[track.id]?.status
        return status == FfiDownloadStatus.DONE ||
            storage.getDownloadedMeta(key) != null ||
            storage.getDownloadedMeta(track.id) != null
    }

    fun isDownloaded(trackId: String): Boolean =
        _downloads.value[trackId]?.status == FfiDownloadStatus.DONE

    fun isDownloading(trackId: String): Boolean =
        _downloads.value[trackId]?.status == FfiDownloadStatus.DOWNLOADING

    private fun isQueuedOrDownloading(trackId: String): Boolean {
        val status = _downloads.value[trackId]?.status
        return status == FfiDownloadStatus.QUEUED || status == FfiDownloadStatus.DOWNLOADING
    }

    fun downloadedTracks(): List<FfiTrack> = storage.downloadedTracks().distinctBy { it.id }
    fun cacheStats(): FfiCacheStats = storage.cacheStats()

    fun clearDownloads() {
        cancelDownloads()
        storage.clearAllDownloads()
        _downloads.value = emptyMap()
        updateActiveDownloadsCount()
    }

    private val _checkingUpdates = MutableStateFlow(false)
    val checkingUpdates: StateFlow<Boolean> = _checkingUpdates.asStateFlow()

    init {
        scope.launch {
            ApkInstaller.outcomes.collect { outcome ->
                val cur = _updateState.value
                val (info, apkPath) = when (cur) {
                    is AppUpdateState.Installing -> cur.info to cur.apkPath
                    is AppUpdateState.Ready -> cur.info to cur.apkPath
                    is AppUpdateState.NeedsPermission -> cur.info to cur.apkPath
                    else -> (_updateInfo.value to null)
                }
                val isEn = _settings.value.lang.equals("en", ignoreCase = true)
                when (outcome) {
                    ApkInstallOutcome.Succeeded -> {
                        _updateState.value = AppUpdateState.UpToDate
                    }
                    ApkInstallOutcome.Aborted -> {
                        if (info != null && apkPath != null) {
                            _updateState.value = AppUpdateState.Ready(info, apkPath)
                        }
                        emitToast(
                            if (isEn) "Install cancelled. Tap Install to try again."
                            else "Установка отменена. Нажмите «Установить», чтобы повторить.",
                        )
                    }
                    is ApkInstallOutcome.Failed -> {
                        val reason = when (outcome.status) {
                            android.content.pm.PackageInstaller.STATUS_FAILURE_CONFLICT ->
                                if (isEn) "Installed app has a different signature. Remove it first or install from GitHub."
                                else "Подпись установленного приложения отличается. Удалите старую версию или скачайте APK с GitHub."
                            android.content.pm.PackageInstaller.STATUS_FAILURE_STORAGE ->
                                if (isEn) "Not enough free storage space to install the update."
                                else "Недостаточно свободного места для установки обновления."
                            android.content.pm.PackageInstaller.STATUS_FAILURE_INCOMPATIBLE ->
                                if (isEn) "This update package is not compatible with this device."
                                else "Этот пакет обновления не совместим с устройством."
                            else ->
                                if (isEn) "Android could not install the update. Try again or download it from GitHub."
                                else "Android не смог установить обновление. Попробуйте ещё раз или скачайте APK с GitHub."
                        }
                        _updateState.value = AppUpdateState.Failed(reason, info, apkPath)
                        emitToast(reason, isError = true)
                    }
                }
            }
        }
    }

    fun onAppResumed() {
        val cur = _updateState.value
        if (cur is AppUpdateState.NeedsPermission && ApkInstaller.canInstall(context)) {
            launchApkInstall(cur.info, cur.apkPath)
        }
    }

    fun checkForUpdates(notifyIfLatest: Boolean = false, latestMsg: String = "") {
        if (_checkingUpdates.value || _updateState.value is AppUpdateState.Downloading) return
        scope.launch {
            _checkingUpdates.value = true
            _updateState.value = AppUpdateState.Checking
            val isEn = _settings.value.lang.equals("en", ignoreCase = true)
            try {
                val info = api.checkGithubUpdate(BuildConfig.VERSION_NAME)
                _updateInfo.value = info
                if (info != null) {
                    val readyFile = withContext(Dispatchers.IO) {
                        api.isUpdateApkReady(info, storage.updatesDir)
                    }
                    _updateState.value = if (readyFile != null) {
                        AppUpdateState.Ready(info, readyFile.absolutePath)
                    } else {
                        AppUpdateState.Available(info)
                    }
                    if (!notifyIfLatest && toastedUpdateVersion != info.version) {
                        toastedUpdateVersion = info.version
                        emitToast(
                            text = if (isEn) "Update v${info.version} is available"
                            else "Доступно обновление v${info.version}",
                            undoLabel = if (isEn) "Open" else "Открыть",
                            onUndo = { requestOpenSettingsUpdates() },
                            onTap = { requestOpenSettingsUpdates() },
                        )
                    }
                } else {
                    _updateState.value = AppUpdateState.UpToDate
                    if (notifyIfLatest && latestMsg.isNotEmpty()) {
                        emitToast(latestMsg)
                    }
                }
            } catch (e: Throwable) {
                if (notifyIfLatest) {
                    val msg = if (isEn) {
                        "Could not check for updates. Check your connection and try again."
                    } else {
                        "Не удалось проверить обновления. Проверьте сеть и попробуйте снова."
                    }
                    _updateState.value = AppUpdateState.Failed(msg, _updateInfo.value, null)
                    emitToast(msg, isError = true)
                } else {
                    _updateState.value = _updateInfo.value?.let { AppUpdateState.Available(it) } ?: AppUpdateState.Idle
                }
            } finally {
                _checkingUpdates.value = false
            }
        }
    }

    fun downloadAndInstallUpdate(info: FfiUpdateInfo) {
        if (updateJob?.isActive == true) return
        val cur = _updateState.value
        if (cur is AppUpdateState.Ready && cur.info.version == info.version) {
            launchApkInstall(info, cur.apkPath)
            return
        }
        if (cur is AppUpdateState.NeedsPermission && cur.info.version == info.version) {
            launchApkInstall(info, cur.apkPath)
            return
        }
        val isEn = _settings.value.lang.equals("en", ignoreCase = true)
        updateJob = scope.launch {
            _updateState.value = AppUpdateState.Downloading(info, 0L, info.sizeBytes.toLong())
            try {
                val apkFile = api.downloadUpdateApk(info, storage.updatesDir) { done, total ->
                    _updateState.value = AppUpdateState.Downloading(info, done, total)
                }
                launchApkInstall(info, apkFile.absolutePath)
            } catch (e: Throwable) {
                val msg = if (isEn) {
                    "Download failed. Check your connection or get the APK on GitHub."
                } else {
                    "Не удалось скачать обновление. Проверьте сеть или скачайте APK на GitHub."
                }
                _updateState.value = AppUpdateState.Failed(msg, info, null)
                emitToast(msg, isError = true)
            }
        }
    }

    fun openInstallPermissionSettings() {
        ApkInstaller.openInstallPermissionSettings(context)
    }

    private fun launchApkInstall(info: FfiUpdateInfo, apkPath: String) {
        val isEn = _settings.value.lang.equals("en", ignoreCase = true)
        when (ApkInstaller.install(context, apkPath)) {
            ApkInstallStart.LAUNCHED -> {
                _updateState.value = AppUpdateState.Installing(info, apkPath)
            }
            ApkInstallStart.NEEDS_PERMISSION -> {
                _updateState.value = AppUpdateState.NeedsPermission(info, apkPath)
                emitToast(
                    if (isEn) "Allow installing apps from Glint, then come back."
                    else "Разрешите установку из Glint в настройках и вернитесь.",
                )
            }
            ApkInstallStart.FAILED -> {
                val msg = if (isEn) {
                    "Could not start Android installer. Try again or download the APK from GitHub."
                } else {
                    "Не удалось запустить установщик Android. Попробуйте снова или скачайте APK с GitHub."
                }
                _updateState.value = AppUpdateState.Failed(msg, info, apkPath)
                emitToast(msg, isError = true)
            }
        }
    }

    suspend fun fetchMixCollection(target: String): List<FfiShelf> = api.fetchMixCollection(target)
    suspend fun fetchSearch(query: String, kind: FfiSearchKind): FfiSearchResult = api.fetchSearch(query, kind)
    suspend fun fetchArtist(id: String): FfiArtistPage = api.fetchArtist(id)
    suspend fun fetchArtistTracks(id: String): List<FfiTrack> = api.fetchArtistTracks(id)
    suspend fun fetchAlbum(id: String): FfiAlbum = api.fetchAlbum(id)
    suspend fun fetchPlaylist(uid: Long, kind: Long): FfiPlaylist = api.fetchPlaylist(uid, kind)
    suspend fun fetchUserPlaylists(): List<FfiPlaylist> {
        val uid = accountUid ?: return emptyList()
        return api.fetchUserPlaylists(uid).also { _ownPlaylistsList.value = it }
    }
    suspend fun fetchCredits(track: FfiTrack): List<FfiCredit> = api.fetchCredits(track.id)

    fun ownsPlaylist(pl: FfiPlaylist): Boolean {
        val uid = accountUid ?: return false
        return uid != 0L && pl.uid == uid && pl.generatedType.isNullOrBlank()
    }

    suspend fun createPlaylist(title: String): FfiPlaylist {
        val uid = accountUid ?: throw IllegalStateException("Unauthorized")
        return api.createPlaylist(uid, title)
    }

    suspend fun renamePlaylist(kind: Long, title: String) {
        val uid = accountUid ?: throw IllegalStateException("Unauthorized")
        api.renamePlaylist(uid, kind, title)
        _ownPlaylistsList.update { list ->
            list.map { pl -> if (pl.kind == kind) pl.copy(title = title) else pl }
        }
    }

    suspend fun setPlaylistDescription(kind: Long, description: String) {
        val uid = accountUid ?: throw IllegalStateException("Unauthorized")
        api.setPlaylistDescription(uid, kind, description)
        _ownPlaylistsList.update { list ->
            list.map { pl -> if (pl.kind == kind) pl.copy(description = description.ifBlank { null }) else pl }
        }
    }

    suspend fun editPlaylist(kind: Long, title: String, description: String, origTitle: String, origDescription: String) {
        if (title != origTitle.trim()) {
            renamePlaylist(kind, title)
        }
        if (description != origDescription.trim()) {
            setPlaylistDescription(kind, description)
        }
    }

    suspend fun setPlaylistCover(uid: Long, kind: Long, uri: Uri): FfiPlaylist? = withContext(Dispatchers.IO) {
        val mime = context.contentResolver.getType(uri).orEmpty().lowercase()
        val ext = when {
            mime.contains("png") -> "png"
            mime.contains("webp") -> "webp"
            else -> "jpg"
        }
        val bytes = context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
            ?.takeIf { it.isNotEmpty() } ?: return@withContext null
        val updated = api.uploadPlaylistCover(uid, kind, bytes, ext)
        if (updated != null) {
            _ownPlaylistsList.update { list ->
                list.map { pl ->
                    if (pl.kind == kind) {
                        pl.copy(
                            coverTemplate = updated.coverTemplate,
                            coverUrl = updated.coverUrl,
                            customCover = updated.customCover,
                        )
                    } else {
                        pl
                    }
                }
            }
            updated.coverUrl?.let { ensurePalette(it) }
        }
        updated
    }

    suspend fun clearPlaylistCover(uid: Long, kind: Long): FfiPlaylist? {
        val updated = api.clearPlaylistCover(uid, kind)
        if (updated != null) {
            _ownPlaylistsList.update { list ->
                list.map { pl ->
                    if (pl.kind == kind) {
                        pl.copy(
                            coverTemplate = updated.coverTemplate,
                            coverUrl = updated.coverUrl,
                            customCover = updated.customCover,
                        )
                    } else {
                        pl
                    }
                }
            }
        }
        return updated
    }

    suspend fun setPlaylistVisibility(kind: Long, private: Boolean) {
        val uid = accountUid ?: throw IllegalStateException("Unauthorized")
        api.setPlaylistVisibility(uid, kind, private)
        val vis = if (private) "private" else "public"
        _ownPlaylistsList.update { list ->
            list.map { pl -> if (pl.kind == kind) pl.copy(visibility = vis) else pl }
        }
    }

    suspend fun deletePlaylist(kind: Long) {
        val uid = accountUid ?: throw IllegalStateException("Unauthorized")
        api.deletePlaylist(uid, kind)
        _ownPlaylistsList.update { list -> list.filterNot { it.kind == kind } }
        _playlistTrackIds.update { it - kind }
    }

    suspend fun refreshPlaylistMembership(playlists: List<FfiPlaylist>): Map<Long, Set<String>> {
        val uid = accountUid ?: return emptyMap()
        if (playlists.isEmpty()) return emptyMap()
        val fetched = coroutineScope {
            playlists.map { pl ->
                async(Dispatchers.IO) {
                    val ids = runCatching { api.fetchPlaylistTrackIds(uid, pl.kind) }.getOrNull()
                    if (ids != null) pl.kind to ids else null
                }
            }.mapNotNull { it.await() }.toMap()
        }
        if (fetched.isNotEmpty()) {
            _playlistTrackIds.update { it + fetched }
        }
        return _playlistTrackIds.value
    }

    suspend fun addTrackToPlaylist(kind: Long, track: FfiTrack): Boolean {
        val uid = accountUid ?: throw IllegalStateException("Unauthorized")
        val added = api.addTrackToPlaylist(uid, kind, track)
        _playlistTrackIds.update { map ->
            val cur = map[kind] ?: emptySet()
            map + (kind to (cur + track.id))
        }
        if (added) {
            _ownPlaylistsList.update { list ->
                list.map { pl ->
                    if (pl.kind == kind) pl.copy(trackCount = ((pl.trackCount ?: 0U) + 1U)) else pl
                }
            }
        }
        return added
    }

    suspend fun removeTrackFromPlaylist(kind: Long, track: FfiTrack): Boolean {
        val uid = accountUid ?: throw IllegalStateException("Unauthorized")
        val removed = api.removeTrackFromPlaylist(uid, kind, track.id)
        _playlistTrackIds.update { map ->
            val cur = map[kind] ?: emptySet()
            map + (kind to (cur - track.id))
        }
        if (removed) {
            _ownPlaylistsList.update { list ->
                list.map { pl ->
                    if (pl.kind == kind && (pl.trackCount ?: 0U) > 0U) pl.copy(trackCount = pl.trackCount!! - 1U) else pl
                }
            }
        }
        return removed
    }

    suspend fun setPresave(albumId: String, add: Boolean) {
        val uid = accountUid ?: throw IllegalStateException("Unauthorized")
        api.setPresave(uid, albumId, add)
    }
}
