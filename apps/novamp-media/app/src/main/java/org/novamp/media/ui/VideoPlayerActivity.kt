package org.novamp.media.ui

import android.content.Context
import android.media.AudioManager
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.widget.Button
import android.widget.TextView
import androidx.annotation.OptIn
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.exoplayer.DefaultRenderersFactory
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.ui.PlayerView
import org.novamp.media.R
import org.novamp.media.data.PlaybackStore
import kotlin.math.abs

/**
 * Full-screen landscape video player preferring hardware decoding with safe software fallback.
 *
 * Includes playback speed controls (0.5x–2.0x), vertical drag gestures for brightness (left)
 * and volume (right), AND dedicated accessible +/- buttons for TalkBack / non-gesture users.
 */
class VideoPlayerActivity : AppCompatActivity() {
    private lateinit var store: PlaybackStore
    private lateinit var audioManager: AudioManager
    private lateinit var playerView: PlayerView
    private lateinit var tvError: TextView
    private lateinit var tvOverlay: TextView
    private lateinit var btnSpeed: Button

    private var player: ExoPlayer? = null
    private var mediaUriString: String = ""
    private var mediaMime: String = ""
    private var speedIndex = 2 // 1.0x

    private var touchStartX = 0f
    private var touchStartY = 0f
    private var draggingGesture = false
    private var brightnessLevel = 0.6f
    private val touchSlop by lazy { ViewConfiguration.get(this).scaledTouchSlop }

    private val overlayHandler = Handler(Looper.getMainLooper())
    private val hideOverlay = Runnable { tvOverlay.visibility = View.GONE }

    @OptIn(UnstableApi::class)
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_video_player)
        enterImmersiveMode()

        store = PlaybackStore(this)
        audioManager = getSystemService(Context.AUDIO_SERVICE) as AudioManager
        playerView = findViewById(R.id.playerView)
        tvError = findViewById(R.id.tvVideoError)
        tvOverlay = findViewById(R.id.tvGestureOverlay)
        btnSpeed = findViewById(R.id.btnSpeed)

        mediaUriString = intent.getStringExtra(EXTRA_URI).orEmpty()
        mediaMime = intent.getStringExtra(EXTRA_MIME).orEmpty()
        findViewById<TextView>(R.id.tvVideoTitle).text =
            intent.getStringExtra(EXTRA_TITLE).orEmpty().ifBlank { getString(R.string.app_name) }

        findViewById<Button>(R.id.btnVideoBack).setOnClickListener { finish() }
        btnSpeed.setOnClickListener { cyclePlaybackSpeed() }
        findViewById<Button>(R.id.btnBrightDown).setOnClickListener { adjustBrightness(-0.1f) }
        findViewById<Button>(R.id.btnBrightUp).setOnClickListener { adjustBrightness(0.1f) }
        findViewById<Button>(R.id.btnVolDown).setOnClickListener { adjustVolume(-1) }
        findViewById<Button>(R.id.btnVolUp).setOnClickListener { adjustVolume(1) }

        setupAccessibleGestures()
        initPlayer()
    }

    @OptIn(UnstableApi::class)
    private fun initPlayer() {
        if (mediaUriString.isBlank()) {
            tvError.text = getString(R.string.error_playback, "missing URI")
            tvError.visibility = View.VISIBLE
            return
        }

        val renderersFactory = DefaultRenderersFactory(this)
            .setExtensionRendererMode(DefaultRenderersFactory.EXTENSION_RENDERER_MODE_OFF)
            .setEnableDecoderFallback(true)

        val exo = ExoPlayer.Builder(this, renderersFactory)
            .setHandleAudioBecomingNoisy(true)
            .build()

        exo.addListener(
            object : Player.Listener {
                override fun onPlayerError(error: PlaybackException) {
                    val detail = mediaMime.ifBlank { error.errorCodeName }
                    tvError.text = getString(R.string.error_video_codec, detail)
                    tvError.visibility = View.VISIBLE
                }

                override fun onPlaybackStateChanged(playbackState: Int) {
                    if (playbackState == Player.STATE_ENDED) {
                        store.savePosition(mediaUriString, 0L, exo.duration.coerceAtLeast(0L))
                    }
                }
            },
        )

        val mediaItem = MediaItem.Builder()
            .setUri(Uri.parse(mediaUriString))
            .apply {
                if (mediaMime.isNotBlank()) setMimeType(mediaMime)
            }
            .build()

        val resumePos = store.getPosition(mediaUriString)
        exo.setMediaItem(mediaItem, resumePos)
        exo.prepare()
        exo.playWhenReady = true

        player = exo
        playerView.player = exo
    }

    private fun cyclePlaybackSpeed() {
        speedIndex = (speedIndex + 1) % SPEEDS.size
        val speed = SPEEDS[speedIndex]
        player?.setPlaybackSpeed(speed)
        val label = if (speed == speed.toInt().toFloat()) speed.toInt().toString() else speed.toString()
        btnSpeed.text = getString(R.string.action_speed_format, label)
    }

    private fun adjustBrightness(delta: Float) {
        brightnessLevel = (brightnessLevel + delta).coerceIn(0.05f, 1.0f)
        val lp = window.attributes
        lp.screenBrightness = brightnessLevel
        window.attributes = lp
        showOverlay(getString(R.string.brightness_overlay, (brightnessLevel * 100f).toInt()))
    }

    private fun adjustVolume(step: Int) {
        val max = audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC).coerceAtLeast(1)
        val cur = audioManager.getStreamVolume(AudioManager.STREAM_MUSIC)
        val next = (cur + step).coerceIn(0, max)
        audioManager.setStreamVolume(AudioManager.STREAM_MUSIC, next, 0)
        showOverlay(getString(R.string.volume_overlay, (next * 100) / max))
    }

    private fun setupAccessibleGestures() {
        playerView.setOnTouchListener { view, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    touchStartX = event.x
                    touchStartY = event.y
                    draggingGesture = false
                    false
                }

                MotionEvent.ACTION_MOVE -> {
                    val dy = touchStartY - event.y
                    val dx = event.x - touchStartX
                    if (!draggingGesture && abs(dy) > touchSlop * 2 && abs(dy) > abs(dx)) {
                        draggingGesture = true
                    }
                    if (draggingGesture && abs(dy) > touchSlop) {
                        val normalized = dy / view.height.coerceAtLeast(1).toFloat()
                        if (touchStartX < view.width / 2f) {
                            adjustBrightness(normalized)
                        } else {
                            val maxVol = audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC)
                            if (abs(normalized) >= 0.08f && maxVol > 0) {
                                adjustVolume(if (normalized > 0f) 1 else -1)
                                touchStartY = event.y
                            }
                        }
                        if (touchStartX < view.width / 2f) touchStartY = event.y
                        true
                    } else {
                        false
                    }
                }

                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    val consumed = draggingGesture
                    draggingGesture = false
                    consumed
                }

                else -> false
            }
        }
    }

    private fun showOverlay(text: String) {
        tvOverlay.text = text
        tvOverlay.visibility = View.VISIBLE
        overlayHandler.removeCallbacks(hideOverlay)
        overlayHandler.postDelayed(hideOverlay, 1_100L)
    }

    private fun enterImmersiveMode() {
        WindowCompat.setDecorFitsSystemWindows(window, false)
        val insets = WindowInsetsControllerCompat(window, window.decorView)
        insets.hide(WindowInsetsCompat.Type.systemBars())
        insets.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
    }

    override fun onPause() {
        super.onPause()
        player?.let { exo ->
            store.savePosition(
                mediaUriString,
                exo.currentPosition.coerceAtLeast(0L),
                exo.duration.coerceAtLeast(0L),
            )
            exo.pause()
        }
    }

    override fun onDestroy() {
        overlayHandler.removeCallbacks(hideOverlay)
        playerView.player = null
        player?.release()
        player = null
        super.onDestroy()
    }

    companion object {
        const val EXTRA_URI = "extra_uri"
        const val EXTRA_TITLE = "extra_title"
        const val EXTRA_MIME = "extra_mime"
        private val SPEEDS = floatArrayOf(0.5f, 0.75f, 1.0f, 1.25f, 1.5f, 2.0f)
    }
}
