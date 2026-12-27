package io.github.orphytype.glint.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.orphytype.glint.model.FfiTrack
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.shaders.StationRibbonBackground
import io.github.orphytype.glint.ui.theme.GlintTheme

object GlintGenres {
    private val names: Map<String, Pair<String, String>> = mapOf(
        "pop" to ("Поп" to "Pop"),
        "ruspop" to ("Русская поп-музыка" to "Russian pop"),
        "foreignpop" to ("Зарубежная поп-музыка" to "Foreign pop"),
        "kpop" to ("K-pop" to "K-pop"),
        "k-pop" to ("K-pop" to "K-pop"),
        "jpop" to ("J-pop" to "J-pop"),
        "j-pop" to ("J-pop" to "J-pop"),
        "hyperpop" to ("Гиперпоп" to "Hyperpop"),
        "allrock" to ("Рок" to "Rock"),
        "rock" to ("Рок" to "Rock"),
        "rusrock" to ("Русский рок" to "Russian rock"),
        "alternative" to ("Альтернатива" to "Alternative"),
        "indie" to ("Инди" to "Indie"),
        "local-indie" to ("Русское инди" to "Russian indie"),
        "punk" to ("Панк" to "Punk"),
        "metal" to ("Метал" to "Metal"),
        "rap" to ("Рэп и хип-хоп" to "Hip-hop and rap"),
        "hiphop" to ("Рэп и хип-хоп" to "Hip-hop and rap"),
        "rusrap" to ("Русский рэп" to "Russian rap"),
        "foreignrap" to ("Зарубежный рэп" to "Foreign rap"),
        "phonk" to ("Фонк" to "Phonk"),
        "electronics" to ("Электроника" to "Electronic"),
        "electronic" to ("Электроника" to "Electronic"),
        "edm" to ("EDM" to "EDM"),
        "dance" to ("Танцевальная" to "Dance"),
        "house" to ("Хаус" to "House"),
        "techno" to ("Техно" to "Techno"),
        "dnb" to ("Драм-н-бейс" to "Drum and bass"),
        "ambient" to ("Эмбиент" to "Ambient"),
        "lofi" to ("Лоу-фай" to "Lo-fi"),
        "jazz" to ("Джаз" to "Jazz"),
        "blues" to ("Блюз" to "Blues"),
        "rnb" to ("R&B" to "R&B"),
        "soul" to ("Соул" to "Soul"),
        "funk" to ("Фанк" to "Funk"),
        "folk" to ("Фолк" to "Folk"),
        "classical" to ("Классическая" to "Classical"),
        "classicalmusic" to ("Классическая" to "Classical"),
        "soundtrack" to ("Саундтреки" to "Soundtracks"),
        "ost" to ("Саундтреки" to "Soundtracks"),
        "shanson" to ("Шансон" to "Chanson"),
        "estrada" to ("Эстрада" to "Estrada"),
        "other" to ("Другое" to "Other"),
    )

    private fun normalize(id: String): String {
        val key = id.trim().lowercase()
        if (key.endsWith("genre") && key.length > 5) {
            return key.removeSuffix("genre").trimEnd('-', '_')
        }
        return key
    }

    fun name(id: String, isEn: Boolean): String {
        val key = normalize(id)
        names[key]?.let { (ru, en) -> return if (isEn) en else ru }
        val words = key.replace('-', ' ').replace('_', ' ')
        return words.replaceFirstChar { if (it.isLowerCase()) it.titlecase() else it.toString() }
    }

    fun bucket(id: String): String = when (val k = normalize(id)) {
        "rap", "hiphop", "rusrap", "foreignrap", "cloudrap", "memphisrap", "trap", "drill", "rage", "plugg", "pluggnb", "phonk" -> "rap"
        "pop", "ruspop", "foreignpop", "kpop", "k-pop", "jpop", "j-pop", "hyperpop", "glitchcore", "digicore", "dreampop", "darkpop", "electropop", "synthpop", "dancepop", "indiepop", "bedroompop", "artpop", "estrada", "rusestrada" -> "pop"
        "alternative", "altrock", "emo", "hardcore", "posthardcore", "numetal", "alternativemetal", "grunge", "shoegaze", "postpunk", "raprock" -> "alternative"
        "rock", "allrock", "rusrock", "ukrrock", "jrock", "j-rock", "rnr", "hardrock", "folkrock", "stonerrock", "prog", "postrock", "newwave", "punk", "poprock", "poppunk", "britpop", "indierock" -> "rock"
        "indie", "local-indie" -> "indie"
        "metal", "metalcore", "deathcore", "deathmetal", "blackmetal", "thrashmetal", "powermetal", "epicmetal", "folkmetal", "gothicmetal", "classicmetal", "extrememetal" -> "metal"
        "electronics", "electronic", "edm", "dance", "eurodance", "house", "deephouse", "techhouse", "slaphouse", "basshouse", "discohouse", "techno", "trance", "dnb", "jungle", "breakcore", "ukgarage", "dubstep", "futurebass", "hardstyle", "industrial", "experimental", "triphop", "idm", "synthwave", "retrowave", "darksynth", "vaporwave", "witchhouse", "chiptune" -> "electronics"
        "ambient", "lofi", "chillhop", "chillout", "lounge", "relax", "newage", "meditation", "chill" -> "ambient"
        "jazz", "conjazz", "tradjazz", "jazzrock", "bebop", "smoothjazz", "vocaljazz", "bigbands" -> "jazz"
        "rnb", "soul", "funk", "disco" -> "rnb"
        "classical", "classicalmusic", "neoclassical", "modern", "opera", "vocal" -> "classical"
        "soundtrack", "ost", "films", "tvseries", "animated", "anime", "videogame", "musical" -> "soundtrack"
        "folk", "rusfolk", "country", "latin", "latinfolk", "celtic", "balkan", "caucasian", "eastern", "african", "jewish", "afrobeat", "reggaeton" -> "folk"
        else -> k
    }

    private fun trackGenreBucket(track: FfiTrack): String? {
        val raw = track.genre?.trim()?.takeIf { it.isNotEmpty() } ?: return null
        return bucket(raw).takeIf { it.isNotEmpty() }
    }

    private fun trackMatchesMood(track: FfiTrack, mood: String): Boolean {
        if (track.energy != null || track.bpm != null || track.hue != null) {
            val energy = track.energy ?: 0.5f
            val bpm = track.bpm ?: 110f
            val hue = track.hue ?: 120f
            return when (mood) {
                "energetic" -> energy >= 0.66f || bpm >= 126f
                "fun" -> energy >= 0.50f && (hue in 30f..150f || bpm >= 112f)
                "sad" -> energy <= 0.48f && (hue in 185f..295f || bpm <= 98f)
                "calm" -> energy <= 0.42f || bpm <= 90f
                else -> true
            }
        }
        val g = track.genre?.lowercase().orEmpty()
        return when (mood) {
            "energetic" -> g in setOf("dnb", "dubstep", "phonk", "edmgenre", "dance", "punk", "hardcore", "metal", "sport", "techno", "house")
            "fun" -> g in setOf("pop", "ruspop", "foreignpop", "dance", "disco", "funk", "kpop", "hyperpop", "eurodance")
            "sad" -> g in setOf("emo", "indie", "local-indie", "postrock", "blues", "romances", "bard", "alternative")
            "calm" -> g in setOf("ambient", "lofi", "lounge", "relax", "classical", "classicalmusic", "jazz", "newage", "meditation")
            else -> true
        }
    }

    fun trackMatchesFilter(track: FfiTrack, filter: String): Boolean {
        if (filter.isEmpty()) return true
        if (filter.startsWith("mood:")) return trackMatchesMood(track, filter.removePrefix("mood:"))
        if (filter.startsWith("genre:")) return trackGenreBucket(track) == filter.removePrefix("genre:")
        return true
    }

    fun filterChips(tracks: List<FfiTrack>, isEn: Boolean): List<Pair<String, String>> {
        val chips = mutableListOf("" to (if (isEn) "All" else "Всё"))
        if (tracks.any { trackMatchesMood(it, "energetic") }) {
            chips.add("mood:energetic" to (if (isEn) "Energetic" else "Бодрое"))
        }
        val counts = HashMap<String, Int>()
        for (t in tracks) {
            val b = trackGenreBucket(t) ?: continue
            counts[b] = (counts[b] ?: 0) + 1
        }
        val genres = counts.entries
            .sortedWith(compareByDescending<Map.Entry<String, Int>> { it.value }.thenBy { it.key })
            .map { it.key }
        genres.take(3).forEach { g ->
            chips.add("genre:$g" to name(g, isEn))
        }
        listOf(
            "fun" to (if (isEn) "Fun" else "Весёлое"),
            "sad" to (if (isEn) "Sad" else "Грустное"),
            "calm" to (if (isEn) "Calm" else "Спокойное"),
        ).forEach { (mood, label) ->
            if (tracks.any { trackMatchesMood(it, mood) }) {
                chips.add("mood:$mood" to label)
            }
        }
        genres.drop(3).take(6).forEach { g ->
            chips.add("genre:$g" to name(g, isEn))
        }
        return chips
    }
}

@Composable
fun DownloadProgressRing(
    fraction: Float,
    active: Boolean,
    size: Dp,
    modifier: Modifier = Modifier,
) {
    val isLight = GlintTheme.colors.isLight
    val clamped = fraction.coerceIn(0f, 1f)
    val fillColor = if (active) Color(0xFF3DDB8A) else Color(0xFF38C77A)
    val trackColor = if (isLight) Color.Black.copy(alpha = 0.14f) else Color.White.copy(alpha = 0.18f)
    Canvas(modifier = modifier.size(size)) {
        val strokePx = this.size.minDimension * 0.036f
        val inset = strokePx * 0.5f + 1.dp.toPx()
        val arcSize = Size(this.size.width - inset * 2f, this.size.height - inset * 2f)
        val topLeft = Offset(inset, inset)
        drawArc(
            color = trackColor,
            startAngle = 0f,
            sweepAngle = 360f,
            useCenter = false,
            topLeft = topLeft,
            size = arcSize,
            style = Stroke(width = strokePx),
        )
        if (clamped > 0.004f) {
            drawArc(
                color = fillColor,
                startAngle = -90f,
                sweepAngle = clamped * 360f,
                useCenter = false,
                topLeft = topLeft,
                size = arcSize,
                style = Stroke(width = strokePx, cap = StrokeCap.Round),
            )
        }
    }
}

@Composable
fun WaveBannerMobile(
    caption: String,
    title: String,
    playing: Boolean,
    loading: Boolean,
    waveHsl: FloatArray,
    animate: Boolean,
    seed: Float = 19.41f,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = GlintTheme.colors
    val shape = RoundedCornerShape(22.dp)
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(64.dp)
            .clip(shape)
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        StationRibbonBackground(
            hueDeg = waveHsl.getOrElse(0) { 6f },
            sat = waveHsl.getOrElse(1) { 0.56f },
            lightness = waveHsl.getOrElse(2) { 0.50f },
            active = playing || loading,
            musicEnergy = if (playing) 0.72f else 0.25f,
            isLight = colors.isLight,
            animate = animate,
            seed = seed,
            modifier = Modifier.fillMaxSize(),
        )
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(Color.Black.copy(alpha = 0.24f)),
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 16.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center,
        ) {
            Text(
                text = caption,
                fontSize = 11.5.sp,
                fontWeight = FontWeight.Medium,
                lineHeight = 14.sp,
                color = Color.White.copy(alpha = 0.86f),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Spacer(Modifier.height(2.dp))
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                if (loading) {
                    RuneSpinner(color = Color.White, size = 14.dp, strokeWidth = 1.8.dp)
                } else {
                    Icon(
                        imageVector = if (playing) GlintIcons.Pause else GlintIcons.Play,
                        contentDescription = null,
                        tint = Color.White,
                        modifier = Modifier.size(14.dp),
                    )
                }
                Text(
                    text = title,
                    fontSize = 16.5.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = (-0.25).sp,
                    lineHeight = 20.sp,
                    color = Color.White,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}
