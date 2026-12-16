package org.novamp.media.data

import android.content.Context

data class PlaylistRecord(
    val id: String,
    val name: String,
    val uris: List<String>,
)

/**
 * Pure Kotlin serialization and business rules for resume positions, recently played items,
 * and basic user playlists. Zero external JSON library dependencies so unit tests run purely
 * on the JVM.
 */
object PlaybackStoreCodec {
    const val MAX_RECENT = 25
    const val MIN_RESUME_MS = 3_000L
    const val COMPLETE_RATIO = 0.95

    /**
     * Returns true when a playback position should be saved for resuming later.
     * Clears positions before 3s or at/after 95% completion.
     */
    fun shouldSaveResumePosition(positionMs: Long, durationMs: Long): Boolean {
        if (positionMs < MIN_RESUME_MS) return false
        if (durationMs > 0L && positionMs.toDouble() / durationMs.toDouble() >= COMPLETE_RATIO) {
            return false
        }
        return true
    }

    /** Inserts [uri] at the front of [existing], removing duplicates and capping to [MAX_RECENT]. */
    fun pushRecent(existing: List<String>, uri: String): List<String> {
        if (uri.isBlank()) return existing.take(MAX_RECENT)
        val out = ArrayList<String>(MAX_RECENT)
        out.add(uri)
        for (item in existing) {
            if (item != uri && item.isNotBlank()) {
                out.add(item)
                if (out.size >= MAX_RECENT) break
            }
        }
        return out
    }

    fun escapeField(raw: String): String {
        val sb = StringBuilder(raw.length)
        for (ch in raw) {
            when (ch) {
                '\\' -> sb.append("\\\\")
                '|' -> sb.append("\\p")
                '\n' -> sb.append("\\n")
                '\r' -> sb.append("\\r")
                ',' -> sb.append("\\c")
                else -> sb.append(ch)
            }
        }
        return sb.toString()
    }

    fun unescapeField(raw: String): String {
        val sb = StringBuilder(raw.length)
        var i = 0
        while (i < raw.length) {
            val ch = raw[i]
            if (ch == '\\' && i + 1 < raw.length) {
                when (raw[i + 1]) {
                    '\\' -> sb.append('\\')
                    'p' -> sb.append('|')
                    'n' -> sb.append('\n')
                    'r' -> sb.append('\r')
                    'c' -> sb.append(',')
                    else -> sb.append(raw[i + 1])
                }
                i += 2
            } else {
                sb.append(ch)
                i += 1
            }
        }
        return sb.toString()
    }

    fun encodeStringList(items: List<String>): String =
        items.joinToString("\n") { escapeField(it) }

    fun decodeStringList(raw: String?): List<String> {
        if (raw.isNullOrEmpty()) return emptyList()
        return raw.split('\n').filter { it.isNotEmpty() }.map { unescapeField(it) }
    }

    fun encodePlaylists(playlists: List<PlaylistRecord>): String =
        playlists.joinToString("\n") { pl ->
            val encodedUris = pl.uris.joinToString(",") { escapeField(it) }
            "${escapeField(pl.id)}|${escapeField(pl.name)}|$encodedUris"
        }

    fun decodePlaylists(raw: String?): List<PlaylistRecord> {
        if (raw.isNullOrEmpty()) return emptyList()
        val out = ArrayList<PlaylistRecord>()
        for (line in raw.split('\n')) {
            if (line.isBlank()) continue
            val parts = splitUnescaped(line, '|')
            if (parts.size < 2) continue
            val id = unescapeField(parts[0])
            val name = unescapeField(parts[1])
            val uris = if (parts.size >= 3 && parts[2].isNotEmpty()) {
                splitUnescaped(parts[2], ',').map { unescapeField(it) }.filter { it.isNotEmpty() }
            } else {
                emptyList()
            }
            if (id.isNotEmpty() && name.isNotEmpty()) {
                out.add(PlaylistRecord(id = id, name = name, uris = uris))
            }
        }
        return out
    }

    private fun splitUnescaped(input: String, delimiter: Char): List<String> {
        val result = ArrayList<String>()
        val current = StringBuilder()
        var escaped = false
        for (ch in input) {
            if (escaped) {
                current.append(ch)
                escaped = false
            } else if (ch == '\\') {
                current.append(ch)
                escaped = true
            } else if (ch == delimiter) {
                result.add(current.toString())
                current.setLength(0)
            } else {
                current.append(ch)
            }
        }
        result.add(current.toString())
        return result
    }
}

/** Lightweight SharedPreferences store (zero database daemon, zero background threads). */
class PlaybackStore(context: Context) {
    private val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    fun savePosition(uri: String, positionMs: Long, durationMs: Long) {
        if (uri.isBlank()) return
        val editor = prefs.edit()
        val key = KEY_POS_PREFIX + uri
        if (PlaybackStoreCodec.shouldSaveResumePosition(positionMs, durationMs)) {
            editor.putLong(key, positionMs)
        } else {
            editor.remove(key)
        }
        editor.apply()
    }

    fun getPosition(uri: String): Long = prefs.getLong(KEY_POS_PREFIX + uri, 0L).coerceAtLeast(0L)

    fun recordRecent(uri: String) {
        val updated = PlaybackStoreCodec.pushRecent(getRecentUris(), uri)
        prefs.edit().putString(KEY_RECENT, PlaybackStoreCodec.encodeStringList(updated)).apply()
    }

    fun getRecentUris(): List<String> =
        PlaybackStoreCodec.decodeStringList(prefs.getString(KEY_RECENT, null))

    fun getPlaylists(): List<PlaylistRecord> =
        PlaybackStoreCodec.decodePlaylists(prefs.getString(KEY_PLAYLISTS, null))

    fun createPlaylist(name: String): PlaylistRecord? {
        val clean = name.trim()
        if (clean.isEmpty()) return null
        val record = PlaylistRecord(
            id = "pl_${System.currentTimeMillis()}",
            name = clean,
            uris = emptyList(),
        )
        val updated = getPlaylists() + record
        savePlaylists(updated)
        return record
    }

    fun addUriToPlaylist(playlistId: String, uri: String) {
        if (uri.isBlank()) return
        val updated = getPlaylists().map { pl ->
            if (pl.id == playlistId && uri !in pl.uris) {
                pl.copy(uris = pl.uris + uri)
            } else {
                pl
            }
        }
        savePlaylists(updated)
    }

    fun removeUriFromPlaylist(playlistId: String, uri: String) {
        val updated = getPlaylists().map { pl ->
            if (pl.id == playlistId) pl.copy(uris = pl.uris.filterNot { it == uri }) else pl
        }
        savePlaylists(updated)
    }

    fun deletePlaylist(playlistId: String) {
        savePlaylists(getPlaylists().filterNot { it.id == playlistId })
    }

    private fun savePlaylists(playlists: List<PlaylistRecord>) {
        prefs.edit().putString(KEY_PLAYLISTS, PlaybackStoreCodec.encodePlaylists(playlists)).apply()
    }

    companion object {
        private const val PREFS_NAME = "novamp_media_store"
        private const val KEY_POS_PREFIX = "pos:"
        private const val KEY_RECENT = "recent_uris"
        private const val KEY_PLAYLISTS = "playlists"
    }
}
