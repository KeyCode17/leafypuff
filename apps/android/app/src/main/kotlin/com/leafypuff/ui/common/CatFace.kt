package com.leafypuff.ui.common

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import com.leafypuff.domain.EarTilt
import com.leafypuff.domain.FaceProp
import com.leafypuff.domain.Mood
import com.leafypuff.domain.MouthStyle

internal val CatFur = Color(0xFFFDC12A)
internal val CatOutline = Color(0xFFC98A12)
private val CatTabby = Color(0xFFF49A2C)
private val CatInnerEar = Color(0xFFFFD3D3)
private val CatWhisker = Color(0xFFA3A3A3)
private val CatCheek = Color(0xFFFF9C9C)

private const val CatHeadCx = 24f
private const val CatHeadCy = 30.6f
private const val CatHeadRx = 13.6f
private const val CatHeadRy = 11.2f
private const val CheekAlpha = 0.55f
private const val CheekCy = 33f
private const val CheekRx = 2.6f
private const val CheekRy = 1.6f
private const val LeftCheekCx = 15.4f
private const val RightCheekCx = 32.6f
private const val InnerEarWidth = 1.2f
private const val TabbyWidth = 1.7f
private const val WhiskerWidth = 1.1f
private const val NoseWidth = 0.9f
private const val CatSmileWidth = 1.3f
private const val FoldDx = 1.2f
private const val FoldDy = 4.2f
private const val FoldDegrees = -52f
private const val CatHaloCy = 12.4f
private const val CatHaloRx = 6.8f

private val FoldPivot = Offset(17.4f, 22.4f)
private val MirrorPivot = Offset(24f, 0f)
private val CatEar = svgPath("M11.2 25.5L12.4 10.6L22.6 19.2Z")
private val CatEarInside = svgPath("M14 21.2L14.5 14.8L19.4 18.9Z")
private val CatTabbyStripes = svgPath("M24 19.8v4.4M20.4 20.6q.7 2.4 1.5 3.4M27.6 20.6q-.7 2.4-1.5 3.4")
private val CatWhiskers = svgPath(
    "M11.4 31.4l-5.4-1.4M11.4 33.6h-5.6M11.6 35.6l-5 1M36.6 31.4l5.4-1.4M36.6 33.6h5.6M36.4 35.6l5 1",
)
private val CatNose = svgPath("M22.4 32h3.2l-1.6 1.8z")
private val CatSmile = svgPath("M21.4 34.3q1.3 1.7 2.6 0q1.3 1.7 2.6 0")

@Composable
fun CatFace(mood: Mood, modifier: Modifier = Modifier) {
    val moodColor = Color(mood.dotArgb)
    val folded = mood.earTilt == EarTilt.Lop
    FaceCanvas(modifier) {
        drawCatEar(folded)
        scale(-1f, 1f, MirrorPivot) { drawCatEar(folded) }
        ellipse(CatHeadCx, CatHeadCy, CatHeadRx, CatHeadRy, CatFur)
        ellipse(CatHeadCx, CatHeadCy, CatHeadRx, CatHeadRy, CatOutline, style = outlineStroke(OutlineWidth))
        drawPath(CatTabbyStripes, CatTabby, style = Stroke(width = TabbyWidth, cap = StrokeCap.Round))
        drawPath(CatWhiskers, CatWhisker, style = Stroke(width = WhiskerWidth, cap = StrokeCap.Round))
        if (FaceProp.Blush in mood.props) {
            ellipse(LeftCheekCx, CheekCy, CheekRx, CheekRy, CatCheek, CheekAlpha)
            ellipse(RightCheekCx, CheekCy, CheekRx, CheekRy, CatCheek, CheekAlpha)
        }
        drawEyes(mood.eyes)
        if (mood.mouth == MouthStyle.Smile) strokePath(CatSmile, CatSmileWidth) else drawMouth(mood.mouth)
        mood.props.filter { it != FaceProp.Blush }.forEach { drawProp(it, moodColor) }
        drawPath(CatNose, BunnyOutline, style = Fill)
        drawPath(CatNose, BunnyOutline, style = Stroke(width = NoseWidth, join = StrokeJoin.Round))
        drawHalo(mood.props, CatHeadCx, CatHaloCy, CatHaloRx)
    }
}

private fun DrawScope.drawCatEar(folded: Boolean) {
    if (folded) {
        translate(FoldDx, FoldDy) {
            rotate(FoldDegrees, FoldPivot) { drawCatEarShape() }
        }
    } else {
        drawCatEarShape()
    }
}

private fun DrawScope.drawCatEarShape() {
    drawPath(CatEar, CatFur)
    drawPath(CatEar, CatOutline, style = outlineStroke(OutlineWidth))
    drawPath(CatEarInside, CatInnerEar)
    drawPath(CatEarInside, CatInnerEar, style = outlineStroke(InnerEarWidth))
}
