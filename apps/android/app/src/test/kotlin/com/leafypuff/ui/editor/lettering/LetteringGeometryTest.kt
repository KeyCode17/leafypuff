package com.leafypuff.ui.editor.lettering

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class LetteringGeometryTest {
    @Test
    fun `drops below the note text`() {
        val (_, y) = dropLetteringAt(0, 0.55f)

        assertTrue(y >= 0.55)
    }

    @Test
    fun `next header cascades`() {
        assertTrue(dropLetteringAt(1, 0.5f).second > dropLetteringAt(0, 0.5f).second)
    }

    @Test
    fun `a second header clears the first`() {
        val gap = dropLetteringAt(1, 0.5f).second - dropLetteringAt(0, 0.5f).second

        assertTrue(gap >= 0.15)
    }

    @Test
    fun `a new header frame is not drawn in grey ink`() {
        val dropped = dropLettering("Friday", 0, 0.1 to 0.6)

        assertTrue(dropped.frameColor != LetteringPens[0])
    }

    @Test
    fun `scale is clamped`() {
        assertEquals(LetteringScaleMax, clampLetteringScale(9.0))
        assertEquals(LetteringScaleMin, clampLetteringScale(0.01))
        assertEquals(1.2, clampLetteringScale(1.2))
    }

    @Test
    fun `dragging the corner wider grows the scale in proportion`() {
        assertEquals(2.0, rescaledTo(1.0, 100f, 200f), 0.0001)
        assertEquals(1.0, rescaledTo(1.0, 0f, 200f), 0.0001)
    }
}
