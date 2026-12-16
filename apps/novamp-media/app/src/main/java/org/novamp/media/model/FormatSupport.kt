package org.novamp.media.model

/**
 * Format & container classification for Novamp Media Player.
 *
 * Explicit honesty rule: MP4 is a *container*, never a guarantee of universal playback.
 * Actual decoding depends on the elementary audio/video codecs inside the file and the
 * device's available MediaCodec hardware/software decoders.
 */
enum class SupportTier {
    SUPPORTED_AUDIO,
    CONTAINER_CODEC_DEPENDENT,
    CONDITIONAL_SUPPORT,
    UNKNOWN,
}

data class FormatAssessment(
    val tier: SupportTier,
    val shortLabel: String,
    val explanation: String,
    val isContainerOnly: Boolean = false,
)

object FormatSupport {
    private val supportedAudioMimes = setOf(
        "audio/mpeg",
        "audio/mp3",
        "audio/aac",
        "audio/mp4a-latm",
        "audio/x-m4a",
        "audio/flac",
        "audio/x-flac",
        "audio/wav",
        "audio/x-wav",
        "audio/wave",
    )

    fun assess(mimeType: String?, fileName: String? = null): FormatAssessment {
        val mime = mimeType?.trim()?.lowercase().orEmpty()
        val ext = fileName?.substringAfterLast('.', "")?.trim()?.lowercase().orEmpty()

        return when {
            mime in supportedAudioMimes || ext in setOf("mp3", "aac", "m4a", "flac", "wav") -> {
                val label = when {
                    mime.contains("flac") || ext == "flac" -> "FLAC"
                    mime.contains("wav") || mime.contains("wave") || ext == "wav" -> "WAV"
                    mime.contains("aac") || mime.contains("mp4a") || ext in setOf("aac", "m4a") -> "AAC"
                    else -> "MP3"
                }
                FormatAssessment(
                    tier = SupportTier.SUPPORTED_AUDIO,
                    shortLabel = label,
                    explanation = "$label audio via Android MediaCodec / Media3 decoder.",
                )
            }

            mime == "video/avc" || mime == "video/h264" -> {
                FormatAssessment(
                    tier = SupportTier.CONDITIONAL_SUPPORT,
                    shortLabel = "H.264",
                    explanation = "H.264/AVC video (hardware decode preferred with software fallback).",
                )
            }

            mime == "video/mp4" || ext == "mp4" || ext == "m4v" -> {
                FormatAssessment(
                    tier = SupportTier.CONTAINER_CODEC_DEPENDENT,
                    shortLabel = "MP4",
                    explanation = "MP4 container only; playback depends on contained video/audio codecs (H.264/AVC + AAC recommended).",
                    isContainerOnly = true,
                )
            }

            mime == "video/x-matroska" || mime == "audio/x-matroska" || ext == "mkv" -> {
                FormatAssessment(
                    tier = SupportTier.CONDITIONAL_SUPPORT,
                    shortLabel = "MKV",
                    explanation = "Matroska container; supported where platform or Media3 decoders handle the contained streams.",
                    isContainerOnly = true,
                )
            }

            mime == "audio/mp4" -> {
                FormatAssessment(
                    tier = SupportTier.CONTAINER_CODEC_DEPENDENT,
                    shortLabel = "MP4A",
                    explanation = "MP4 audio container; playback depends on the contained audio codec (AAC/FLAC typical).",
                    isContainerOnly = true,
                )
            }

            else -> {
                val fallbackLabel = when {
                    ext.isNotEmpty() -> ext.uppercase()
                    mime.contains('/') -> mime.substringAfter('/').uppercase()
                    else -> "MEDIA"
                }
                FormatAssessment(
                    tier = SupportTier.UNKNOWN,
                    shortLabel = fallbackLabel,
                    explanation = "Format not explicitly profiled; Media3 will attempt platform decode with fallback.",
                )
            }
        }
    }

    fun formatDurationMs(durationMs: Long): String {
        if (durationMs <= 0L) return "0:00"
        val totalSeconds = durationMs / 1000L
        val hours = totalSeconds / 3600L
        val minutes = (totalSeconds % 3600L) / 60L
        val seconds = totalSeconds % 60L
        return if (hours > 0L) {
            "%d:%02d:%02d".format(hours, minutes, seconds)
        } else {
            "%d:%02d".format(minutes, seconds)
        }
    }
}
