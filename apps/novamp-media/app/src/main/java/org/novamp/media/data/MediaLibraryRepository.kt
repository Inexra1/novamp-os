package org.novamp.media.data

import android.content.ContentResolver
import android.content.ContentUris
import android.content.Context
import android.net.Uri
import android.provider.MediaStore
import android.provider.OpenableColumns
import org.novamp.media.model.MediaItemEntry
import org.novamp.media.model.MediaKind

/**
 * On-demand local media loader backed by Android 13 MediaStore and SAF document metadata.
 *
 * Strictly zero continuous background scanning and zero file copying.
 */
class MediaLibraryRepository(private val context: Context) {
    private val resolver: ContentResolver = context.contentResolver

    fun queryAudio(): List<MediaItemEntry> {
        val items = ArrayList<MediaItemEntry>()
        val projection = arrayOf(
            MediaStore.Audio.Media._ID,
            MediaStore.Audio.Media.TITLE,
            MediaStore.Audio.Media.ARTIST,
            MediaStore.Audio.Media.ALBUM,
            MediaStore.Audio.Media.ALBUM_ID,
            MediaStore.Audio.Media.DURATION,
            MediaStore.Audio.Media.MIME_TYPE,
            MediaStore.Audio.Media.SIZE,
        )
        val selection = "${MediaStore.Audio.Media.IS_MUSIC} != 0 OR ${MediaStore.Audio.Media.DURATION} > 0"
        val sort = "${MediaStore.Audio.Media.TITLE} COLLATE NOCASE ASC"
        val albumArtBase = Uri.parse("content://media/external/audio/albumart")

        resolver.query(
            MediaStore.Audio.Media.EXTERNAL_CONTENT_URI,
            projection,
            selection,
            null,
            sort,
        )?.use { cursor ->
            val idIdx = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media._ID)
            val titleIdx = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.TITLE)
            val artistIdx = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.ARTIST)
            val albumIdx = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.ALBUM)
            val albumIdIdx = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.ALBUM_ID)
            val durIdx = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.DURATION)
            val mimeIdx = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.MIME_TYPE)
            val sizeIdx = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.SIZE)

            while (cursor.moveToNext()) {
                val id = cursor.getLong(idIdx)
                val uri = ContentUris.withAppendedId(MediaStore.Audio.Media.EXTERNAL_CONTENT_URI, id)
                val albumId = cursor.getLong(albumIdIdx)
                val artUri = if (albumId > 0L) {
                    ContentUris.withAppendedId(albumArtBase, albumId).toString()
                } else {
                    null
                }
                items.add(
                    MediaItemEntry(
                        id = "audio:$id",
                        uriString = uri.toString(),
                        title = cursor.getString(titleIdx)?.takeIf { it.isNotBlank() } ?: "Audio $id",
                        artist = cursor.getString(artistIdx)?.takeIf { it.isNotBlank() } ?: "Unknown artist",
                        album = cursor.getString(albumIdx)?.takeIf { it.isNotBlank() } ?: "Unknown album",
                        durationMs = cursor.getLong(durIdx).coerceAtLeast(0L),
                        mimeType = cursor.getString(mimeIdx).orEmpty(),
                        kind = MediaKind.AUDIO,
                        sizeBytes = cursor.getLong(sizeIdx).coerceAtLeast(0L),
                        artworkUriString = artUri,
                    ),
                )
            }
        }
        return items
    }

    fun queryVideos(): List<MediaItemEntry> {
        val items = ArrayList<MediaItemEntry>()
        val projection = arrayOf(
            MediaStore.Video.Media._ID,
            MediaStore.Video.Media.TITLE,
            MediaStore.Video.Media.DURATION,
            MediaStore.Video.Media.MIME_TYPE,
            MediaStore.Video.Media.SIZE,
        )
        val sort = "${MediaStore.Video.Media.TITLE} COLLATE NOCASE ASC"

        resolver.query(
            MediaStore.Video.Media.EXTERNAL_CONTENT_URI,
            projection,
            null,
            null,
            sort,
        )?.use { cursor ->
            val idIdx = cursor.getColumnIndexOrThrow(MediaStore.Video.Media._ID)
            val titleIdx = cursor.getColumnIndexOrThrow(MediaStore.Video.Media.TITLE)
            val durIdx = cursor.getColumnIndexOrThrow(MediaStore.Video.Media.DURATION)
            val mimeIdx = cursor.getColumnIndexOrThrow(MediaStore.Video.Media.MIME_TYPE)
            val sizeIdx = cursor.getColumnIndexOrThrow(MediaStore.Video.Media.SIZE)

            while (cursor.moveToNext()) {
                val id = cursor.getLong(idIdx)
                val uri = ContentUris.withAppendedId(MediaStore.Video.Media.EXTERNAL_CONTENT_URI, id)
                items.add(
                    MediaItemEntry(
                        id = "video:$id",
                        uriString = uri.toString(),
                        title = cursor.getString(titleIdx)?.takeIf { it.isNotBlank() } ?: "Video $id",
                        artist = "",
                        album = "",
                        durationMs = cursor.getLong(durIdx).coerceAtLeast(0L),
                        mimeType = cursor.getString(mimeIdx).orEmpty(),
                        kind = MediaKind.VIDEO,
                        sizeBytes = cursor.getLong(sizeIdx).coerceAtLeast(0L),
                    ),
                )
            }
        }
        return items
    }

    /** Resolves minimal metadata for a single SAF / ACTION_VIEW document URI without copying it. */
    fun resolveDocumentUri(uri: Uri): MediaItemEntry {
        var displayName = uri.lastPathSegment?.substringAfterLast('/') ?: "Media file"
        var sizeBytes = 0L
        resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)
            ?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val nameIdx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    val sizeIdx = cursor.getColumnIndex(OpenableColumns.SIZE)
                    if (nameIdx >= 0) {
                        cursor.getString(nameIdx)?.takeIf { it.isNotBlank() }?.let { displayName = it }
                    }
                    if (sizeIdx >= 0 && !cursor.isNull(sizeIdx)) {
                        sizeBytes = cursor.getLong(sizeIdx).coerceAtLeast(0L)
                    }
                }
            }
        val mime = resolver.getType(uri).orEmpty()
        val ext = displayName.substringAfterLast('.', "").lowercase()
        val kind = if (mime.startsWith("video/") || ext in setOf("mp4", "m4v", "mkv", "webm")) {
            MediaKind.VIDEO
        } else {
            MediaKind.AUDIO
        }
        return MediaItemEntry(
            id = "saf:$uri",
            uriString = uri.toString(),
            title = displayName,
            artist = if (kind == MediaKind.AUDIO) "Opened file" else "",
            album = "",
            durationMs = 0L,
            mimeType = mime,
            kind = kind,
            sizeBytes = sizeBytes,
        )
    }
}
