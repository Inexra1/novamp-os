package org.novamp.media

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.novamp.media.model.FormatSupport
import org.novamp.media.model.SupportTier

class FormatSupportTest {
    @Test
    fun classifiesRequiredAudioFormats() {
        assertEquals(SupportTier.SUPPORTED_AUDIO, FormatSupport.assess("audio/mpeg", "a.mp3").tier)
        assertEquals(SupportTier.SUPPORTED_AUDIO, FormatSupport.assess("audio/aac", "b.aac").tier)
        assertEquals(SupportTier.SUPPORTED_AUDIO, FormatSupport.assess("audio/flac", "c.flac").tier)
        assertEquals(SupportTier.SUPPORTED_AUDIO, FormatSupport.assess("audio/wav", "d.wav").tier)
    }

    @Test
    fun treatsMp4AsContainerDependentNotUniversal() {
        val assessment = FormatSupport.assess("video/mp4", "clip.mp4")
        assertEquals(SupportTier.CONTAINER_CODEC_DEPENDENT, assessment.tier)
        assertTrue(assessment.isContainerOnly)
        assertTrue(assessment.explanation.contains("container", ignoreCase = true))
        assertFalse(assessment.explanation.contains("all mp4", ignoreCase = true))
    }

    @Test
    fun marksMkvAsConditionalSupport() {
        val assessment = FormatSupport.assess("video/x-matroska", "movie.mkv")
        assertEquals(SupportTier.CONDITIONAL_SUPPORT, assessment.tier)
        assertTrue(assessment.isContainerOnly)
    }

    @Test
    fun formatsDurationsCleanly() {
        assertEquals("0:00", FormatSupport.formatDurationMs(0L))
        assertEquals("1:05", FormatSupport.formatDurationMs(65_000L))
        assertEquals("1:02:03", FormatSupport.formatDurationMs(3_723_000L))
    }
}
