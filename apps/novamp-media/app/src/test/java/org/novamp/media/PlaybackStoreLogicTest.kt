package org.novamp.media

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.novamp.media.data.PlaybackStoreCodec
import org.novamp.media.data.PlaylistRecord

class PlaybackStoreLogicTest {
    @Test
    fun appliesResumeThresholds() {
        assertFalse(PlaybackStoreCodec.shouldSaveResumePosition(1_500L, 120_000L))
        assertTrue(PlaybackStoreCodec.shouldSaveResumePosition(30_000L, 120_000L))
        assertFalse(PlaybackStoreCodec.shouldSaveResumePosition(116_000L, 120_000L))
    }

    @Test
    fun deduplicatesAndBoundsRecentItems() {
        val initial = (1..30).map { "content://media/$it" }
        var recent = emptyList<String>()
        for (uri in initial) {
            recent = PlaybackStoreCodec.pushRecent(recent, uri)
        }
        assertEquals(PlaybackStoreCodec.MAX_RECENT, recent.size)
        assertEquals("content://media/30", recent.first())

        val bumped = PlaybackStoreCodec.pushRecent(recent, "content://media/15")
        assertEquals("content://media/15", bumped.first())
        assertEquals(1, bumped.count { it == "content://media/15" })
    }

    @Test
    fun roundTripsPlaylistsWithSpecialCharacters() {
        val playlists = listOf(
            PlaylistRecord(
                id = "pl_1",
                name = "Road | Trip, Mix\nNight",
                uris = listOf("content://a/1,2", "content://b/3|4\\end"),
            ),
            PlaylistRecord(id = "pl_2", name = "Empty", uris = emptyList()),
        )
        val encoded = PlaybackStoreCodec.encodePlaylists(playlists)
        val decoded = PlaybackStoreCodec.decodePlaylists(encoded)
        assertEquals(playlists, decoded)
    }

    @Test
    fun roundTripsRecentStringList() {
        val raw = listOf("content://a|b", "content://c\nd", "content://e\\f")
        assertEquals(raw, PlaybackStoreCodec.decodeStringList(PlaybackStoreCodec.encodeStringList(raw)))
    }
}
