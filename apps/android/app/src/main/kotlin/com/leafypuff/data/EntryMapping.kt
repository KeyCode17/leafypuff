package com.leafypuff.data

import java.util.UUID

import com.leafypuff.core.EntryDraft as CoreDraft
import com.leafypuff.core.PhotoDraft
import com.leafypuff.domain.Entry
import com.leafypuff.ui.editor.EntryDraft as UiDraft

fun CoreDraft.toEntry(): Entry = Entry(
    id = id,
    date = date,
    mood = mood.toDomain(),
    title = title,
    body = body,
    tags = tags,
    coverPhotoId = photos.minByOrNull { it.ordinal }?.id,
    weather = weather,
    location = location,
    character = character.toDomain(),
)

fun CoreDraft.toUiDraft(): UiDraft = UiDraft(
    id = id,
    date = date,
    mood = mood.toDomain(),
    title = title,
    body = body,
    tags = tags,
    weather = weather?.label(),
    location = location?.label(),
    stickers = stickers.map { it.toPlaced() },
    letterings = letterings.map { it.toPlaced() },
    foreignLetterings = foreignLetterings.map { it.toUi() },
    character = character.toDomain(),
    foreignCharacter = foreignCharacter,
    foreignStickers = foreignStickers,
)

fun CoreDraft.photoIds(): List<String> = photos.sortedBy { it.ordinal }.map { it.id }

fun UiDraft.toCoreDraft(photoIds: List<String>): CoreDraft = CoreDraft(
    id = id ?: UUID.randomUUID().toString(),
    date = date,
    mood = mood.toCore(),
    title = title,
    body = body,
    tags = tags,
    weather = weatherFromLabel(weather),
    location = locationFromLabel(location),
    photos = photoIds.mapIndexed { index, photoId ->
        PhotoDraft(id = photoId, path = "", ordinal = index)
    },
    stickers = stickers.map { it.toCoreSticker() },
    character = character.toCore(),
    foreignCharacter = foreignCharacter,
    foreignStickers = foreignStickers,
).let { draft ->
    val (texts, foreign) = toCoreLetterings(letterings, foreignLetterings)
    draft.copy(letterings = texts, foreignLetterings = foreign)
}
