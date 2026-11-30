package com.leafypuff.ui.editor

import com.leafypuff.domain.Character
import com.leafypuff.ui.common.LocalFavouriteCharacter
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.statusBarsPadding
import java.util.UUID

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.Modifier
import com.leafypuff.domain.Mood
import com.leafypuff.ui.common.ToastOverlay
import com.leafypuff.ui.common.ToastRequest
import com.leafypuff.ui.common.exifPromptToast
import com.leafypuff.ui.common.photoRefusedToast
import com.leafypuff.ui.mood.MoodPickerOverlay
import com.leafypuff.ui.photo.EntryPhoto
import com.leafypuff.ui.photo.PhotoCropped
import com.leafypuff.ui.photo.PhotoCover
import com.leafypuff.ui.photo.inCoverOrder
import com.leafypuff.ui.photo.placed
import com.leafypuff.ui.photo.PhotoLibrary
import com.leafypuff.ui.photo.rememberPhotoPicker
import com.leafypuff.ui.popups.DatePopup
import com.leafypuff.ui.popups.LocationOptions
import com.leafypuff.ui.popups.LocationTitle
import com.leafypuff.ui.popups.OptionPopup
import com.leafypuff.ui.popups.WeatherOptions
import com.leafypuff.ui.popups.WeatherTitle
import com.leafypuff.ui.settings.StickerPack
import kotlinx.coroutines.launch
import kotlinx.datetime.LocalDate

private enum class MetaPopup { Date, Weather, Location }

@Composable
fun EntryComposer(
    open: Boolean,
    today: LocalDate,
    library: PhotoLibrary,
    onClose: () -> Unit,
    onSave: (EntryDraft, List<EntryPhoto>) -> Unit,
    onDelete: (String) -> Unit,
    onFramePhoto: (String) -> Unit,
    onCropPlaced: (String) -> Unit,
    refreshedCover: PhotoCover?,
    refreshedPlacement: PhotoCropped?,
    modifier: Modifier = Modifier,
    existing: EntryDraft? = null,
    existingPhotos: List<EntryPhoto> = emptyList(),
    stickerPack: StickerPack = StickerPack.Mixed,
) {
    val scope = rememberCoroutineScope()
    val blocker = remember { MutableInteractionSource() }
    val favourite = LocalFavouriteCharacter.current
    var draft by remember { mutableStateOf(blankDraft(today, favourite)) }
    var editing by remember { mutableStateOf(false) }
    var photos by remember { mutableStateOf(emptyList<EntryPhoto>()) }

    var toast by remember { mutableStateOf<ToastRequest?>(null) }
    var asking by remember { mutableStateOf(false) }
    var promptedDay by remember { mutableStateOf<LocalDate?>(null) }

    var popup by remember { mutableStateOf<MetaPopup?>(null) }

    LaunchedEffect(refreshedCover) {
        val fresh = refreshedCover ?: return@LaunchedEffect
        photos = photos.map { photo ->
            when (photo.id) {
                fresh.id -> photo.copy(cover = fresh.cover)
                else -> photo
            }
        }
    }

    LaunchedEffect(refreshedPlacement) {
        val fresh = refreshedPlacement ?: return@LaunchedEffect
        photos = photos.map { photo ->
            val placed = photo.place
            when {
                photo.id == fresh.id && placed != null ->
                    photo.copy(place = placed.copy(crop = fresh.crop, ratio = fresh.ratio))
                else -> photo
            }
        }
    }

    var originals by remember { mutableStateOf(mapOf<String, ImageBitmap>()) }
    val wanting = photos.filter { it.place?.crop != null }.map { it.id }.toSet()
    LaunchedEffect(wanting) {
        val missing = wanting - originals.keys
        for (id in missing) {
            library.original(id)?.let { held -> originals = originals + (id to held) }
        }
    }

    if (open) {
        BackHandler {
            when {
                popup != null -> popup = null
                !editing -> editing = true
                else -> onClose()
            }
        }
    }

    val addPhoto = rememberPhotoPicker { bytes ->
        scope.launch {
            val picked = library.import(bytes)
            if (picked == null) {
                toast = photoRefusedToast()
                return@launch
            }
            photos = photos + picked
            val day = picked.takenOn
            if (day != null) {
                promptedDay = day
                toast = exifPromptToast(day)
                asking = true
            }
        }
    }

    LaunchedEffect(open, existing) {
        if (open) {
            draft = existing ?: blankDraft(today, favourite)
            editing = existing != null
            photos = existingPhotos
            asking = false
            popup = null
        }
    }

    Box(
        modifier = if (open) {
            modifier.clickable(interactionSource = blocker, indication = null, onClick = { })
        } else {
            modifier
        },
    ) {
        MoodPickerOverlay(
            visible = open && !editing,
            entryDate = draft.date,
            character = draft.character,
            onPick = { mood, character ->
                draft = draft.copy(mood = mood, character = character)
                editing = true
            },
            onClose = onClose,
            onDateClick = { popup = MetaPopup.Date },
            modifier = Modifier.statusBarsPadding(),
        )

        EntryEditorOverlay(
            visible = open && editing,
            draft = draft,
            onDraftChange = { draft = it },
            onSave = { onSave(draft, photos.inCoverOrder()) },
            onClose = onClose,
            onDelete = draft.id?.takeIf { !draft.fresh }?.let { id -> { onDelete(id) } },
            onMoodClick = { editing = false },
            onDateClick = { popup = MetaPopup.Date },
            onWeatherClick = { popup = MetaPopup.Weather },
            onLocationClick = { popup = MetaPopup.Location },
            onAddPhoto = addPhoto,
            photos = photos,
            onRemovePhoto = { id -> photos = photos.filterNot { it.id == id } },
            onFramePhoto = onFramePhoto,
            onCropPlaced = onCropPlaced,
            originals = originals,
            onPlaceFreely = { id ->
                val placed = photos.placed().size
                photos = photos.map { photo ->
                    when (photo.id) {
                        id -> photo.copy(place = droppedPlacement(placed))
                        else -> photo
                    }
                }
            },
            onPlacementChange = { id, placed ->
                photos = photos.map { photo ->
                    when (photo.id) {
                        id -> photo.copy(place = placed)
                        else -> photo
                    }
                }
            },
            onPutBack = { id ->
                photos = photos.map { photo ->
                    when (photo.id) {
                        id -> photo.copy(place = null)
                        else -> photo
                    }
                }
            },
            onMakeCover = { id ->
                val chosen = photos.firstOrNull { it.id == id }
                if (chosen != null) {
                    photos = listOf(chosen) + photos.filterNot { it.id == id }
                }
            },
            stickerPack = stickerPack,
            modifier = Modifier.statusBarsPadding(),
        )

        if (open) {
            MetaPopupHost(
                popup = popup,
                draft = draft,
                onDraftChange = { draft = it },
                onDismiss = { popup = null },
            )
        }

        ToastOverlay(
            visible = open && asking,
            request = toast,
            onAccept = {
                promptedDay?.let { day -> draft = draft.copy(date = day) }
                asking = false
            },
            onDismiss = { asking = false },
        )
    }
}

@Composable
private fun MetaPopupHost(
    popup: MetaPopup?,
    draft: EntryDraft,
    onDraftChange: (EntryDraft) -> Unit,
    onDismiss: () -> Unit,
) {
    when (popup) {
        null -> Unit

        MetaPopup.Date -> DatePopup(
            selected = draft.date,
            onSelect = {
                onDraftChange(draft.copy(date = it))
                onDismiss()
            },
            onDismiss = onDismiss,
        )

        MetaPopup.Weather -> OptionPopup(
            title = WeatherTitle,
            options = WeatherOptions,
            selected = draft.weather,
            onSelect = {
                onDraftChange(draft.copy(weather = it))
                onDismiss()
            },
            onDismiss = onDismiss,
        )

        MetaPopup.Location -> OptionPopup(
            title = LocationTitle,
            options = LocationOptions,
            selected = draft.location,
            onSelect = {
                onDraftChange(draft.copy(location = it))
                onDismiss()
            },
            onDismiss = onDismiss,
        )
    }
}

private fun blankDraft(today: LocalDate, favourite: Character): EntryDraft = EntryDraft(
    character = favourite,
    id = UUID.randomUUID().toString(),
    fresh = true,
    date = today,
    mood = Mood.Happy,
    title = "",
    body = "",
    tags = emptyList(),
    weather = "Sunny",
    location = "Home",
)
