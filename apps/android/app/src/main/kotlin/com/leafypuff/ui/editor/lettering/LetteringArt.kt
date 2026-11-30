package com.leafypuff.ui.editor.lettering

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.BaselineShift
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private const val BounceUp = 0.14f
private const val BounceDown = -0.1f
private const val OutlineReach = 0.16f
private const val ShadowReach = 0.2f
private const val DeepReach = 0.28f
private const val NeonBlur = 1f
private const val StripeTop = 0.55f
private const val StripeBottom = 0.92f
private const val StripeLip = 0.06f
private const val BaseUnit = 40f

data class HighlightSpan(val start: Int, val end: Int, val color: Color)

data class LetteringText(val text: AnnotatedString, val highlights: List<HighlightSpan>)

@Composable
fun LetteringArt(
    text: String,
    runs: List<StyleRun>,
    frame: String,
    frameColor: Color,
    fontSize: TextUnit,
    modifier: Modifier = Modifier,
    outlineInk: Color = Color(0xFF242D35),
) {
    val unit = fontSize.value
    val built = letteringText(text, runs, fontSize)
    val look = LetteringFrame.byId(frame)
    var layout by remember { mutableStateOf<TextLayoutResult?>(null) }
    Box(
        modifier = modifier
            .drawBehind { drawFrame(look, frameColor, outlineInk, unit) }
            .padding(framePadding(look, unit)),
    ) {
        Text(
            text = built.text,
            softWrap = false,
            maxLines = 1,
            onTextLayout = { layout = it },
            modifier = Modifier.drawBehind {
                val measured = layout ?: return@drawBehind
                built.highlights.forEach { drawStripe(measured, it) }
            },
        )
    }
}

fun letteringText(text: String, runs: List<StyleRun>, fontSize: TextUnit): LetteringText {
    val highlights = mutableListOf<HighlightSpan>()
    val annotated = buildAnnotatedString {
        runs.forEach { run ->
            val end = run.end.coerceAtMost(text.length)
            if (run.start >= end) return@forEach
            val raw = text.substring(run.start, end)
            val piece = if (run.upper) raw.uppercase() else raw.lowercase()
            val font = LetteringFont.byId(run.font)
            val effect = LetteringEffect.byId(run.effect)
            val size = (fontSize.value * font.scale).sp
            val from = length
            if (effect == LetteringEffect.Bounce || effect == LetteringEffect.Rainbow) {
                var offset = 0
                piece.codePoints().forEach { point ->
                    withStyle(perLetterSpan(run, font, effect, size, offset)) { appendCodePoint(point) }
                    offset++
                }
            } else {
                withStyle(runSpan(run, font, effect, size)) { append(piece) }
            }
            if (effect == LetteringEffect.Highlight) {
                highlights.add(HighlightSpan(from, length, run.color.soft()))
            }
        }
    }
    return LetteringText(annotated, highlights)
}

private fun AnnotatedString.Builder.appendCodePoint(point: Int) {
    append(String(Character.toChars(point)))
}

private fun runSpan(run: StyleRun, font: LetteringFont, effect: LetteringEffect, size: TextUnit): SpanStyle {
    val px = size.value
    val base = SpanStyle(fontFamily = font.family, fontSize = size, color = run.color)
    return when (effect) {
        LetteringEffect.Plain, LetteringEffect.Bounce, LetteringEffect.Rainbow, LetteringEffect.Highlight -> base
        LetteringEffect.Outline -> base.copy(
            color = run.color.deep(),
            drawStyle = Stroke(width = px * OutlineReach),
        )
        LetteringEffect.Shadow -> base.copy(
            shadow = Shadow(run.color.soft(), Offset(px * ShadowReach, px * ShadowReach), 0f),
        )
        LetteringEffect.Deep -> base.copy(
            shadow = Shadow(run.color.deep(), Offset(px * DeepReach, px * DeepReach), 0f),
        )
        LetteringEffect.Neon -> base.copy(
            color = Color.White,
            shadow = Shadow(run.color, Offset.Zero, px * NeonBlur),
        )
        LetteringEffect.Ombre -> SpanStyle(
            fontFamily = font.family,
            fontSize = size,
            brush = Brush.verticalGradient(listOf(run.color.deep(), run.color.soft())),
        )
    }
}

private fun perLetterSpan(
    run: StyleRun,
    font: LetteringFont,
    effect: LetteringEffect,
    size: TextUnit,
    at: Int,
): SpanStyle {
    val base = SpanStyle(fontFamily = font.family, fontSize = size, color = run.color)
    return when (effect) {
        LetteringEffect.Bounce -> base.copy(
            baselineShift = BaselineShift(
                when ((run.start + at) % 3) {
                    0 -> BounceUp
                    1 -> BounceDown
                    else -> 0f
                },
            ),
        )
        else -> base.copy(color = RainbowInks[(run.start + at) % RainbowInks.size])
    }
}

private fun DrawScope.drawStripe(layout: TextLayoutResult, span: HighlightSpan) {
    for (at in span.start until span.end) {
        val box = layout.getBoundingBox(at)
        if (box.width <= 0f) continue
        val lip = box.width * StripeLip
        drawRect(
            color = span.color,
            topLeft = Offset(box.left - lip, box.top + box.height * StripeTop),
            size = Size(box.width + lip * 2, box.height * (StripeBottom - StripeTop)),
        )
    }
}

private fun framePadding(frame: LetteringFrame, unit: Float): PaddingValues {
    val u = unit / BaseUnit
    return when (frame) {
        LetteringFrame.None -> PaddingValues(0.dp)
        LetteringFrame.Banner -> PaddingValues(horizontal = (30 * u).dp, vertical = (4 * u).dp)
        LetteringFrame.Pill -> PaddingValues(horizontal = (22 * u).dp, vertical = (2 * u).dp)
        LetteringFrame.Box -> PaddingValues(start = (16 * u).dp, end = (21 * u).dp, top = (4 * u).dp, bottom = (9 * u).dp)
        LetteringFrame.Washi -> PaddingValues(horizontal = (22 * u).dp, vertical = (4 * u).dp)
        LetteringFrame.Sparkle -> PaddingValues(horizontal = (34 * u).dp)
        LetteringFrame.Swoosh -> PaddingValues(start = (4 * u).dp, end = (4 * u).dp, bottom = (14 * u).dp)
    }
}

private fun DrawScope.drawFrame(frame: LetteringFrame, color: Color, ink: Color, unit: Float) {
    val u = unit / BaseUnit * density
    val w = size.width
    val h = size.height
    when (frame) {
        LetteringFrame.None -> Unit
        LetteringFrame.Banner -> {
            val notch = 12f * u
            val path = Path().apply {
                moveTo(0f, 0f)
                lineTo(w, 0f)
                lineTo(w - notch, h / 2f)
                lineTo(w, h)
                lineTo(0f, h)
                lineTo(notch, h / 2f)
                close()
            }
            drawPath(path, color.soft())
        }
        LetteringFrame.Pill -> drawRoundRect(color.soft(), cornerRadius = CornerRadius(h / 2f))
        LetteringFrame.Box -> {
            val lift = 5f * u
            val stroke = 2f * u
            drawRect(color.soft(), topLeft = Offset(lift, lift), size = Size(w - lift, h - lift))
            drawRect(
                ink,
                topLeft = Offset(stroke / 2f, stroke / 2f),
                size = Size(w - lift - stroke, h - lift - stroke),
                style = Stroke(width = stroke),
            )
        }
        LetteringFrame.Washi -> rotate(-2f) {
            drawRect(color.soft(), topLeft = Offset(0f, h * 0.08f), size = Size(w, h * 0.84f))
            var stripe = -h
            while (stripe < w) {
                drawLine(
                    Color.White.copy(alpha = 0.45f),
                    Offset(stripe, h * 0.92f),
                    Offset(stripe + h * 0.84f, h * 0.08f),
                    strokeWidth = 5f * u,
                )
                stripe += 16f * u
            }
        }
        LetteringFrame.Sparkle -> {
            val stroke = 2.2f * u
            val arm = 9f * u
            val mid = h / 2f
            listOf(-1f, 0f, 1f).forEach { tilt ->
                drawLine(
                    color,
                    Offset(4f * u, mid + tilt * 11f * u),
                    Offset(4f * u + arm, mid + tilt * 5f * u),
                    strokeWidth = stroke,
                    cap = StrokeCap.Round,
                )
                drawLine(
                    color,
                    Offset(w - 4f * u, mid + tilt * 11f * u),
                    Offset(w - 4f * u - arm, mid + tilt * 5f * u),
                    strokeWidth = stroke,
                    cap = StrokeCap.Round,
                )
            }
        }
        LetteringFrame.Swoosh -> {
            val path = Path().apply {
                moveTo(w * 0.06f, h - 8f * u)
                quadraticTo(w * 0.5f, h + 2f * u, w, h - 12f * u)
            }
            drawPath(path, color, style = Stroke(width = 3f * u, cap = StrokeCap.Round))
        }
    }
}
