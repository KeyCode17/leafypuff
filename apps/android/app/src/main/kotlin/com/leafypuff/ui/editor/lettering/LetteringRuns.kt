package com.leafypuff.ui.editor.lettering

import java.util.UUID

fun newLetteringKey(): String = UUID.randomUUID().toString()

fun toCharIndex(text: String, utf16: Int): Int = text.codePointCount(0, utf16.coerceIn(0, text.length))

fun toUtf16Index(text: String, chars: Int): Int =
    text.offsetByCodePoints(0, chars.coerceIn(0, text.codePointCount(0, text.length)))

fun dropLettering(word: String, index: Int, at: Pair<Double, Double>): PlacedLettering {
    val split = minOf(3, word.length)
    val styles = word.indices.map { if (it < split) BlockStyle else ScriptStyle }
    return PlacedLettering(
        key = newLetteringKey(),
        text = word,
        runs = compact(styles),
        frame = LetteringFrame.None.id,
        frameColor = LetteringPens[1 + index % (LetteringPens.size - 1)],
        x = at.first,
        y = at.second,
        scale = 1.0,
        rotation = 0.0,
    )
}

fun PlacedLettering.styleAt(index: Int): StyleRun? = runs.firstOrNull { index >= it.start && index < it.end }

fun PlacedLettering.retyped(next: String): PlacedLettering {
    val previous = text
    var head = 0
    while (head < previous.length && head < next.length && previous[head] == next[head]) head++
    while (head > 0 && Character.isLowSurrogate(next.getOrElse(head) { ' ' })) head--
    var tail = 0
    while (
        tail < previous.length - head &&
        tail < next.length - head &&
        previous[previous.length - 1 - tail] == next[next.length - 1 - tail]
    ) tail++
    while (tail > 0 && Character.isLowSurrogate(next.getOrElse(next.length - tail) { ' ' })) tail--
    val styles = expand(this)
    val inherited = styles.getOrNull(head - 1) ?: styles.getOrNull(previous.length - tail) ?: BlockStyle
    val added = next.length - head - tail
    val restyled = styles.take(head) + List(added) { inherited } + styles.drop(previous.length - tail)
    return copy(text = next, runs = compact(restyled))
}

fun PlacedLettering.restyled(range: IntRange, change: (StyleRun) -> StyleRun): PlacedLettering {
    if (text.isEmpty() || range.isEmpty()) return this
    var first = range.first.coerceIn(0, text.lastIndex)
    var last = range.last.coerceIn(0, text.lastIndex)
    if (Character.isLowSurrogate(text[first]) && first > 0) first--
    if (Character.isHighSurrogate(text[last]) && last < text.lastIndex) last++
    val styles = expand(this).mapIndexed { at, style -> if (at in first..last) change(style) else style }
    return copy(runs = compact(styles))
}

private fun expand(lettering: PlacedLettering): List<StyleRun> =
    lettering.text.indices.map { lettering.styleAt(it) ?: lettering.runs.lastOrNull() ?: BlockStyle }

private fun sameLook(a: StyleRun, b: StyleRun): Boolean = a.copy(start = 0, end = 0) == b.copy(start = 0, end = 0)

private fun compact(styles: List<StyleRun>): List<StyleRun> {
    val runs = mutableListOf<StyleRun>()
    styles.forEachIndexed { at, style ->
        val last = runs.lastOrNull()
        if (last != null && sameLook(last, style)) {
            runs[runs.lastIndex] = last.copy(end = at + 1)
        } else {
            runs.add(style.copy(start = at, end = at + 1))
        }
    }
    return runs
}
