package com.leafypuff.ui.editor.lettering

private const val DropLeft = 0.12
private const val DropGap = 0.03
private const val DropStep = 0.18
private const val DropLowest = 0.9

fun dropLetteringAt(index: Int, noteBottomFraction: Float): Pair<Double, Double> {
    val top = noteBottomFraction.toDouble() + DropGap
    val y = (top + index * DropStep).coerceAtMost(DropLowest)
    return DropLeft to y
}

fun clampLetteringScale(scale: Double): Double = scale.coerceIn(LetteringScaleMin, LetteringScaleMax)

fun rescaledTo(scale: Double, width: Float, nextWidth: Float): Double = when {
    width <= 0f -> scale
    else -> clampLetteringScale(scale * nextWidth / width)
}
