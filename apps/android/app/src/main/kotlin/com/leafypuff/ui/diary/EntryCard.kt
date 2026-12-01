package com.leafypuff.ui.diary

import com.leafypuff.ui.common.MoodFace
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.leafypuff.ui.crop.PhotoFraming
import com.leafypuff.domain.Entry
import com.leafypuff.theme.LeafyShapes
import com.leafypuff.theme.LocalLeafyColors
import com.leafypuff.theme.LocalLeafyTypography
import com.leafypuff.data.label
import com.leafypuff.ui.common.formatEntryDate
import com.leafypuff.ui.popups.glyph

private val CoverShape = RoundedCornerShape(18.dp)
private val MetaGap = 8.dp
private val MetaGlyphSize = 15.dp

@Composable
fun EntryCard(
    entry: Entry,
    cover: ImageBitmap? = null,
    onOpen: () -> Unit = { },
    modifier: Modifier = Modifier,
) {
    val colors = LocalLeafyColors.current
    val typography = LocalLeafyTypography.current

    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(LeafyShapes.card)
            .background(colors.sheet)
            .clickable(onClick = onOpen)
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (cover != null) {
            CoverPhoto(cover)
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(MetaGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = formatEntryDate(entry.date).uppercase(),
                    style = typography.metaLabel,
                    color = colors.ink3,
                )
                entry.weather?.let { MetaGlyph(glyph = it.glyph(), label = it.label()) }
                entry.location?.let { MetaGlyph(glyph = it.glyph(), label = it.label()) }
            }
            MoodChip(entry)
        }

        Text(text = entry.title, style = typography.cardTitle, color = colors.ink)

        Text(
            text = entry.body,
            style = typography.body,
            color = colors.ink2,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )

        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            entry.tags.forEach { tag -> TagChip(tag) }
        }
    }
}

@Composable
private fun MetaGlyph(glyph: ImageVector, label: String) {
    Icon(
        imageVector = glyph,
        contentDescription = label,
        tint = LocalLeafyColors.current.ink3,
        modifier = Modifier.size(MetaGlyphSize),
    )
}

@Composable
private fun CoverPhoto(cover: ImageBitmap) {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .aspectRatio(PhotoFraming.CoverAspect)
            .clip(CoverShape)
            .background(LocalLeafyColors.current.soft2),
    ) {
        Image(
            bitmap = cover,
            contentDescription = null,
            contentScale = ContentScale.Crop,
            alignment = Alignment.TopCenter,
            modifier = Modifier.fillMaxSize(),
        )
    }
}

@Composable
private fun MoodChip(entry: Entry) {
    val colors = LocalLeafyColors.current

    Row(
        modifier = Modifier
            .clip(LeafyShapes.chip)
            .background(colors.soft2)
            .padding(horizontal = 10.dp, vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        MoodFace(mood = entry.mood, character = entry.character, modifier = Modifier.size(22.dp))
        Text(
            text = entry.mood.label,
            style = LocalLeafyTypography.current.chipLabel,
            color = colors.ink2,
        )
    }
}

@Composable
private fun TagChip(tag: String) {
    val colors = LocalLeafyColors.current

    Text(
        text = tag,
        style = LocalLeafyTypography.current.chipLabel,
        color = colors.accentDeep,
        modifier = Modifier
            .clip(LeafyShapes.chip)
            .background(colors.soft)
            .padding(horizontal = 10.dp, vertical = 4.dp),
    )
}
