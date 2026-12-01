package com.leafypuff.domain

import org.junit.Assert.assertEquals
import org.junit.Test

class CharacterTest {
    @Test
    fun anIdFindsItsCharacter() {
        assertEquals(Character.Cat, Character.byId("cat"))
        assertEquals(Character.Turtle, Character.byId("turtle"))
    }

    @Test
    fun aMissingOrUnknownIdIsABunny() {
        assertEquals(Character.Bunny, Character.byId(null))
        assertEquals(Character.Bunny, Character.byId("dragon"))
    }

    @Test
    fun everyIdRoundTrips() {
        Character.entries.forEach { assertEquals(it, Character.byId(it.id)) }
        assertEquals(listOf("bunny", "cat", "turtle"), Character.entries.map { it.id })
    }
}
