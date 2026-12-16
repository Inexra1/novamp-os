package org.novamp.media.ui

import android.Manifest
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Bundle
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import com.google.android.material.tabs.TabLayout
import com.google.common.util.concurrent.ListenableFuture
import org.novamp.media.R
import org.novamp.media.data.MediaLibraryRepository
import org.novamp.media.data.PlaybackStore
import org.novamp.media.data.PlaylistRecord
import org.novamp.media.model.MediaItemEntry
import org.novamp.media.model.MediaKind
import org.novamp.media.playback.NovampPlaybackService
import java.util.concurrent.Executors

class MainActivity : AppCompatActivity() {
    private enum class LibraryTab { HOME, MUSIC, VIDEOS, PLAYLISTS, QUEUE }

    private lateinit var repository: MediaLibraryRepository
    private lateinit var store: PlaybackStore
    private val ioExecutor = Executors.newSingleThreadExecutor()

    private lateinit var tabLayout: TabLayout
    private lateinit var rvMedia: RecyclerView
    private lateinit var tvEmpty: TextView
    private lateinit var btnGrant: Button
    private lateinit var actionBarPlaylists: LinearLayout
    private lateinit var miniPlayerBar: LinearLayout
    private lateinit var tvMiniTitle: TextView
    private lateinit var tvMiniSubtitle: TextView
    private lateinit var btnMiniPlayPause: ImageButton

    private lateinit var mediaAdapter: MediaListAdapter
    private lateinit var playlistAdapter: PlaylistListAdapter

    private var currentTab = LibraryTab.HOME
    private var audioItems: List<MediaItemEntry> = emptyList()
    private var videoItems: List<MediaItemEntry> = emptyList()
    private var allItemsByUri: Map<String, MediaItemEntry> = emptyMap()

    private var controllerFuture: ListenableFuture<MediaController>? = null
    private var controller: MediaController? = null

    private val permissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions(),
    ) {
        if (hasMediaPermission()) {
            loadLibraryOnDemand()
        } else {
            renderTab()
        }
    }

    private val openDocLauncher = registerForActivityResult(
        ActivityResultContracts.OpenDocument(),
    ) { uri: Uri? ->
        if (uri != null) {
            try {
                contentResolver.takePersistableUriPermission(
                    uri,
                    Intent.FLAG_GRANT_READ_URI_PERMISSION,
                )
            } catch (_: SecurityException) {
                // Non-persistable URI still playable for this session.
            }
            handleExternalUri(uri)
        }
    }

    private val playerListener = object : Player.Listener {
        override fun onMediaItemTransition(mediaItem: MediaItem?, reason: Int) {
            updateMiniPlayer()
            if (currentTab == LibraryTab.QUEUE) renderTab()
        }

        override fun onIsPlayingChanged(isPlaying: Boolean) {
            updateMiniPlayer()
        }

        override fun onTimelineChanged(timeline: androidx.media3.common.Timeline, reason: Int) {
            if (currentTab == LibraryTab.QUEUE) renderTab()
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        repository = MediaLibraryRepository(this)
        store = PlaybackStore(this)

        tabLayout = findViewById(R.id.tabLayout)
        rvMedia = findViewById(R.id.rvMedia)
        tvEmpty = findViewById(R.id.tvEmptyState)
        btnGrant = findViewById(R.id.btnGrantPermission)
        actionBarPlaylists = findViewById(R.id.actionBarPlaylists)
        miniPlayerBar = findViewById(R.id.miniPlayerBar)
        tvMiniTitle = findViewById(R.id.tvMiniTitle)
        tvMiniSubtitle = findViewById(R.id.tvMiniSubtitle)
        btnMiniPlayPause = findViewById(R.id.btnMiniPlayPause)

        rvMedia.layoutManager = LinearLayoutManager(this)
        mediaAdapter = MediaListAdapter(
            onClick = { entry, index -> onMediaEntryClicked(entry, index) },
            onLongClick = { entry -> showMediaOptionsDialog(entry) },
        )
        playlistAdapter = PlaylistListAdapter(
            onClick = { playlist -> showPlaylistEntriesDialog(playlist) },
            onLongClick = { playlist -> confirmDeletePlaylist(playlist) },
        )
        rvMedia.adapter = mediaAdapter

        setupTabs()
        findViewById<Button>(R.id.btnRefresh).setOnClickListener { loadLibraryOnDemand() }
        findViewById<Button>(R.id.btnOpenFile).setOnClickListener {
            openDocLauncher.launch(arrayOf("audio/*", "video/*"))
        }
        findViewById<Button>(R.id.btnNewPlaylist).setOnClickListener { showCreatePlaylistDialog() }
        btnGrant.setOnClickListener { requestMediaPermissions() }

        miniPlayerBar.setOnClickListener {
            startActivity(Intent(this, NowPlayingActivity::class.java))
        }
        btnMiniPlayPause.setOnClickListener {
            val c = controller ?: return@setOnClickListener
            if (c.isPlaying) c.pause() else c.play()
        }

        if (hasMediaPermission()) {
            loadLibraryOnDemand()
        } else {
            renderTab()
        }

        if (intent?.action == Intent.ACTION_VIEW) {
            intent.data?.let { handleExternalUri(it) }
        }
    }

    override fun onStart() {
        super.onStart()
        val token = SessionToken(this, ComponentName(this, NovampPlaybackService::class.java))
        val future = MediaController.Builder(this, token).buildAsync()
        controllerFuture = future
        future.addListener(
            {
                controller = runCatching { future.get() }.getOrNull()
                controller?.addListener(playerListener)
                updateMiniPlayer()
                if (currentTab == LibraryTab.QUEUE) renderTab()
            },
            ContextCompat.getMainExecutor(this),
        )
    }

    override fun onResume() {
        super.onResume()
        renderTab()
    }

    override fun onStop() {
        controller?.removeListener(playerListener)
        controllerFuture?.let { MediaController.releaseFuture(it) }
        controllerFuture = null
        controller = null
        super.onStop()
    }

    override fun onDestroy() {
        ioExecutor.shutdownNow()
        super.onDestroy()
    }

    override fun onNewIntent(intent: Intent?) {
        super.onNewIntent(intent)
        if (intent?.action == Intent.ACTION_VIEW) {
            intent.data?.let { handleExternalUri(it) }
        }
    }

    private fun setupTabs() {
        listOf(
            R.string.tab_home,
            R.string.tab_music,
            R.string.tab_videos,
            R.string.tab_playlists,
            R.string.tab_queue,
        ).forEach { titleRes ->
            tabLayout.addTab(tabLayout.newTab().setText(titleRes))
        }

        tabLayout.addOnTabSelectedListener(
            object : TabLayout.OnTabSelectedListener {
                override fun onTabSelected(tab: TabLayout.Tab) {
                    currentTab = LibraryTab.values()[tab.position]
                    renderTab()
                }

                override fun onTabUnselected(tab: TabLayout.Tab) = Unit
                override fun onTabReselected(tab: TabLayout.Tab) = Unit
            },
        )
    }

    private fun hasMediaPermission(): Boolean =
        ContextCompat.checkSelfPermission(this, Manifest.permission.READ_MEDIA_AUDIO) ==
            PackageManager.PERMISSION_GRANTED ||
            ContextCompat.checkSelfPermission(this, Manifest.permission.READ_MEDIA_VIDEO) ==
            PackageManager.PERMISSION_GRANTED

    private fun requestMediaPermissions() {
        permissionLauncher.launch(
            arrayOf(
                Manifest.permission.READ_MEDIA_AUDIO,
                Manifest.permission.READ_MEDIA_VIDEO,
                Manifest.permission.POST_NOTIFICATIONS,
            ),
        )
    }

    private fun loadLibraryOnDemand() {
        if (!hasMediaPermission()) {
            renderTab()
            return
        }
        ioExecutor.execute {
            val audio = runCatching { repository.queryAudio() }.getOrDefault(emptyList())
            val video = runCatching { repository.queryVideos() }.getOrDefault(emptyList())
            val map = LinkedHashMap<String, MediaItemEntry>(audio.size + video.size)
            audio.forEach { map[it.uriString] = it }
            video.forEach { map[it.uriString] = it }
            runOnUiThread {
                audioItems = audio
                videoItems = video
                allItemsByUri = map
                renderTab()
            }
        }
    }

    private fun renderTab() {
        val permitted = hasMediaPermission()
        btnGrant.visibility = if (!permitted && currentTab in setOf(LibraryTab.HOME, LibraryTab.MUSIC, LibraryTab.VIDEOS)) {
            View.VISIBLE
        } else {
            View.GONE
        }
        actionBarPlaylists.visibility = if (currentTab == LibraryTab.PLAYLISTS) View.VISIBLE else View.GONE

        when (currentTab) {
            LibraryTab.HOME -> {
                rvMedia.adapter = mediaAdapter
                val recent = store.getRecentUris().mapNotNull { allItemsByUri[it] }
                mediaAdapter.submit(recent)
                showEmptyIf(
                    recent.isEmpty(),
                    if (!permitted) getString(R.string.empty_permission) else getString(R.string.empty_recent),
                )
            }

            LibraryTab.MUSIC -> {
                rvMedia.adapter = mediaAdapter
                mediaAdapter.submit(audioItems)
                showEmptyIf(
                    audioItems.isEmpty(),
                    if (!permitted) getString(R.string.empty_permission) else getString(R.string.empty_library),
                )
            }

            LibraryTab.VIDEOS -> {
                rvMedia.adapter = mediaAdapter
                mediaAdapter.submit(videoItems)
                showEmptyIf(
                    videoItems.isEmpty(),
                    if (!permitted) getString(R.string.empty_permission) else getString(R.string.empty_library),
                )
            }

            LibraryTab.PLAYLISTS -> {
                rvMedia.adapter = playlistAdapter
                val playlists = store.getPlaylists()
                playlistAdapter.submit(playlists)
                showEmptyIf(playlists.isEmpty(), getString(R.string.empty_playlists))
            }

            LibraryTab.QUEUE -> {
                rvMedia.adapter = mediaAdapter
                val queueEntries = readCurrentQueue()
                mediaAdapter.submit(queueEntries)
                showEmptyIf(queueEntries.isEmpty(), getString(R.string.empty_queue))
            }
        }
    }

    private fun showEmptyIf(isEmpty: Boolean, message: String) {
        tvEmpty.text = message
        tvEmpty.visibility = if (isEmpty) View.VISIBLE else View.GONE
    }

    private fun readCurrentQueue(): List<MediaItemEntry> {
        val c = controller ?: return emptyList()
        val out = ArrayList<MediaItemEntry>(c.mediaItemCount)
        for (i in 0 until c.mediaItemCount) {
            val item = c.getMediaItemAt(i)
            val uri = item.localConfiguration?.uri?.toString().orEmpty()
            val mapped = allItemsByUri[uri]
            out.add(
                mapped ?: MediaItemEntry(
                    id = item.mediaId.ifEmpty { "queue:$i" },
                    uriString = uri,
                    title = item.mediaMetadata.title?.toString() ?: "Track ${i + 1}",
                    artist = item.mediaMetadata.artist?.toString().orEmpty(),
                    album = item.mediaMetadata.albumTitle?.toString().orEmpty(),
                    durationMs = 0L,
                    mimeType = item.localConfiguration?.mimeType.orEmpty(),
                    kind = MediaKind.AUDIO,
                    sizeBytes = 0L,
                ),
            )
        }
        return out
    }

    private fun onMediaEntryClicked(entry: MediaItemEntry, index: Int) {
        if (entry.kind == MediaKind.VIDEO) {
            store.recordRecent(entry.uriString)
            launchVideoPlayer(entry)
            return
        }

        if (currentTab == LibraryTab.QUEUE) {
            controller?.seekTo(index, 0L)
            controller?.play()
            startActivity(Intent(this, NowPlayingActivity::class.java))
            return
        }

        val list = when (currentTab) {
            LibraryTab.MUSIC -> audioItems
            LibraryTab.HOME -> store.getRecentUris().mapNotNull { allItemsByUri[it] }.filter { it.kind == MediaKind.AUDIO }
            else -> listOf(entry)
        }
        val startIdx = list.indexOfFirst { it.uriString == entry.uriString }.coerceAtLeast(0)
        playAudioQueue(if (list.isEmpty()) listOf(entry) else list, startIdx)
    }

    private fun playAudioQueue(entries: List<MediaItemEntry>, startIndex: Int) {
        val c = controller
        if (c == null) {
            Toast.makeText(this, "Playback service starting; tap again.", Toast.LENGTH_SHORT).show()
            return
        }
        val mediaItems = entries.map { entry ->
            MediaItem.Builder()
                .setMediaId(entry.id)
                .setUri(Uri.parse(entry.uriString))
                .apply {
                    if (entry.mimeType.isNotBlank()) setMimeType(entry.mimeType)
                }
                .setMediaMetadata(
                    MediaMetadata.Builder()
                        .setTitle(entry.title)
                        .setArtist(entry.artist)
                        .setAlbumTitle(entry.album)
                        .apply {
                            entry.artworkUriString?.let { setArtworkUri(Uri.parse(it)) }
                        }
                        .build(),
                )
                .build()
        }
        val chosen = entries[startIndex]
        val resumePos = store.getPosition(chosen.uriString)
        store.recordRecent(chosen.uriString)
        c.setMediaItems(mediaItems, startIndex, resumePos)
        c.prepare()
        c.play()
        startActivity(Intent(this, NowPlayingActivity::class.java))
    }

    private fun launchVideoPlayer(entry: MediaItemEntry) {
        val intent = Intent(this, VideoPlayerActivity::class.java).apply {
            putExtra(VideoPlayerActivity.EXTRA_URI, entry.uriString)
            putExtra(VideoPlayerActivity.EXTRA_TITLE, entry.title)
            putExtra(VideoPlayerActivity.EXTRA_MIME, entry.mimeType)
        }
        startActivity(intent)
    }

    private fun handleExternalUri(uri: Uri) {
        ioExecutor.execute {
            val entry = repository.resolveDocumentUri(uri)
            runOnUiThread {
                store.recordRecent(entry.uriString)
                if (entry.kind == MediaKind.VIDEO) {
                    launchVideoPlayer(entry)
                } else {
                    playAudioQueue(listOf(entry), 0)
                }
            }
        }
    }

    private fun updateMiniPlayer() {
        val c = controller
        val item = c?.currentMediaItem
        if (c == null || item == null) {
            miniPlayerBar.visibility = View.GONE
            return
        }
        miniPlayerBar.visibility = View.VISIBLE
        tvMiniTitle.text = item.mediaMetadata.title ?: getString(R.string.app_name)
        tvMiniSubtitle.text = item.mediaMetadata.artist ?: ""
        btnMiniPlayPause.setImageResource(if (c.isPlaying) R.drawable.ic_pause else R.drawable.ic_play)
        btnMiniPlayPause.contentDescription =
            getString(if (c.isPlaying) R.string.action_pause else R.string.action_play)
    }

    private fun showMediaOptionsDialog(entry: MediaItemEntry) {
        val choices = arrayOf(getString(R.string.dialog_play_now), getString(R.string.dialog_add_to_playlist))
        AlertDialog.Builder(this)
            .setTitle(entry.title)
            .setItems(choices) { _, which ->
                when (which) {
                    0 -> onMediaEntryClicked(entry, 0)
                    1 -> showAddToPlaylistDialog(entry)
                }
            }
            .show()
    }

    private fun showCreatePlaylistDialog() {
        val input = EditText(this).apply {
            hint = getString(R.string.dialog_playlist_name_hint)
        }
        AlertDialog.Builder(this)
            .setTitle(R.string.action_new_playlist)
            .setView(input)
            .setPositiveButton(R.string.dialog_create) { _, _ ->
                if (store.createPlaylist(input.text?.toString().orEmpty()) != null) {
                    renderTab()
                }
            }
            .setNegativeButton(R.string.dialog_cancel, null)
            .show()
    }

    private fun showAddToPlaylistDialog(entry: MediaItemEntry) {
        val playlists = store.getPlaylists()
        if (playlists.isEmpty()) {
            Toast.makeText(this, R.string.error_no_playlists, Toast.LENGTH_SHORT).show()
            return
        }
        val names = playlists.map { it.name }.toTypedArray()
        AlertDialog.Builder(this)
            .setTitle(R.string.dialog_add_to_playlist)
            .setItems(names) { _, which ->
                store.addUriToPlaylist(playlists[which].id, entry.uriString)
                if (currentTab == LibraryTab.PLAYLISTS) renderTab()
            }
            .show()
    }

    private fun showPlaylistEntriesDialog(playlist: PlaylistRecord) {
        val entries = playlist.uris.mapNotNull { allItemsByUri[it] }
        if (entries.isEmpty()) {
            Toast.makeText(this, R.string.empty_library, Toast.LENGTH_SHORT).show()
            return
        }
        val names = entries.map { it.title }.toTypedArray()
        AlertDialog.Builder(this)
            .setTitle(playlist.name)
            .setItems(names) { _, idx ->
                val chosen = entries[idx]
                if (chosen.kind == MediaKind.VIDEO) {
                    launchVideoPlayer(chosen)
                } else {
                    playAudioQueue(entries.filter { it.kind == MediaKind.AUDIO }, 0)
                }
            }
            .setNeutralButton(R.string.dialog_delete) { _, _ ->
                confirmDeletePlaylist(playlist)
            }
            .setNegativeButton(R.string.dialog_cancel, null)
            .show()
    }

    private fun confirmDeletePlaylist(playlist: PlaylistRecord) {
        AlertDialog.Builder(this)
            .setTitle(R.string.dialog_delete)
            .setMessage(playlist.name)
            .setPositiveButton(R.string.dialog_delete) { _, _ ->
                store.deletePlaylist(playlist.id)
                renderTab()
            }
            .setNegativeButton(R.string.dialog_cancel, null)
            .show()
    }
}
