package com.leafypuff.ui.common

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.DrawStyle
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.lerp
import com.leafypuff.domain.EarTilt
import com.leafypuff.domain.FaceProp
import com.leafypuff.domain.Mood

private val TurtleSkin = Color(0xFFC8DE5A)
private val TurtleOutline = Color(0xFF7D9630)

private const val PlateDarken = 0.35f
private const val RimLighten = 0.45f
private const val ShadeAlpha = 0.28f
private const val ShineAlpha = 0.55f
private const val BackShadeAlpha = 0.22f
private const val SilhouetteWidth = 3f
private const val PlateWidth = 1.4f
private const val ShineWidth = 1.6f
private const val BackShadeWidth = 2.4f
private const val HeadCx = 13.6f
private const val HeadCy = 25.4f
private const val HeadRx = 10.2f
private const val HeadRy = 9.4f
private const val FaceScale = 0.8f
private const val FaceShiftX = -1.2f
private const val FaceAnchorX = 24f
private const val FaceAnchorY = 30.6f
private const val UprightTilt = -8f
private const val SunkTilt = 12f
private const val SunkDrop = 2.4f
private const val ShellTilt = -11f
private const val BodyTilt = -9f
private const val TurtleHaloLift = 12.2f
private const val TurtleHaloRx = 6.4f
private const val ExtrasDx = -34f
private const val SleepDy = 1f
private const val DotsDy = 2f

private val ShellPivot = Offset(30f, 24f)
private val BodyPivot = Offset(27f, 35f)
private val BodyCenter = Offset(27f, 35f)
private val BodyRadii = Size(15.6f, 5.2f)
private val NeckTopLeft = Offset(9f, 26f)
private val NeckSize = Size(9.8f, 11f)
private val NeckFillSize = Size(9.8f, 10.4f)
private val NeckCorner = CornerRadius(4f)

private class Leg(val cx: Float, val bottom: Float, val width: Float, val height: Float)

private val Legs = listOf(
    Leg(11.4f, 40.6f, 7.2f, 7.4f),
    Leg(24.4f, 41.2f, 7.2f, 7.4f),
    Leg(38.2f, 37f, 5.6f, 5.8f),
)

private val Tail = svgPath("M40.4 31L46.8 28.6L42.6 34.6Z")
private val Dome = svgPath("M16 32.2C15.2 19.4 21.4 10.8 30.4 10.8S45.6 19.4 44.8 32.2C42 34 36.6 34.6 30.4 34.6S18.8 34 16 32.2Z")
private val DomeShade = svgPath("M37.6 13.6C42.6 17.4 45.4 24 44.8 32.2C42.6 33.6 39.6 34.2 36.4 34.4C38.8 27.8 39.4 20 37.6 13.6Z")
private val CenterPlate = svgPath("M22.8 21.4l4.6-4.4 5 3.8-1 6.6h-6.8z")
private val PlateLines = svgPath(
    "M22.8 21.4Q19 20.6 17 23.6M32.4 20.8Q37 19.4 41.4 21.6M24.6 27.4Q22.4 30.4 22.4 34.2M31.4 27.4Q34.4 30.2 35.8 34.2M27.4 17Q28.2 13.4 30.6 11",
)
private val ShellShine = svgPath("M19.8 18.4q2.6-4 6.6-5.2")
private val NeckEdge = svgPath("M18.8 28.4V34")
private val HeadBackShade = svgPath("M21.4 19.6Q24.6 25 21.8 31")

@Composable
fun TurtleFace(mood: Mood, modifier: Modifier = Modifier) {
    val moodColor = Color(mood.dotArgb)
    val sunk = mood.earTilt == EarTilt.Lop
    FaceCanvas(modifier) {
        drawLowerBody(TurtleOutline, outline = true)
        drawLowerBody(TurtleSkin, outline = false)
        drawShell(moodColor)
        posed(sunk) { drawHeadShape(TurtleOutline, outline = true) }
        drawRoundRect(TurtleSkin, NeckTopLeft, NeckFillSize, NeckCorner)
        drawPath(NeckEdge, TurtleOutline, style = Stroke(width = OutlineWidth, cap = StrokeCap.Round))
        posed(sunk) {
            drawHeadShape(TurtleSkin, outline = false)
            drawPath(
                HeadBackShade,
                TurtleOutline,
                alpha = BackShadeAlpha,
                style = Stroke(width = BackShadeWidth, cap = StrokeCap.Round),
            )
            translate(HeadCx + FaceShiftX - FaceAnchorX * FaceScale, HeadCy - FaceAnchorY * FaceScale) {
                scale(FaceScale, Offset.Zero) {
                    drawEyes(mood.eyes)
                    drawMouth(mood.mouth)
                    mood.props
                        .filter { it != FaceProp.SleepZ && it != FaceProp.Heart }
                        .forEach { drawProp(it, moodColor) }
                }
            }
            drawHalo(mood.props, HeadCx, HeadCy - TurtleHaloLift, TurtleHaloRx)
        }
        translate(ExtrasDx, SleepDy) {
            if (FaceProp.SleepZ in mood.props) drawProp(FaceProp.SleepZ, moodColor)
            if (FaceProp.Heart in mood.props) drawProp(FaceProp.Heart, moodColor)
        }
        translate(ExtrasDx, DotsDy) { drawLonelyDots(mood.props, moodColor) }
    }
}

private fun DrawScope.posed(sunk: Boolean, draw: DrawScope.() -> Unit) {
    val pivot = Offset(HeadCx, HeadCy)
    if (sunk) {
        translate(0f, SunkDrop) { rotate(SunkTilt, pivot) { draw() } }
    } else {
        rotate(UprightTilt, pivot) { draw() }
    }
}

private fun DrawScope.drawHeadShape(color: Color, outline: Boolean) {
    ellipse(HeadCx, HeadCy, HeadRx, HeadRy, color)
    if (outline) ellipse(HeadCx, HeadCy, HeadRx, HeadRy, color, style = silhouette())
}

private fun DrawScope.drawLowerBody(color: Color, outline: Boolean) {
    val shapes: List<DrawStyle> = if (outline) listOf(Fill, silhouette()) else listOf(Fill)
    shapes.forEach { drawn ->
        Legs.forEach { leg ->
            drawRoundRect(
                color,
                Offset(leg.cx - leg.width / 2f, leg.bottom - leg.height + 3f),
                Size(leg.width, leg.height),
                CornerRadius(leg.width / 2f - 0.2f),
                style = drawn,
            )
        }
        rotate(BodyTilt, BodyPivot) {
            ellipse(BodyCenter.x, BodyCenter.y, BodyRadii.width, BodyRadii.height, color, style = drawn)
        }
        drawPath(Tail, color, style = drawn)
        drawRoundRect(color, NeckTopLeft, NeckSize, NeckCorner, style = drawn)
    }
}

private fun DrawScope.drawShell(moodColor: Color) {
    val plate = lerp(moodColor, Color.Black, PlateDarken)
    val rim = lerp(moodColor, Color.White, RimLighten)
    rotate(ShellTilt, ShellPivot) {
        ellipse(30.4f, 32.6f, 14.4f, 3.6f, rim)
        ellipse(30.4f, 32.6f, 14.4f, 3.6f, TurtleOutline, style = Stroke(width = OutlineWidth))
        drawPath(Dome, moodColor)
        drawPath(Dome, TurtleOutline, style = Stroke(width = OutlineWidth, join = StrokeJoin.Round))
        drawPath(DomeShade, plate, alpha = ShadeAlpha)
        drawPath(CenterPlate, plate, style = Stroke(width = PlateWidth, join = StrokeJoin.Round))
        drawPath(PlateLines, plate, style = Stroke(width = PlateWidth, cap = StrokeCap.Round))
        drawPath(
            ShellShine,
            Color.White,
            alpha = ShineAlpha,
            style = Stroke(width = ShineWidth, cap = StrokeCap.Round),
        )
    }
}

private fun silhouette() = Stroke(width = SilhouetteWidth, join = StrokeJoin.Round)
