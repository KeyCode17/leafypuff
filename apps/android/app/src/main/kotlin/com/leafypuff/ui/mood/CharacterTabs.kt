package com.leafypuff.ui.mood

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.leafypuff.domain.Character
import com.leafypuff.domain.Mood
import com.leafypuff.theme.LeafyShapes
import com.leafypuff.theme.LocalLeafyColors
import com.leafypuff.theme.LocalLeafyTypography
import com.leafypuff.ui.common.MoodFace

private val TrackPadding = 3.dp
private val TabPadding = 7.dp
private val TabGap = 4.dp
private val TabFaceSize = 18.dp
private val SelectedLift = 1.dp

@Composable
fun CharacterTabs(selected: Character, onSelect: (Character) -> Unit, modifier: Modifier = Modifier) {
    val colors = LocalLeafyColors.current
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(LeafyShapes.chip)
            .background(colors.soft2)
            .padding(TrackPadding),
    ) {
        Character.entries.forEach { character ->
            CharacterTab(
                character = character,
                selected = character == selected,
                onClick = { onSelect(character) },
                modifier = Modifier.weight(1f),
            )
        }
    }
}

@Composable
private fun CharacterTab(character: Character, selected: Boolean, onClick: () -> Unit, modifier: Modifier) {
    val colors = LocalLeafyColors.current
    val label = LocalLeafyTypography.current.chipLabel.copy(fontWeight = FontWeight.W600)
    val lifted = if (selected) {
        Modifier
            .shadow(SelectedLift, LeafyShapes.chip)
            .clip(LeafyShapes.chip)
            .background(colors.sheet)
    } else {
        Modifier.clip(LeafyShapes.chip)
    }
    Row(
        modifier = modifier
            .then(lifted)
            .semantics { this.selected = selected }
            .clickable(role = Role.Tab, onClick = onClick)
            .padding(vertical = TabPadding),
        horizontalArrangement = Arrangement.spacedBy(TabGap, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        MoodFace(Mood.Happy, character, Modifier.size(TabFaceSize))
        Text(text = character.label, style = label, color = if (selected) colors.ink else colors.ink2)
    }
}
