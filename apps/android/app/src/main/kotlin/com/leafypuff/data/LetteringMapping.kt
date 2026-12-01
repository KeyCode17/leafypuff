package com.leafypuff.data

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import com.leafypuff.core.ForeignLetteringDraft
import com.leafypuff.core.LetteringDraft
import com.leafypuff.core.StyleRunDraft
import com.leafypuff.ui.editor.lettering.ForeignLettering
import com.leafypuff.ui.editor.lettering.PlacedLettering
import com.leafypuff.ui.editor.lettering.StyleRun
import com.leafypuff.ui.editor.lettering.toCharIndex
import com.leafypuff.ui.editor.lettering.toUtf16Index

private fun Color.toArgbBits(): UInt = toArgb().toUInt()

private fun UInt.toColor(): Color = Color(toInt())

fun LetteringDraft.toPlaced(): PlacedLettering = PlacedLettering(
    key = key,
    text = text,
    runs = runs.map {
        StyleRun(
            start = toUtf16Index(text, it.start.toInt()),
            end = toUtf16Index(text, it.end.toInt()),
            font = it.font,
            effect = it.effect,
            color = it.color.toColor(),
            upper = it.upper,
            extraJson = it.extraJson,
        )
    },
    frame = frame,
    frameColor = frameColor.toColor(),
    x = x,
    y = y,
    scale = scale,
    rotation = rotation,
    extraJson = extraJson,
)

fun PlacedLettering.toCoreLettering(): LetteringDraft = LetteringDraft(
    key = key,
    text = text,
    runs = runs.map {
        StyleRunDraft(
            start = toCharIndex(text, it.start).toUInt(),
            end = toCharIndex(text, it.end).toUInt(),
            font = it.font,
            effect = it.effect,
            color = it.color.toArgbBits(),
            upper = it.upper,
            extraJson = it.extraJson,
        )
    },
    frame = frame,
    frameColor = frameColor.toArgbBits(),
    x = x,
    y = y,
    scale = scale,
    rotation = rotation,
    extraJson = extraJson,
)

fun ForeignLetteringDraft.toUi(): ForeignLettering = ForeignLettering(position.toInt(), json)

fun ForeignLettering.toCore(): ForeignLetteringDraft = ForeignLetteringDraft(position.toUInt(), json)

fun toCoreLetterings(
    letterings: List<PlacedLettering>,
    foreign: List<ForeignLettering>,
): Pair<List<LetteringDraft>, List<ForeignLetteringDraft>> =
    letterings.filter { it.text.isNotEmpty() }.map { it.toCoreLettering() } to foreign.map { it.toCore() }
