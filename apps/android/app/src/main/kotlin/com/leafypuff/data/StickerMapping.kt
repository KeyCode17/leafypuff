package com.leafypuff.data

import com.leafypuff.core.Sticker
import com.leafypuff.ui.editor.sticker.PlacedSticker
import com.leafypuff.core.StickerDraft as CoreSticker
import com.leafypuff.ui.editor.sticker.StickerId

fun StickerId.toCore(): Sticker = when (this) {
    StickerId.BunSit -> Sticker.BUN_SIT
    StickerId.BunSleep -> Sticker.BUN_SLEEP
    StickerId.Carrot -> Sticker.CARROT
    StickerId.Heart -> Sticker.HEART
    StickerId.Star -> Sticker.STAR
    StickerId.Cloud -> Sticker.CLOUD
    StickerId.Flower -> Sticker.FLOWER
    StickerId.Moon -> Sticker.MOON
    StickerId.MoodHappy -> Sticker.MOOD_HAPPY
    StickerId.MoodCalm -> Sticker.MOOD_CALM
    StickerId.MoodGrateful -> Sticker.MOOD_GRATEFUL
    StickerId.MoodExcited -> Sticker.MOOD_EXCITED
    StickerId.MoodOkay -> Sticker.MOOD_OKAY
    StickerId.MoodTired -> Sticker.MOOD_TIRED
    StickerId.MoodAnxious -> Sticker.MOOD_ANXIOUS
    StickerId.MoodSad -> Sticker.MOOD_SAD
    StickerId.MoodAngry -> Sticker.MOOD_ANGRY
    StickerId.MoodSick -> Sticker.MOOD_SICK
    StickerId.MoodLonely -> Sticker.MOOD_LONELY
    StickerId.MoodLoved -> Sticker.MOOD_LOVED
    StickerId.CatHappy -> Sticker.CAT_HAPPY
    StickerId.CatCalm -> Sticker.CAT_CALM
    StickerId.CatGrateful -> Sticker.CAT_GRATEFUL
    StickerId.CatExcited -> Sticker.CAT_EXCITED
    StickerId.CatOkay -> Sticker.CAT_OKAY
    StickerId.CatTired -> Sticker.CAT_TIRED
    StickerId.CatAnxious -> Sticker.CAT_ANXIOUS
    StickerId.CatSad -> Sticker.CAT_SAD
    StickerId.CatAngry -> Sticker.CAT_ANGRY
    StickerId.CatSick -> Sticker.CAT_SICK
    StickerId.CatLonely -> Sticker.CAT_LONELY
    StickerId.CatLoved -> Sticker.CAT_LOVED
    StickerId.TurtleHappy -> Sticker.TURTLE_HAPPY
    StickerId.TurtleCalm -> Sticker.TURTLE_CALM
    StickerId.TurtleGrateful -> Sticker.TURTLE_GRATEFUL
    StickerId.TurtleExcited -> Sticker.TURTLE_EXCITED
    StickerId.TurtleOkay -> Sticker.TURTLE_OKAY
    StickerId.TurtleTired -> Sticker.TURTLE_TIRED
    StickerId.TurtleAnxious -> Sticker.TURTLE_ANXIOUS
    StickerId.TurtleSad -> Sticker.TURTLE_SAD
    StickerId.TurtleAngry -> Sticker.TURTLE_ANGRY
    StickerId.TurtleSick -> Sticker.TURTLE_SICK
    StickerId.TurtleLonely -> Sticker.TURTLE_LONELY
    StickerId.TurtleLoved -> Sticker.TURTLE_LOVED
}

fun Sticker.toUi(): StickerId = when (this) {
    Sticker.BUN_SIT -> StickerId.BunSit
    Sticker.BUN_SLEEP -> StickerId.BunSleep
    Sticker.CARROT -> StickerId.Carrot
    Sticker.HEART -> StickerId.Heart
    Sticker.STAR -> StickerId.Star
    Sticker.CLOUD -> StickerId.Cloud
    Sticker.FLOWER -> StickerId.Flower
    Sticker.MOON -> StickerId.Moon
    Sticker.MOOD_HAPPY -> StickerId.MoodHappy
    Sticker.MOOD_CALM -> StickerId.MoodCalm
    Sticker.MOOD_GRATEFUL -> StickerId.MoodGrateful
    Sticker.MOOD_EXCITED -> StickerId.MoodExcited
    Sticker.MOOD_OKAY -> StickerId.MoodOkay
    Sticker.MOOD_TIRED -> StickerId.MoodTired
    Sticker.MOOD_ANXIOUS -> StickerId.MoodAnxious
    Sticker.MOOD_SAD -> StickerId.MoodSad
    Sticker.MOOD_ANGRY -> StickerId.MoodAngry
    Sticker.MOOD_SICK -> StickerId.MoodSick
    Sticker.MOOD_LONELY -> StickerId.MoodLonely
    Sticker.MOOD_LOVED -> StickerId.MoodLoved
    Sticker.CAT_HAPPY -> StickerId.CatHappy
    Sticker.CAT_CALM -> StickerId.CatCalm
    Sticker.CAT_GRATEFUL -> StickerId.CatGrateful
    Sticker.CAT_EXCITED -> StickerId.CatExcited
    Sticker.CAT_OKAY -> StickerId.CatOkay
    Sticker.CAT_TIRED -> StickerId.CatTired
    Sticker.CAT_ANXIOUS -> StickerId.CatAnxious
    Sticker.CAT_SAD -> StickerId.CatSad
    Sticker.CAT_ANGRY -> StickerId.CatAngry
    Sticker.CAT_SICK -> StickerId.CatSick
    Sticker.CAT_LONELY -> StickerId.CatLonely
    Sticker.CAT_LOVED -> StickerId.CatLoved
    Sticker.TURTLE_HAPPY -> StickerId.TurtleHappy
    Sticker.TURTLE_CALM -> StickerId.TurtleCalm
    Sticker.TURTLE_GRATEFUL -> StickerId.TurtleGrateful
    Sticker.TURTLE_EXCITED -> StickerId.TurtleExcited
    Sticker.TURTLE_OKAY -> StickerId.TurtleOkay
    Sticker.TURTLE_TIRED -> StickerId.TurtleTired
    Sticker.TURTLE_ANXIOUS -> StickerId.TurtleAnxious
    Sticker.TURTLE_SAD -> StickerId.TurtleSad
    Sticker.TURTLE_ANGRY -> StickerId.TurtleAngry
    Sticker.TURTLE_SICK -> StickerId.TurtleSick
    Sticker.TURTLE_LONELY -> StickerId.TurtleLonely
    Sticker.TURTLE_LOVED -> StickerId.TurtleLoved
}

fun CoreSticker.toPlaced(): PlacedSticker = PlacedSticker(
    key = key,
    sticker = sticker.toUi(),
    x = x,
    y = y,
    size = size,
    rotation = rotation,
)

fun PlacedSticker.toCoreSticker(): CoreSticker = CoreSticker(
    key = key,
    sticker = sticker.toCore(),
    x = x,
    y = y,
    size = size,
    rotation = rotation,
)
