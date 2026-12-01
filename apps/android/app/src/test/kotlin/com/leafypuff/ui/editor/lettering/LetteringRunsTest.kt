package com.leafypuff.ui.editor.lettering

import androidx.compose.ui.graphics.Color
import kotlin.test.Test
import kotlin.test.assertEquals

private val Ink = Color(0xFF3A434C)
private val Pink = Color(0xFFC2459B)

private fun run(start: Int, end: Int, font: String, color: Color = Ink) =
    StyleRun(start = start, end = end, font = font, effect = "plain", color = color, upper = false)

private fun header(text: String, runs: List<StyleRun>) = PlacedLettering(
    key = "k",
    text = text,
    runs = runs,
    frame = "none",
    frameColor = Pink,
    x = 0.2,
    y = 0.6,
    scale = 1.0,
    rotation = 0.0,
)

class LetteringRunsTest {
    @Test
    fun `typing in the middle takes the style before`() {
        val before = header("Monday", listOf(run(0, 3, "bungee"), run(3, 6, "pacifico")))

        val after = before.retyped("MonSTERday")

        assertEquals("MonSTERday", after.text)
        assertEquals(listOf(0 to 7, 7 to 10), after.runs.map { it.start to it.end })
        assertEquals(listOf("bungee", "pacifico"), after.runs.map { it.font })
    }

    @Test
    fun `typing at the very start takes the style after`() {
        val before = header("day", listOf(run(0, 3, "pacifico")))

        val after = before.retyped("Fri day")

        assertEquals(listOf(0 to 7), after.runs.map { it.start to it.end })
    }

    @Test
    fun `erasing everything leaves no runs`() {
        val before = header("day", listOf(run(0, 3, "pacifico")))

        val after = before.retyped("")

        assertEquals(emptyList(), after.runs)
    }

    @Test
    fun `restyling a middle range splits and merges`() {
        val before = header("Friday", listOf(run(0, 6, "bungee")))

        val split = before.restyled(1..2) { it.copy(color = Pink) }
        val merged = split.restyled(1..2) { it.copy(color = Ink) }

        assertEquals(listOf(0 to 1, 1 to 3, 3 to 6), split.runs.map { it.start to it.end })
        assertEquals(Pink, split.runs[1].color)
        assertEquals(listOf(0 to 6), merged.runs.map { it.start to it.end })
    }

    @Test
    fun `a range never splits an emoji`() {
        val before = header("hi🙂yo", listOf(run(0, 6, "bungee")))

        val after = before.restyled(2..2) { it.copy(color = Pink) }

        assertEquals(listOf(0 to 2, 2 to 4, 4 to 6), after.runs.map { it.start to it.end })
    }

    @Test
    fun `utf16 and char indices convert both ways`() {
        val text = "hé🙂yo"

        assertEquals(3, toCharIndex(text, 4))
        assertEquals(4, toUtf16Index(text, 3))
        assertEquals(text.length, toUtf16Index(text, toCharIndex(text, text.length)))
    }

    @Test
    fun `an index past the text stops at its end`() {
        assertEquals(3, toUtf16Index("day", 9))
        assertEquals(0, toUtf16Index("day", -1))
    }

    @Test
    fun `unknown font id falls back`() {
        val fallback = LetteringFont.byId("nope")

        assertEquals(LetteringFont.Fallback, fallback)
        assertEquals(LetteringFont.Bungee, LetteringFont.byId("bungee"))
        assertEquals(LetteringEffect.Plain, LetteringEffect.byId("sparkly"))
        assertEquals(LetteringFrame.None, LetteringFrame.byId("hexagon"))
    }

    @Test
    fun `new keys never repeat`() {
        val keys = List(50) { newLetteringKey() }

        assertEquals(50, keys.toSet().size)
    }
}
