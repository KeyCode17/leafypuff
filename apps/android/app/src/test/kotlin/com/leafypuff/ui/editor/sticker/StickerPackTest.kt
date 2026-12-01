package com.leafypuff.ui.editor.sticker

import com.leafypuff.domain.Character
import com.leafypuff.ui.settings.StickerPack
import kotlin.test.Test
import kotlin.test.assertTrue

class StickerPackTest {
    @Test
    fun theBunnyPackShowsTheChosenCharactersMoods() {
        val tray = stickersFor(StickerPack.Bunny, Character.Turtle)

        assertTrue(tray.containsAll(moodStickers(Character.Turtle)))
        assertTrue(moodStickers(Character.Bunny).none { it in tray })
        assertTrue(StickerId.BunSit in tray)
    }

    @Test
    fun theMixedPackShowsOneCharacterAtATime() {
        val tray = stickersFor(StickerPack.Mixed, Character.Cat)

        assertTrue(tray.containsAll(moodStickers(Character.Cat)))
        assertTrue(moodStickers(Character.Turtle).none { it in tray })
        assertTrue(StickerId.Star in tray)
    }

    @Test
    fun theSimplePackHasNoMoodStickers() {
        val tray = stickersFor(StickerPack.Simple, Character.Cat)

        assertTrue(Character.entries.all { character -> moodStickers(character).none { it in tray } })
    }
}
