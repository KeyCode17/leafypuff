package com.leafypuff.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MoodFactsTest {
    @Test
    fun gratefulWearsAHalo() {
        assertEquals(listOf(FaceProp.Blush, FaceProp.Halo), Mood.Grateful.props)
        assertTrue(Mood.Calm.props.isEmpty())
    }

    @Test
    fun calmAndGratefulNoLongerLookAlike() {
        val calm = listOf(Mood.Calm.eyes, Mood.Calm.mouth, Mood.Calm.props)
        val grateful = listOf(Mood.Grateful.eyes, Mood.Grateful.mouth, Mood.Grateful.props)
        assertNotEquals(calm, grateful)
    }

    @Test
    fun lonelyLooksDownWithWorriedBrowsAndAPout() {
        assertEquals(EyeStyle.Worried, Mood.Lonely.eyes)
        assertEquals(MouthStyle.Pout, Mood.Lonely.mouth)
        assertEquals(listOf(FaceProp.Dots), Mood.Lonely.props)
        assertEquals(EarTilt.Lop, Mood.Lonely.earTilt)
    }

    @Test
    fun okayStaysAsItWas() {
        assertEquals(EyeStyle.Dot, Mood.Okay.eyes)
        assertEquals(MouthStyle.Flat, Mood.Okay.mouth)
        assertEquals(EarTilt.Upright, Mood.Okay.earTilt)
    }
}
