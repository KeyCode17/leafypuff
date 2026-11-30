package com.leafypuff.ui.editor.lettering

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import com.leafypuff.R
import com.leafypuff.theme.Rubik

enum class LetteringFont(val id: String, val label: String, val family: FontFamily, val scale: Float) {
    Caveat("caveat", "Caveat", FontFamily(Font(R.font.lettering_caveat_bold)), 1.25f),
    Dancing("dancing", "Dancing", FontFamily(Font(R.font.lettering_dancing_script_bold)), 1.15f),
    Pacifico("pacifico", "Pacifico", FontFamily(Font(R.font.lettering_pacifico)), 0.95f),
    Sacramento("sacramento", "Sacramento", FontFamily(Font(R.font.lettering_sacramento)), 1.45f),
    Vibes("vibes", "Vibes", FontFamily(Font(R.font.lettering_great_vibes)), 1.35f),
    Yellowtail("yellowtail", "Yellowtail", FontFamily(Font(R.font.lettering_yellowtail)), 1.15f),
    Amatic("amatic", "Amatic", FontFamily(Font(R.font.lettering_amatic_sc_bold)), 1.3f),
    Patrick("patrick", "Patrick", FontFamily(Font(R.font.lettering_patrick_hand)), 1.05f),
    Playfair("playfair", "Playfair", FontFamily(Font(R.font.lettering_playfair_display_bold)), 0.95f),
    Bungee("bungee", "Bungee", FontFamily(Font(R.font.lettering_bungee)), 0.8f),
    Fredoka("fredoka", "Fredoka", FontFamily(Font(R.font.lettering_fredoka_semibold)), 1f),
    Lilita("lilita", "Lilita", FontFamily(Font(R.font.lettering_lilita_one)), 1.05f),
    Fallback("", "Rubik", Rubik, 1f),
    ;

    companion object {
        val pickable: List<LetteringFont> = entries.filter { it != Fallback }

        fun byId(id: String): LetteringFont = pickable.firstOrNull { it.id == id } ?: Fallback
    }
}

enum class LetteringEffect(val id: String, val label: String) {
    Plain("plain", "Plain"),
    Outline("outline", "Outline"),
    Shadow("shadow", "Shadow"),
    Deep("deep", "3D"),
    Neon("neon", "Neon"),
    Highlight("highlight", "Highlight"),
    Ombre("ombre", "Ombre"),
    Bounce("bounce", "Bounce"),
    Rainbow("rainbow", "Rainbow"),
    ;

    companion object {
        fun byId(id: String): LetteringEffect = entries.firstOrNull { it.id == id } ?: Plain
    }
}

enum class LetteringFrame(val id: String, val label: String) {
    None("none", "None"),
    Banner("banner", "Banner"),
    Pill("pill", "Pill"),
    Box("box", "Box"),
    Washi("washi", "Washi"),
    Sparkle("sparkle", "Sparkle"),
    Swoosh("swoosh", "Swoosh"),
    ;

    companion object {
        fun byId(id: String): LetteringFrame = entries.firstOrNull { it.id == id } ?: None
    }
}

@Immutable
data class StyleRun(
    val start: Int,
    val end: Int,
    val font: String,
    val effect: String,
    val color: Color,
    val upper: Boolean,
    val extraJson: String = "",
)

@Immutable
data class ForeignLettering(val position: Int, val json: String)

@Immutable
data class PlacedLettering(
    val key: String,
    val text: String,
    val runs: List<StyleRun>,
    val frame: String,
    val frameColor: Color,
    val x: Double,
    val y: Double,
    val scale: Double,
    val rotation: Double,
    val extraJson: String = "",
)

const val LetteringScaleMin = 0.4
const val LetteringScaleMax = 3.0
const val MaxHeadersPerEntry = 8
const val MaxHeaderLength = 40

val LetteringPens = listOf(
    Color(0xFF3A434C),
    Color(0xFFC2459B),
    Color(0xFF8B9A5F),
    Color(0xFF3E86C9),
    Color(0xFFE07B4F),
    Color(0xFF8A63C9),
    Color(0xFFE35D6A),
    Color(0xFFD9B44A),
)

val RainbowInks = listOf(
    Color(0xFFE35D6A),
    Color(0xFFF29E4C),
    Color(0xFFD9B44A),
    Color(0xFF6BAF6B),
    Color(0xFF4A90C9),
    Color(0xFF8A63C9),
)

fun Color.soft(): Color = lerp(this, Color.White, 0.72f)

fun Color.deep(): Color = lerp(this, Color.Black, 0.38f)

internal val BlockStyle = StyleRun(0, 0, LetteringFont.Bungee.id, LetteringEffect.Plain.id, LetteringPens[0], upper = true)
internal val ScriptStyle = StyleRun(0, 0, LetteringFont.Pacifico.id, LetteringEffect.Plain.id, LetteringPens[1], upper = false)
