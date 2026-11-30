package com.leafypuff.ui.editor.lettering

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.leafypuff.theme.LeafyTheme
import com.leafypuff.theme.LocalLeafyColors

private const val FrameWidth = 375
private const val FrameHeight = 620
private val NoteHeight = 260.dp
private val FrameGutter = 24.dp

private val PreviewHeader = dropLettering("Monday", 0, 0.12 to 0.2).restyled(3..5) {
    it.copy(effect = LetteringEffect.Highlight.id)
}.copy(frame = LetteringFrame.Sparkle.id)

@Preview(name = "Lettering on light", widthDp = FrameWidth, heightDp = FrameHeight)
@Composable
private fun LetteringLightPreview() {
    LetteringFrameSample(dark = false)
}

@Preview(name = "Lettering on dark", widthDp = FrameWidth, heightDp = FrameHeight)
@Composable
private fun LetteringDarkPreview() {
    LetteringFrameSample(dark = true)
}

@Composable
private fun LetteringFrameSample(dark: Boolean) {
    LeafyTheme(darkOverride = dark) {
        var header by remember { mutableStateOf(PreviewHeader) }
        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(LocalLeafyColors.current.bg),
            verticalArrangement = Arrangement.spacedBy(FrameGutter),
        ) {
            Box(
                modifier = Modifier
                    .padding(horizontal = FrameGutter)
                    .fillMaxWidth()
                    .height(NoteHeight),
            ) {
                LetteringLayer(
                    letterings = listOf(header),
                    activeKey = header.key,
                    onActivate = {},
                    onChange = { header = it },
                    onRemove = {},
                )
            }
            LetteringDrawer(
                lettering = header,
                canAddAnother = true,
                onChange = { header = it },
                onAddAnother = {},
            )
        }
    }
}
