package org.novamp.media.model

/** High-level media category displayed in separate tabs. */
enum class MediaKind {
    AUDIO,
    VIDEO,
}

/**
 * Immutable local media item discovered on demand from MediaStore or SAF.
 * Never copies or duplicates media files.
 */
data class MediaItemEntry(
    val id: String,
    val uriString: String,
    val title: String,
    val artist: String,
    val album: String,
    val durationMs: Long,
    val mimeType: String,
    val kind: MediaKind,
    val sizeBytes: Long,
    val artworkUriString: String? = null,
)
