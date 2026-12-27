package io.github.orphytype.glint.media

import android.app.PendingIntent
import android.content.Intent
import android.net.Uri
import android.os.Looper
import androidx.annotation.OptIn
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.common.SimpleBasePlayer
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture
import io.github.orphytype.glint.GlintApp
import io.github.orphytype.glint.MainActivity
import io.github.orphytype.glint.core.GlintController
import io.github.orphytype.glint.model.FfiPlaybackState
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch

@OptIn(UnstableApi::class)
class GlintMediaService : MediaSessionService() {

    private val serviceScope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private var session: MediaSession? = null
    private var stateJob: Job? = null

    private val controller: GlintController
        get() = (application as GlintApp).controller

    override fun onCreate() {
        super.onCreate()
        val player = GlintSessionPlayer(
            looper = Looper.getMainLooper(),
            onPlay = { controller.play() },
            onPause = { controller.pause() },
            onNext = { controller.next() },
            onPrev = { controller.prev() },
            onSeek = { ms -> controller.seekMs(ms) },
            onStop = { controller.stopPlayback() },
        )

        val launchIntent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        val sessionActivity = PendingIntent.getActivity(
            this,
            0,
            launchIntent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        session = MediaSession.Builder(this, player)
            .setId("GlintMediaSession")
            .setSessionActivity(sessionActivity)
            .build()

        stateJob = serviceScope.launch {
            launch {
                controller.playback.collect { st ->
                    player.pushState(st, controller.positionMs.value)
                }
            }
            launch {
                controller.positionMs.collect { posMs ->
                    player.pushPositionTick(posMs)
                }
            }
        }
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = session

    override fun onDestroy() {
        stateJob?.cancel()
        session?.release()
        session = null
        serviceScope.cancel()
        super.onDestroy()
    }

    private class GlintSessionPlayer(
        looper: Looper,
        private val onPlay: () -> Unit,
        private val onPause: () -> Unit,
        private val onNext: () -> Unit,
        private val onPrev: () -> Unit,
        private val onSeek: (Long) -> Unit,
        private val onStop: () -> Unit,
    ) : SimpleBasePlayer(looper) {

        private var latest: FfiPlaybackState? = null
        private var lastTrackId: String? = null
        private var lastPlaying: Boolean = false
        private var lastLoading: Boolean = false
        private var lastCanNext: Boolean = false
        private var lastDurationMs: Long = -1L
        private var lastSyncPosMs: Long = 0L
        private var lastSyncAtMs: Long = 0L

        fun pushState(state: FfiPlaybackState, posMs: Long) {
            latest = state
            val now = android.os.SystemClock.elapsedRealtime()
            val trackId = state.current?.id
            val durMs = state.durationMs.toLong()
            val expectedPos = if (lastPlaying && !lastLoading) lastSyncPosMs + (now - lastSyncAtMs) else lastSyncPosMs
            val drifted = kotlin.math.abs(posMs - expectedPos) > 1500L
            val changed = trackId != lastTrackId ||
                state.playing != lastPlaying ||
                state.loading != lastLoading ||
                state.canNext != lastCanNext ||
                durMs != lastDurationMs ||
                drifted
            if (changed) {
                lastTrackId = trackId
                lastPlaying = state.playing
                lastLoading = state.loading
                lastCanNext = state.canNext
                lastDurationMs = durMs
                lastSyncPosMs = posMs
                lastSyncAtMs = now
                invalidateState()
            }
        }

        fun pushPositionTick(posMs: Long) {
            if (latest == null) return
            val now = android.os.SystemClock.elapsedRealtime()
            val expectedPos = if (lastPlaying && !lastLoading) lastSyncPosMs + (now - lastSyncAtMs) else lastSyncPosMs
            if (kotlin.math.abs(posMs - expectedPos) > 1500L) {
                lastSyncPosMs = posMs
                lastSyncAtMs = now
                invalidateState()
            }
        }

        override fun getState(): State {
            val st = latest
            val track = st?.current
            val commands = Player.Commands.Builder()
                .addAll(
                    Player.COMMAND_PLAY_PAUSE,
                    Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM,
                    Player.COMMAND_SEEK_TO_PREVIOUS,
                    Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM,
                    Player.COMMAND_STOP,
                    Player.COMMAND_GET_CURRENT_MEDIA_ITEM,
                    Player.COMMAND_GET_METADATA,
                )
                .apply {
                    if (st?.canNext == true) {
                        add(Player.COMMAND_SEEK_TO_NEXT)
                        add(Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM)
                    }
                }
                .build()

            if (track == null) {
                return State.Builder()
                    .setAvailableCommands(commands)
                    .setPlaybackState(Player.STATE_IDLE)
                    .setPlayWhenReady(false, Player.PLAY_WHEN_READY_CHANGE_REASON_USER_REQUEST)
                    .build()
            }

            val meta = MediaMetadata.Builder()
                .setTitle(track.fullTitle)
                .setArtist(track.artistsLine)
                .setAlbumTitle(track.albumTitle ?: "")
                .apply { track.coverUrl?.let { setArtworkUri(Uri.parse(it)) } }
                .build()

            val item = MediaItemData.Builder(track.id)
                .setMediaItem(
                    MediaItem.Builder()
                        .setMediaId(track.id)
                        .setMediaMetadata(meta)
                        .build(),
                )
                .setMediaMetadata(meta)
                .setDurationUs(if (st.durationMs > 0u) st.durationMs.toLong() * 1000L else C.TIME_UNSET)
                .build()

            return State.Builder()
                .setAvailableCommands(commands)
                .setPlaylist(listOf(item))
                .setCurrentMediaItemIndex(0)
                .setPlaybackState(if (st.loading) Player.STATE_BUFFERING else Player.STATE_READY)
                .setPlayWhenReady(st.playing, Player.PLAY_WHEN_READY_CHANGE_REASON_USER_REQUEST)
                .setContentPositionMs(lastSyncPosMs)
                .build()
        }

        override fun handleSetPlayWhenReady(playWhenReady: Boolean): ListenableFuture<*> {
            if (playWhenReady) onPlay() else onPause()
            return Futures.immediateVoidFuture()
        }

        override fun handleSeek(mediaItemIndex: Int, positionMs: Long, seekCommand: Int): ListenableFuture<*> {
            when (seekCommand) {
                Player.COMMAND_SEEK_TO_NEXT,
                Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM -> onNext()

                Player.COMMAND_SEEK_TO_PREVIOUS,
                Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM -> onPrev()

                else -> if (positionMs != C.TIME_UNSET) onSeek(positionMs)
            }
            return Futures.immediateVoidFuture()
        }

        override fun handleStop(): ListenableFuture<*> {
            onStop()
            return Futures.immediateVoidFuture()
        }
    }
}
