package com.leafypuff.ui.editor

import androidx.compose.runtime.Immutable
import com.leafypuff.core.ForeignStickerDraft
import com.leafypuff.domain.Character
import com.leafypuff.domain.Mood
import com.leafypuff.ui.editor.lettering.ForeignLettering
import com.leafypuff.ui.editor.lettering.PlacedLettering
import com.leafypuff.ui.editor.sticker.PlacedSticker
import kotlinx.datetime.LocalDate

@Immutable
data class EntryDraft(
    val id: String?,
    val date: LocalDate,
    val mood: Mood,
    val title: String,
    val body: String,
    val tags: List<String>,
    val weather: String?,
    val location: String?,
    val stickers: List<PlacedSticker> = emptyList(),
    val letterings: List<PlacedLettering> = emptyList(),
    val foreignLetterings: List<ForeignLettering> = emptyList(),
    val character: Character = Character.Bunny,
    val foreignCharacter: String? = null,
    val foreignStickers: List<ForeignStickerDraft> = emptyList(),
    val fresh: Boolean = false,
)

fun EntryDraft.picked(mood: Mood, character: Character): EntryDraft =
    copy(mood = mood, character = character, foreignCharacter = null)
