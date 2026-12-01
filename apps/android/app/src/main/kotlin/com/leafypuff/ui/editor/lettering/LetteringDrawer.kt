package com.leafypuff.ui.editor.lettering

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.leafypuff.theme.LeafyShapes
import com.leafypuff.theme.LeafyStroke
import com.leafypuff.theme.LocalLeafyColors
import com.leafypuff.theme.LocalLeafyTypography
import com.leafypuff.ui.editor.EditorDrawer

private enum class LetteringTab(val label: String) { Font("Font"), Effect("Effect"), Colour("Colour"), Frame("Frame") }

private val TileHeight = 52.dp
private val TileMinWidth = 58.dp
private val TileGap = 8.dp
private val LetterChipHeight = 32.dp
private val LetterChipMinWidth = 28.dp
private val SwatchSize = 32.dp
private val HueBarWidth = 150.dp
private val TilePreviewSize = 15.sp
private val TabShape = RoundedCornerShape(50)
private val ChipShape = RoundedCornerShape(8.dp)
private val HueStops = listOf(
    Color.hsv(0f, 0.62f, 0.8f),
    Color.hsv(60f, 0.62f, 0.8f),
    Color.hsv(120f, 0.62f, 0.8f),
    Color.hsv(180f, 0.62f, 0.8f),
    Color.hsv(240f, 0.62f, 0.8f),
    Color.hsv(300f, 0.62f, 0.8f),
    Color.hsv(359f, 0.62f, 0.8f),
)

private data class Letter(val start: Int, val end: Int, val shown: String)

private fun lettersOf(text: String): List<Letter> {
    val letters = mutableListOf<Letter>()
    var at = 0
    while (at < text.length) {
        val next = text.offsetByCodePoints(at, 1)
        val shown = text.substring(at, next)
        letters.add(Letter(at, next, if (shown == " ") "\u2423" else shown))
        at = next
    }
    return letters
}

@Composable
fun LetteringDrawer(
    lettering: PlacedLettering,
    canAddAnother: Boolean,
    onChange: (PlacedLettering) -> Unit,
    onAddAnother: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = LocalLeafyColors.current
    val current by rememberUpdatedState(lettering)
    var field by remember(lettering.key) { mutableStateOf(TextFieldValue(lettering.text, TextRange(lettering.text.length))) }
    val letters = lettersOf(lettering.text)
    var picked by remember(lettering.key) { mutableStateOf(0..letters.lastIndex) }
    var anchor by remember(lettering.key) { mutableStateOf<Int?>(null) }
    var tab by remember { mutableStateOf(LetteringTab.Font) }

    val safe = when {
        letters.isEmpty() -> IntRange.EMPTY
        else -> picked.first.coerceIn(0, letters.lastIndex)..picked.last.coerceIn(0, letters.lastIndex)
    }
    val range = if (safe.isEmpty()) IntRange.EMPTY else letters[safe.first].start..(letters[safe.last].end - 1)
    val focus = if (range.isEmpty()) null else lettering.styleAt(range.first)

    fun restyle(change: (StyleRun) -> StyleRun) {
        onChange(current.restyled(range, change))
    }

    EditorDrawer(modifier = modifier) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BasicTextField(
                value = field,
                onValueChange = { next ->
                    if (next.text.codePointCount(0, next.text.length) > MaxHeaderLength) return@BasicTextField
                    val before = current.text
                    field = next
                    if (next.text != before) {
                        onChange(current.retyped(next.text))
                        val typed = lettersOf(next.text).indexOfLast { it.end <= next.selection.start }
                        picked = if (next.text.isEmpty()) IntRange.EMPTY else maxOf(0, typed)..maxOf(0, typed)
                        anchor = null
                    }
                },
                singleLine = true,
                textStyle = LocalLeafyTypography.current.body.copy(color = colors.ink),
                cursorBrush = SolidColor(colors.accentDeep),
                modifier = Modifier
                    .weight(1f)
                    .clip(LeafyShapes.input)
                    .background(colors.sheet)
                    .border(LeafyStroke.hairline, colors.line, LeafyShapes.input)
                    .padding(horizontal = 14.dp, vertical = 10.dp)
                    .semantics { contentDescription = "Header text" },
            )
            Text(
                text = "+ New",
                color = if (canAddAnother) colors.accentDeep else colors.ink3,
                fontWeight = FontWeight.W600,
                fontSize = 13.sp,
                modifier = Modifier
                    .clip(TabShape)
                    .background(colors.bg)
                    .clickable(enabled = canAddAnother, onClick = onAddAnother)
                    .padding(horizontal = 12.dp, vertical = 8.dp)
                    .semantics { contentDescription = "Add another header" },
            )
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            letters.forEachIndexed { at, letter ->
                val on = at in safe
                Box(
                    modifier = Modifier
                        .height(LetterChipHeight)
                        .widthIn(min = LetterChipMinWidth)
                        .clip(ChipShape)
                        .background(if (on) colors.accent else colors.sheet)
                        .border(LeafyStroke.hairline, if (on) colors.accent else colors.line, ChipShape)
                        .clickable {
                            val start = anchor
                            if (start == null) {
                                anchor = at
                                picked = at..at
                            } else {
                                picked = minOf(start, at)..maxOf(start, at)
                                anchor = null
                            }
                        }
                        .padding(horizontal = 6.dp)
                        .semantics { contentDescription = "Letter ${at + 1}" },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = letter.shown,
                        color = if (on) Color.White else colors.ink,
                        fontWeight = FontWeight.W600,
                        fontSize = 14.sp,
                    )
                    Box(
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .padding(bottom = 3.dp)
                            .width(14.dp)
                            .height(2.dp)
                            .background(lettering.styleAt(letter.start)?.color ?: Color.Transparent, CircleShape),
                    )
                }
            }
            Text(
                text = "All",
                color = colors.accentDeep,
                fontWeight = FontWeight.W600,
                fontSize = 13.sp,
                modifier = Modifier
                    .clickable {
                        picked = 0..letters.lastIndex
                        anchor = null
                    }
                    .padding(horizontal = 10.dp, vertical = 6.dp),
            )
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(TabShape)
                .background(colors.bg)
                .padding(3.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            LetteringTab.entries.forEach { entry ->
                val on = entry == tab
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .clip(TabShape)
                        .background(if (on) colors.sheet else Color.Transparent)
                        .clickable { tab = entry }
                        .padding(vertical = 6.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = entry.label,
                        color = if (on) colors.ink else colors.ink2,
                        fontWeight = FontWeight.W600,
                        fontSize = 12.sp,
                    )
                }
            }
        }

        TileRow {
            when (tab) {
                LetteringTab.Font -> LetteringFont.pickable.forEach { font ->
                    PreviewTile(
                        lettering = lettering.restyled(range) { it.copy(font = font.id) },
                        caption = null,
                        on = focus?.font == font.id,
                        onClick = { restyle { it.copy(font = font.id) } },
                    )
                }
                LetteringTab.Effect -> LetteringEffect.entries.forEach { effect ->
                    PreviewTile(
                        lettering = lettering.restyled(range) { it.copy(effect = effect.id) },
                        caption = effect.label,
                        on = focus?.effect == effect.id,
                        onClick = { restyle { it.copy(effect = effect.id) } },
                    )
                }
                LetteringTab.Colour -> {
                    LetteringPens.forEach { pen ->
                        Swatch(color = pen, on = focus?.color == pen, onClick = { restyle { it.copy(color = pen) } })
                    }
                    HueBar(onPick = { chosen -> restyle { it.copy(color = chosen) } })
                    CaseTile(label = "AA", caption = "Caps", on = focus?.upper == true) { restyle { it.copy(upper = true) } }
                    CaseTile(label = "aa", caption = "Lower", on = focus?.upper == false) { restyle { it.copy(upper = false) } }
                }
                LetteringTab.Frame -> LetteringFrame.entries.forEach { frame ->
                    PreviewTile(
                        lettering = lettering.copy(frame = frame.id),
                        caption = frame.label,
                        on = LetteringFrame.byId(lettering.frame) == frame,
                        onClick = { onChange(current.copy(frame = frame.id)) },
                    )
                }
            }
        }

        if (tab == LetteringTab.Frame) {
            TileRow {
                LetteringPens.forEach { pen ->
                    Swatch(
                        color = pen,
                        on = lettering.frameColor == pen,
                        onClick = { onChange(current.copy(frameColor = pen)) },
                    )
                }
                HueBar(onPick = { chosen -> onChange(current.copy(frameColor = chosen)) })
            }
        }
    }
}

@Composable
private fun TileRow(content: @Composable () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(TileGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        content()
    }
}

@Composable
private fun PreviewTile(lettering: PlacedLettering, caption: String?, on: Boolean, onClick: () -> Unit) {
    val colors = LocalLeafyColors.current
    Column(
        modifier = Modifier
            .heightIn(min = TileHeight)
            .widthIn(min = TileMinWidth)
            .clip(LeafyShapes.stickerTrayTile)
            .background(colors.sheet)
            .border(if (on) 2.dp else LeafyStroke.hairline, if (on) colors.accent else colors.line, LeafyShapes.stickerTrayTile)
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 6.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        LetteringArt(
            text = lettering.text,
            runs = lettering.runs,
            frame = lettering.frame,
            frameColor = lettering.frameColor,
            fontSize = TilePreviewSize,
            outlineInk = colors.ink,
        )
        if (caption != null) {
            Text(text = caption, color = colors.ink3, fontSize = 9.sp)
        }
    }
}

@Composable
private fun Swatch(color: Color, on: Boolean, onClick: () -> Unit) {
    val colors = LocalLeafyColors.current
    Box(
        modifier = Modifier
            .size(SwatchSize)
            .border(if (on) 2.dp else 0.dp, if (on) colors.ink else Color.Transparent, CircleShape)
            .padding(3.dp)
            .background(color, CircleShape)
            .clickable(onClick = onClick),
    )
}

@Composable
private fun HueBar(onPick: (Color) -> Unit) {
    val pick by rememberUpdatedState(onPick)
    Canvas(
        modifier = Modifier
            .width(HueBarWidth)
            .height(SwatchSize)
            .clip(TabShape)
            .semantics { contentDescription = "Any colour" }
            .pointerInput(Unit) {
                detectTapGestures { pick(hueAt(it.x / size.width)) }
            }
            .pointerInput(Unit) {
                detectDragGestures { change, _ ->
                    change.consume()
                    pick(hueAt(change.position.x / size.width))
                }
            },
    ) {
        drawRect(Brush.horizontalGradient(HueStops))
    }
}

private fun hueAt(fraction: Float): Color = Color.hsv(fraction.coerceIn(0f, 0.999f) * 360f, 0.62f, 0.8f)

@Composable
private fun CaseTile(label: String, caption: String, on: Boolean, onClick: () -> Unit) {
    val colors = LocalLeafyColors.current
    Column(
        modifier = Modifier
            .height(TileHeight)
            .widthIn(min = TileMinWidth)
            .clip(LeafyShapes.stickerTrayTile)
            .background(colors.sheet)
            .border(if (on) 2.dp else LeafyStroke.hairline, if (on) colors.accent else colors.line, LeafyShapes.stickerTrayTile)
            .clickable(onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Text(text = label, color = colors.ink, fontWeight = FontWeight.W600, fontSize = 14.sp)
        Text(text = caption, color = colors.ink3, fontSize = 9.sp)
    }
}
