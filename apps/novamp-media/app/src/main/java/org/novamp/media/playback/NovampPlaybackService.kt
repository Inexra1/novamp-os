package org.novamp.media.playback

import android.content.Intent
import androidx.annotation.OptIn
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.exoplayer.DefaultRenderersFactory
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import org.novamp.media.data.PlaybackStore

/**
 * Background audio playback service backed by AndroidX Media3 MediaSessionService.
 *
 * Automatically exposes notification & lock-screen transport controls on Android 13,
 * handles audio focus and headphone-unplug events, prefers hardware decoding with safe
 * software fallback, and persists resume positions when items stop or complete.
 */
class NovampPlaybackService : MediaSessionService() {
    private var mediaSession: MediaSession? = null
    private lateinit var store: PlaybackStore

    @OptIn(UnstableApi::class)
    override fun onCreate() {
        super.onCreate()
        store = PlaybackStore(this)

        val renderersFactory = DefaultRenderersFactory(this)
            .setExtensionRendererMode(DefaultRenderersFactory.EXTENSION_RENDERER_MODE_OFF)
            .setEnableDecoderFallback(true)

        val audioAttributes = AudioAttributes.Builder()
            .setUsage(C.USAGE_MEDIA)
            .setContentType(C.AUDIO_CONTENT_TYPE_MUSIC)
            .build()

        val player = ExoPlayer.Builder(this, renderersFactory)
            .setAudioAttributes(audioAttributes, /* handleAudioFocus = */ true)
            .setHandleAudioBecomingNoisy(true)
            .build()

        player.addListener(
            object : Player.Listener {
                override fun onIsPlayingChanged(isPlaying: Boolean) {
                    if (!isPlaying) {
                        persistCurrentPosition(player)
                    }
                }

                override fun onPlaybackStateChanged(playbackState: Int) {
                    if (playbackState == Player.STATE_ENDED) {
                        val uri = player.currentMediaItem?.localConfiguration?.uri?.toString()
                        if (!uri.isNullOrEmpty()) {
                            store.savePosition(uri, 0L, player.duration.coerceAtLeast(0L))
                        }
                    }
                }

                override fun onPlayerError(error: PlaybackException) {
                    persistCurrentPosition(player)
                }
            },
        )

        mediaSession = MediaSession.Builder(this, player).build()
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? =
        mediaSession

    override fun onTaskRemoved(rootIntent: Intent?) {
        val player = mediaSession?.player
        if (player != null) {
            persistCurrentPosition(player)
            if (!player.playWhenReady || player.mediaItemCount == 0) {
                stopSelf()
            }
        }
    }

    override fun onDestroy() {
        mediaSession?.run {
            persistCurrentPosition(player)
            player.release()
            release()
            mediaSession = null
        }
        super.onDestroy()
    }

    private fun persistCurrentPosition(player: Player) {
        val uri = player.currentMediaItem?.localConfiguration?.uri?.toString() ?: return
        store.savePosition(
            uri = uri,
            positionMs = player.currentPosition.coerceAtLeast(0L),
            durationMs = player.duration.coerceAtLeast(0L),
        )
    }
}
