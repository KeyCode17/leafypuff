package com.leafypuff.ui.common

import androidx.compose.runtime.Composable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import com.leafypuff.domain.Character
import com.leafypuff.domain.Mood

@Composable
fun MoodFace(mood: Mood, character: Character, modifier: Modifier = Modifier) {
    when (character) {
        Character.Bunny -> BunnyFace(mood, modifier)
        Character.Cat -> CatFace(mood, modifier)
        Character.Turtle -> TurtleFace(mood, modifier)
    }
}

val LocalFavouriteCharacter = staticCompositionLocalOf { Character.Bunny }
