package com.leafypuff.data

import com.leafypuff.domain.Character
import com.leafypuff.ui.editor.sticker.StickerId
import com.leafypuff.ui.editor.sticker.moodStickers
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class StickerMappingTest {
    @Test
    fun everyStickerCrossesToTheCoreAndBack() {
        assertEquals(44, StickerId.entries.size)
        StickerId.entries.forEach { assertEquals(it, it.toCore().toUi()) }
    }

    @Test
    fun eachCharacterHasTwelveMoodStickersInMoodOrder() {
        val cats = moodStickers(Character.Cat)
        assertEquals(12, cats.size)
        assertTrue(cats.all { it.id.startsWith("cat") })
        assertEquals(StickerId.CatHappy, cats.first())
        assertEquals(StickerId.CatLoved, cats.last())
        assertEquals(StickerId.MoodHappy, moodStickers(Character.Bunny).first())
        assertEquals(StickerId.TurtleLonely, moodStickers(Character.Turtle)[10])
    }
}
