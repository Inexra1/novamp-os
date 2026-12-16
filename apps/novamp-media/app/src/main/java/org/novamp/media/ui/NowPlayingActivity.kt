package org.novamp.media.ui

import android.content.ComponentName
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.View
import android.widget.Button
import android.widget.ImageButton
import android.widget.ImageView
import android.widget.SeekBar
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.google.common.util.concurrent.ListenableFuture
import org.novamp.media.R
import org.novamp.media.data.PlaybackStore
import org.novamp.media.model.FormatSupport
import org.novamp.media.playback.NovampPlaybackService

class NowPlayingActivity : AppCompatActivity() {
    private lateinit var store: PlaybackStore
    private lateinit var ivArt: ImageView
    private lateinit var tvTitle: TextView
    private lateinit var tvArtist: TextView
    private lateinit var tvFormatBadge: TextView
    private lateinit var tvError: TextView
    private lateinit var tvElapsed: TextView
    private lateinit var tvDuration: TextView
    private lateinit var seekBar: SeekBar
    private lateinit var btnPlayPause: ImageButton

    private var controllerFuture: ListenableFuture<MediaController>? = null
    private var controller: MediaController? = null
    private var userSeeking = false

    private val uiHandler = Handler(Looper.getMainLooper())
    private val progressTicker = object : Runnable {
        override fun run() {
            updateProgress()
            if (controller?.isPlaying == true) {
                uiHandler.postDelayed(this, 500L)
            }
        }
    }

    private val listener = object : Player.Listener {
        override fun onMediaItemTransition(mediaItem: MediaItem?, reason: Int) {
            tvError.visibility = View.GONE
            bindCurrentItem()
        }

        override fun onIsPlayingChanged(isPlaying: Boolean) {
            updatePlayButton(isPlaying)
            uiHandler.removeCallbacks(progressTicker)
            if (isPlaying) uiHandler.post(progressTicker)
        }

        override fun onPlaybackStateChanged(playbackState: Int) {
            updateProgress()
        }

        override fun onPlayerError(error: PlaybackException) {
            tvError.text = getString(R.string.error_playback, error.errorCodeName)
            tvError.visibility = View.VISIBLE
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_now_playing)

        store = PlaybackStore(this)
        ivArt = findViewById(R.id.ivAlbumArt)
        tvTitle = findViewById(R.id.tvTrackTitle)
        tvArtist = findViewById(R.id.tvTrackArtist)
        tvFormatBadge = findViewById(R.id.tvFormatBadge)
        tvError = findViewById(R.id.tvErrorBanner)
        tvElapsed = findViewById(R.id.tvElapsed)
        tvDuration = findViewById(R.id.tvDuration)
        seekBar = findViewById(R.id.seekBar)
        btnPlayPause = findViewById(R.id.btnPlayPause)

        findViewById<Button>(R.id.btnBack).setOnClickListener { finish() }
        btnPlayPause.setOnClickListener {
            val c = controller ?: return@setOnClickListener
            if (c.isPlaying) c.pause() else c.play()
        }
        findViewById<ImageButton>(R.id.btnPrev).setOnClickListener { controller?.seekToPreviousMediaItem() }
        findViewById<ImageButton>(R.id.btnNext).setOnClickListener { controller?.seekToNextMediaItem() }
        findViewById<ImageButton>(R.id.btnStop).setOnClickListener {
            val c = controller ?: return@setOnClickListener
            val uri = c.currentMediaItem?.localConfiguration?.uri?.toString()
            if (!uri.isNullOrEmpty()) {
                store.savePosition(uri, c.currentPosition.coerceAtLeast(0L), c.duration.coerceAtLeast(0L))
            }
            c.pause()
            c.seekTo(0L)
            updateProgress()
        }

        seekBar.setOnSeekBarChangeListener(
            object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(sb: SeekBar, progress: Int, fromUser: Boolean) {
                    if (fromUser) tvElapsed.text = FormatSupport.formatDurationMs(progress.toLong())
                }

                override fun onStartTrackingTouch(sb: SeekBar) {
                    userSeeking = true
                }

                override fun onStopTrackingTouch(sb: SeekBar) {
                    userSeeking = false
                    controller?.seekTo(sb.progress.toLong())
                }
            },
        )
    }

    override fun onStart() {
        super.onStart()
        val token = SessionToken(this, ComponentName(this, NovampPlaybackService::class.java))
        val future = MediaController.Builder(this, token).buildAsync()
        controllerFuture = future
        future.addListener(
            {
                controller = runCatching { future.get() }.getOrNull()
                controller?.addListener(listener)
                bindCurrentItem()
                updatePlayButton(controller?.isPlaying == true)
                updateProgress()
                if (controller?.isPlaying == true) uiHandler.post(progressTicker)
            },
            ContextCompat.getMainExecutor(this),
        )
    }

    override fun onStop() {
        uiHandler.removeCallbacks(progressTicker)
        controller?.let { c ->
            val uri = c.currentMediaItem?.localConfiguration?.uri?.toString()
            if (!uri.isNullOrEmpty()) {
                store.savePosition(uri, c.currentPosition.coerceAtLeast(0L), c.duration.coerceAtLeast(0L))
            }
            c.removeListener(listener)
        }
        controllerFuture?.let { MediaController.releaseFuture(it) }
        controllerFuture = null
        controller = null
        super.onStop()
    }

    private fun bindCurrentItem() {
        val item = controller?.currentMediaItem ?: return
        val meta = item.mediaMetadata
        tvTitle.text = meta.title ?: getString(R.string.app_name)
        tvArtist.text = meta.artist ?: getString(R.string.unknown_artist)
        val mime = item.localConfiguration?.mimeType
        val assessment = FormatSupport.assess(mime, meta.title?.toString())
        tvFormatBadge.text = "${assessment.shortLabel} · HW/SW fallback"

        val artUri = meta.artworkUri
        if (artUri != null) {
            ivArt.setImageURI(artUri)
            if (ivArt.drawable == null) ivArt.setImageResource(R.drawable.ic_music)
        } else {
            ivArt.setImageResource(R.drawable.ic_music)
        }
    }

    private fun updatePlayButton(isPlaying: Boolean) {
        btnPlayPause.setImageResource(if (isPlaying) R.drawable.ic_pause else R.drawable.ic_play)
        btnPlayPause.contentDescription =
            getString(if (isPlaying) R.string.action_pause else R.string.action_play)
    }

    private fun updateProgress() {
        val c = controller ?: return
        val duration = c.duration.coerceAtLeast(0L)
        val position = c.currentPosition.coerceAtLeast(0L)
        tvDuration.text = FormatSupport.formatDurationMs(duration)
        if (!userSeeking) {
            seekBar.max = duration.coerceAtLeast(1L).coerceAtMost(Int.MAX_VALUE.toLong()).toInt()
            seekBar.progress = position.coerceAtMost(seekBar.max.toLong()).toInt()
            tvElapsed.text = FormatSupport.formatDurationMs(position)
        }
    }
}
