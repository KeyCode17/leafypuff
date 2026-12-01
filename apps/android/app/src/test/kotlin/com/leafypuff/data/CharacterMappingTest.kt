package com.leafypuff.data

import com.leafypuff.core.ForeignStickerDraft
import com.leafypuff.domain.Character
import com.leafypuff.domain.Mood
import com.leafypuff.ui.editor.EntryDraft
import com.leafypuff.ui.editor.picked
import kotlinx.datetime.LocalDate
import kotlin.test.Test
import kotlin.test.assertEquals
import com.leafypuff.core.Character as CoreCharacter

class CharacterMappingTest {
    @Test
    fun everyCharacterCrossesToTheCoreAndBack() {
        assertEquals(CoreCharacter.CAT, Character.Cat.toCore())
        Character.entries.forEach { assertEquals(it, it.toCore().toDomain()) }
    }

    @Test
    fun aDraftKeepsItsCharacterAndItsUnknownStickers() {
        val dragon = ForeignStickerDraft("dragon-1", "dragonWave", 0.3f, 0.7f, 80f, 15f)
        val draft = EntryDraft(
            id = "e1",
            date = LocalDate(2026, 12, 1),
            mood = Mood.Sad,
            title = "Turtle day",
            body = "",
            tags = emptyList(),
            weather = null,
            location = null,
            character = Character.Turtle,
            foreignStickers = listOf(dragon),
        )

        val core = draft.toCoreDraft(emptyList())
        val back = core.toUiDraft()

        assertEquals(CoreCharacter.TURTLE, core.character)
        assertEquals(listOf(dragon), core.foreignStickers)
        assertEquals(Character.Turtle, back.character)
        assertEquals(listOf(dragon), back.foreignStickers)
        assertEquals(Character.Turtle, core.toEntry().character)
    }

    @Test
    fun anUnknownCharacterRidesAlongUntilOneIsPicked() {
        val draft = EntryDraft(
            id = "e2",
            date = LocalDate(2026, 12, 1),
            mood = Mood.Happy,
            title = "Fox day",
            body = "",
            tags = emptyList(),
            weather = null,
            location = null,
            foreignCharacter = "fox",
        )

        val back = draft.toCoreDraft(emptyList()).toUiDraft()
        val picked = back.picked(Mood.Calm, Character.Cat)

        assertEquals("fox", draft.toCoreDraft(emptyList()).foreignCharacter)
        assertEquals("fox", back.foreignCharacter)
        assertEquals(null, picked.foreignCharacter)
        assertEquals(Character.Cat, picked.character)
        assertEquals(Mood.Calm, picked.mood)
    }
}
