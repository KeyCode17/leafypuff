package com.leafypuff.ui.editor.sticker

import com.leafypuff.domain.Character
import com.leafypuff.domain.Mood
import com.leafypuff.ui.settings.StickerPack

enum class StickerId(val id: String) {
    BunSit("bunSit"),
    BunSleep("bunSleep"),
    Carrot("carrot"),
    Heart("heart"),
    Star("star"),
    Cloud("cloud"),
    Flower("flower"),
    Moon("moon"),
    MoodHappy("moodHappy"),
    MoodCalm("moodCalm"),
    MoodGrateful("moodGrateful"),
    MoodExcited("moodExcited"),
    MoodOkay("moodOkay"),
    MoodTired("moodTired"),
    MoodAnxious("moodAnxious"),
    MoodSad("moodSad"),
    MoodAngry("moodAngry"),
    MoodSick("moodSick"),
    MoodLonely("moodLonely"),
    MoodLoved("moodLoved"),
    CatHappy("catHappy"),
    CatCalm("catCalm"),
    CatGrateful("catGrateful"),
    CatExcited("catExcited"),
    CatOkay("catOkay"),
    CatTired("catTired"),
    CatAnxious("catAnxious"),
    CatSad("catSad"),
    CatAngry("catAngry"),
    CatSick("catSick"),
    CatLonely("catLonely"),
    CatLoved("catLoved"),
    TurtleHappy("turtleHappy"),
    TurtleCalm("turtleCalm"),
    TurtleGrateful("turtleGrateful"),
    TurtleExcited("turtleExcited"),
    TurtleOkay("turtleOkay"),
    TurtleTired("turtleTired"),
    TurtleAnxious("turtleAnxious"),
    TurtleSad("turtleSad"),
    TurtleAngry("turtleAngry"),
    TurtleSick("turtleSick"),
    TurtleLonely("turtleLonely"),
    TurtleLoved("turtleLoved"),
}

data class StickerFace(val character: Character, val mood: Mood)

private val StickerFaces: Map<StickerId, StickerFace> = buildMap {
    val sets = listOf(
        Character.Bunny to "mood",
        Character.Cat to "cat",
        Character.Turtle to "turtle",
    )
    sets.forEach { (character, prefix) ->
        Mood.entries.forEach { mood ->
            val sticker = StickerId.entries.first { it.id == prefix + mood.name }
            put(sticker, StickerFace(character, mood))
        }
    }
}

val StickerId.face: StickerFace? get() = StickerFaces[this]

fun moodStickers(character: Character): List<StickerId> =
    StickerFaces.filterValues { it.character == character }.keys.toList()


private val BunnyExtras = listOf(
    StickerId.BunSit,
    StickerId.BunSleep,
    StickerId.Carrot,
    StickerId.Heart,
)

private val SimplePack = listOf(
    StickerId.Heart,
    StickerId.Star,
    StickerId.Cloud,
    StickerId.Flower,
    StickerId.Moon,
)

fun stickersFor(pack: StickerPack, character: Character): List<StickerId> = when (pack) {
    StickerPack.Bunny -> BunnyExtras + moodStickers(character)
    StickerPack.Simple -> SimplePack
    StickerPack.Mixed -> StickerId.entries.filter { it.face == null } + moodStickers(character)
}

fun StickerPack.hasMoodStickers(): Boolean = this != StickerPack.Simple
