package com.leafypuff.data

import androidx.compose.ui.graphics.Color
import com.leafypuff.ui.editor.lettering.ForeignLettering
import com.leafypuff.ui.editor.lettering.PlacedLettering
import com.leafypuff.ui.editor.lettering.StyleRun
import kotlin.test.Test
import kotlin.test.assertEquals

private fun header(text: String, runs: List<StyleRun>) = PlacedLettering(
    key = "k-$text",
    text = text,
    runs = runs,
    frame = "washi",
    frameColor = Color(0xFF8B9A5F),
    x = 0.1,
    y = 0.6,
    scale = 1.25,
    rotation = 4.0,
    extraJson = """{"glow":2}""",
)

private fun run(start: Int, end: Int, color: Long) = StyleRun(
    start = start,
    end = end,
    font = "bungee",
    effect = "deep",
    color = Color(color),
    upper = true,
    extraJson = "",
)

class LetteringMappingTest {
    @Test
    fun `runs survive emoji round trip`() {
        val placed = header("hi🙂yo", listOf(run(0, 4, 0xFF3A434C), run(4, 6, 0xFFC2459B)))

        val core = placed.toCoreLettering()
        val back = core.toPlaced()

        assertEquals(listOf(0u to 3u, 3u to 5u), core.runs.map { it.start to it.end })
        assertEquals(placed, back)
    }

    @Test
    fun `foreign items are carried back unchanged`() {
        val foreign = listOf(ForeignLettering(0, """{"kind":"ink","strokes":[1,2]}"""))

        val core = toCoreLetterings(emptyList(), foreign)

        assertEquals(foreign, core.second.map { it.toUi() })
    }

    @Test
    fun `a header with no letters is dropped on save`() {
        val kept = header("Friday", listOf(run(0, 6, 0xFF3A434C)))
        val empty = header("", emptyList())

        val (texts, _) = toCoreLetterings(listOf(kept, empty), emptyList())

        assertEquals(listOf("Friday"), texts.map { it.text })
    }
}
