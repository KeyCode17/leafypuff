package com.leafypuff.ui.editor.lettering

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.leafypuff.theme.LocalLeafyColors
import com.leafypuff.ui.editor.sticker.PlacedFrame
import com.leafypuff.ui.editor.sticker.clampStickerPosition
import com.leafypuff.ui.editor.sticker.fractionOf
import com.leafypuff.ui.editor.sticker.snapRotation

private const val NaturalSize = 40f

@Composable
fun LetteringLayer(
    letterings: List<PlacedLettering>,
    activeKey: String?,
    onActivate: (String) -> Unit,
    onChange: (PlacedLettering) -> Unit,
    onRemove: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val density = LocalDensity.current
    var layerWidth by remember { mutableFloatStateOf(0f) }
    var layerHeight by remember { mutableFloatStateOf(0f) }

    Box(
        modifier = modifier
            .fillMaxSize()
            .onSizeChanged {
                with(density) {
                    layerWidth = it.width.toDp().value
                    layerHeight = it.height.toDp().value
                }
            },
    ) {
        letterings.forEach { placed ->
            key(placed.key) {
                PlacedLetteringBox(
                    lettering = placed,
                    active = placed.key == activeKey,
                    layerWidth = layerWidth,
                    layerHeight = layerHeight,
                    onActivate = onActivate,
                    onChange = onChange,
                    onRemove = onRemove,
                )
            }
        }
    }
}

@Composable
private fun PlacedLetteringBox(
    lettering: PlacedLettering,
    active: Boolean,
    layerWidth: Float,
    layerHeight: Float,
    onActivate: (String) -> Unit,
    onChange: (PlacedLettering) -> Unit,
    onRemove: (String) -> Unit,
) {
    val density = LocalDensity.current
    val current by rememberUpdatedState(lettering)
    val width by rememberUpdatedState(layerWidth)
    val height by rememberUpdatedState(layerHeight)
    var measured by remember { mutableStateOf(Pair(1f, 1f)) }
    val boxWidth by rememberUpdatedState(measured.first)
    val boxHeight by rememberUpdatedState(measured.second)

    PlacedFrame(
        x = lettering.x.toFloat(),
        y = lettering.y.toFloat(),
        size = measured.first,
        height = measured.second,
        rotation = lettering.rotation.toFloat(),
        selected = active,
        layerWidth = layerWidth,
        layerHeight = layerHeight,
        onSelect = { onActivate(current.key) },
        onMove = { deltaX, deltaY ->
            onChange(
                current.copy(
                    x = clampStickerPosition(current.x.toFloat() + fractionOf(deltaX, width), boxWidth, width).toDouble(),
                    y = clampStickerPosition(current.y.toFloat() + fractionOf(deltaY, height), boxHeight, height).toDouble(),
                ),
            )
        },
        onRotate = { onChange(current.copy(rotation = snapRotation(it).toDouble())) },
        onResize = { next -> onChange(current.copy(scale = rescaledTo(current.scale, boxWidth, next))) },
        onRemove = { onRemove(current.key) },
        onBounds = {},
    ) {
        Box(
            modifier = Modifier
                .align(Alignment.Center)
                .requiredSize(width = measured.first.dp, height = measured.second.dp)
                .graphicsLayer { rotationZ = lettering.rotation.toFloat() }
                .semantics { contentDescription = "Header ${lettering.text}" },
            contentAlignment = Alignment.Center,
        ) {
            LetteringArt(
                text = lettering.text,
                runs = lettering.runs,
                frame = lettering.frame,
                frameColor = lettering.frameColor,
                fontSize = (NaturalSize * lettering.scale.toFloat()).sp,
                outlineInk = LocalLeafyColors.current.ink,
                modifier = Modifier
                    .wrapContentSize(unbounded = true)
                    .onSizeChanged {
                        with(density) {
                            measured = Pair(maxOf(1f, it.width.toDp().value), maxOf(1f, it.height.toDp().value))
                        }
                    },
            )
        }
    }
}
