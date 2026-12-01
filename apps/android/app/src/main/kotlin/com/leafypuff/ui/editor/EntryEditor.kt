package com.leafypuff.ui.editor

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.unit.dp
import com.leafypuff.theme.LocalLeafyColors
import com.leafypuff.ui.editor.lettering.LetteringDrawer
import com.leafypuff.ui.editor.lettering.LetteringLayer
import com.leafypuff.ui.editor.lettering.MaxHeadersPerEntry
import com.leafypuff.ui.editor.lettering.PlacedLettering
import com.leafypuff.ui.editor.lettering.dropLettering
import com.leafypuff.ui.editor.lettering.dropLetteringAt
import com.leafypuff.ui.editor.sticker.StickerId
import com.leafypuff.ui.editor.sticker.StickerLayer
import com.leafypuff.ui.editor.sticker.dropSticker
import com.leafypuff.ui.photo.EntryPhoto
import com.leafypuff.ui.photo.PhotoPlacement
import com.leafypuff.ui.settings.StickerPack

private val ScreenGutter = 24.dp
private val ScrollBottomPadding = 28.dp

private val PlacementCanvasHeight = 420.dp
private val PlacementRoomBelowNote = 180.dp

@Composable
fun EntryEditor(
    draft: EntryDraft,
    onDraftChange: (EntryDraft) -> Unit,
    onSave: () -> Unit,
    onClose: () -> Unit,
    onDelete: (() -> Unit)? = null,
    onMoodClick: () -> Unit,
    onDateClick: () -> Unit,
    onWeatherClick: () -> Unit,
    onLocationClick: () -> Unit,
    onAddPhoto: () -> Unit,
    photos: List<EntryPhoto> = emptyList(),
    onRemovePhoto: ((String) -> Unit)? = null,
    onFramePhoto: ((String) -> Unit)? = null,
    onMakeCover: ((String) -> Unit)? = null,
    onPlaceFreely: ((String) -> Unit)? = null,
    onPlacementChange: ((String, PhotoPlacement) -> Unit)? = null,
    onPutBack: ((String) -> Unit)? = null,
    onCropPlaced: ((String) -> Unit)? = null,
    originals: Map<String, ImageBitmap> = emptyMap(),
    stickerPack: StickerPack = StickerPack.Mixed,
    modifier: Modifier = Modifier,
) {
    var tool by remember { mutableStateOf<EditorTool?>(null) }
    var lastTool by remember { mutableStateOf(EditorTool.Hashtag) }
    var selectedSticker by remember { mutableStateOf<String?>(null) }
    var selectedPhoto by remember { mutableStateOf<String?>(null) }
    var picked by remember { mutableStateOf<Rect?>(null) }
    var rootOrigin by remember { mutableStateOf(Offset.Zero) }
    var activeLettering by remember(draft.id) { mutableStateOf<String?>(null) }
    var canvasHeight by remember { mutableStateOf(0) }
    var noteHeight by remember { mutableStateOf(0) }

    fun openLettering(key: String) {
        activeLettering = key
        tool = EditorTool.Lettering
        lastTool = EditorTool.Lettering
    }

    fun addLettering() {
        if (draft.letterings.size >= MaxHeadersPerEntry) return
        val word = draft.date.dayOfWeek.name.lowercase().replaceFirstChar { it.uppercase() }
        val fraction = if (canvasHeight > 0) noteHeight.toFloat() / canvasHeight else 0.5f
        val dropped = dropLettering(word, draft.letterings.size, dropLetteringAt(draft.letterings.size, fraction))
        onDraftChange(draft.copy(letterings = draft.letterings + dropped))
        openLettering(dropped.key)
    }

    fun changeLettering(changed: PlacedLettering) {
        onDraftChange(draft.copy(letterings = draft.letterings.map { if (it.key == changed.key) changed else it }))
    }

    LaunchedEffect(draft.id) {
        selectedSticker = null
        selectedPhoto = null
        picked = null
    }

    Box(
        modifier = modifier
            .fillMaxSize()
            .background(LocalLeafyColors.current.bg)
            .imePadding()
            .onGloballyPositioned { rootOrigin = it.positionInWindow() }
            .pointerInput(Unit) {
                awaitPointerEventScope {
                    while (true) {
                        val event = awaitPointerEvent(PointerEventPass.Initial)
                        if (event.type != PointerEventType.Press) {
                            continue
                        }
                        val at = event.changes.first().position + rootOrigin
                        if (picked?.contains(at) != true) {
                            selectedSticker = null
                            selectedPhoto = null
                            picked = null
                        }
                    }
                }
            },
    ) {
        Column(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = ScreenGutter)
                .padding(bottom = ScrollBottomPadding),
        ) {
            EntryEditorHeader(
                title = if (draft.fresh) "New Entry" else "Edit Entry",
                onClose = onClose,
                onSave = onSave,
                onDelete = onDelete,
            )

            EntryMetaBlock(
                date = draft.date,
                mood = draft.mood,
                character = draft.character,
                weather = draft.weather,
                location = draft.location,
                onDateClick = onDateClick,
                onMoodClick = onMoodClick,
                onWeatherClick = onWeatherClick,
                onLocationClick = onLocationClick,
            )

            Box(
                modifier = Modifier
                    .heightIn(min = PlacementCanvasHeight)
                    .onSizeChanged { canvasHeight = it.height },
            ) {
                EntryNoteCard(
                    modifier = Modifier
                        .padding(bottom = PlacementRoomBelowNote)
                        .onSizeChanged { noteHeight = it.height },
                    title = draft.title,
                    body = draft.body,
                    tags = draft.tags,
                    photos = photos,
                    onRemovePhoto = onRemovePhoto,
                    onFramePhoto = onFramePhoto,
                    onMakeCover = onMakeCover,
                    onPlaceFreely = onPlaceFreely,
                    onTitleChange = { onDraftChange(draft.copy(title = it)) },
                    onBodyChange = { onDraftChange(draft.copy(body = it)) },
                    onRemoveTag = { index ->
                        onDraftChange(
                            draft.copy(tags = draft.tags.filterIndexed { at, _ -> at != index }),
                        )
                    },
                )

                PhotoLayer(
                    modifier = Modifier.matchParentSize(),
                    photos = photos,
                    originals = originals,
                    selectedId = selectedPhoto,
                    onSelect = { selectedPhoto = it },
                    onCrop = { id -> onCropPlaced?.invoke(id) },
                    onBounds = { picked = it },
                    onChange = { id, placed -> onPlacementChange?.invoke(id, placed) },
                    onPutBack = { id -> onPutBack?.invoke(id) },
                )

                StickerLayer(
                    stickers = draft.stickers,
                    selectedKey = selectedSticker,
                    onSelect = { selectedSticker = it },
                    onBounds = { picked = it },
                    onChange = { moved ->
                        onDraftChange(
                            draft.copy(
                                stickers = draft.stickers.map { placed ->
                                    when (placed.key) {
                                        moved.key -> moved
                                        else -> placed
                                    }
                                },
                            ),
                        )
                    },
                    onRemove = { key ->
                        onDraftChange(draft.copy(stickers = draft.stickers.filter { it.key != key }))
                    },
                    modifier = Modifier.matchParentSize(),
                )

                LetteringLayer(
                    letterings = draft.letterings,
                    activeKey = if (tool == EditorTool.Lettering) activeLettering else null,
                    onActivate = { openLettering(it) },
                    onChange = { changeLettering(it) },
                    onRemove = { gone ->
                        onDraftChange(draft.copy(letterings = draft.letterings.filter { it.key != gone }))
                        activeLettering = null
                        tool = null
                    },
                    modifier = Modifier.matchParentSize(),
                )
            }
        }

        Column(modifier = Modifier.fillMaxWidth()) {
            AnimatedVisibility(
                visible = tool != null,
                enter = slideInVertically(
                    animationSpec = editorSlideSpec(),
                    initialOffsetY = { it },
                ),
                exit = slideOutVertically(
                    animationSpec = editorSlideSpec(),
                    targetOffsetY = { it },
                ),
            ) {
                when (lastTool) {
                    EditorTool.Sticker -> StickerTrayDrawer(
                        pack = stickerPack,
                        character = draft.character,
                        onPick = { picked ->
                            val dropped = dropSticker(
                                sticker = picked,
                                index = draft.stickers.size,
                                key = stickerKey(picked, draft.stickers.size),
                            )
                            onDraftChange(draft.copy(stickers = draft.stickers + dropped))
                            selectedSticker = dropped.key
                        },
                    )
                    EditorTool.Lettering -> draft.letterings.firstOrNull { it.key == activeLettering }?.let { open ->
                        LetteringDrawer(
                            lettering = open,
                            canAddAnother = draft.letterings.size < MaxHeadersPerEntry,
                            onChange = { changeLettering(it) },
                            onAddAnother = { addLettering() },
                        )
                    }
                    EditorTool.Hashtag -> HashtagPanel(
                        selected = draft.tags,
                        onAddTag = { tag -> onDraftChange(draft.copy(tags = draft.tags + tag)) },
                    )
                }
            }

            EntryToolbar(
                tool = tool,
                onToggleTool = { picked ->
                    when {
                        picked == EditorTool.Lettering && tool != EditorTool.Lettering -> {
                            val existing = draft.letterings.firstOrNull { it.key == activeLettering }
                                ?: draft.letterings.lastOrNull()
                            if (existing == null) addLettering() else openLettering(existing.key)
                        }
                        else -> {
                            tool = if (tool == picked) null else picked
                            lastTool = picked
                        }
                    }
                },
                onAddPhoto = onAddPhoto,
            )
        }
        }
    }
}

private fun stickerKey(sticker: StickerId, ordinal: Int): String = "${sticker.id}-$ordinal"
