package io.github.orphytype.glint.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class WaveTuneDto(
    val diversity: Int = 0,
    val mood: Int = 0,
    val language: Int = 0,
)

@Serializable
data class GlintSettings(
    val lang: String = "ru",
    val theme: String = "Dark",
    val accent: Int = 0,
    val quality: String = "Balanced",
    val repeat: String = "Off",
    val shuffle: Boolean = false,
    val volume: Float = 0.8f,
    @SerialName("eq_enabled") val eqEnabled: Boolean = false,
    @SerialName("eq_preamp") val eqPreamp: Float = 0.0f,
    @SerialName("eq_gains") val eqGains: List<Float> = List(10) { 0f },
    val wave: String = "onyourwave",
    @SerialName("wave_tunes") val waveTunes: Map<String, WaveTuneDto> = emptyMap(),
    @SerialName("auto_update") val autoUpdate: Boolean = true,
    val butterflies: Boolean = false,
    @SerialName("butterfly_count") val butterflyCount: Int = 3,
    val fkcensor: Boolean = true,
    @SerialName("less_ai") val lessAi: Boolean = false,
    @SerialName("seasonal_icon") val seasonalIcon: Boolean = true,
    @SerialName("search_history") val searchHistory: List<String> = emptyList(),
    @SerialName("normalize_volume") val normalizeVolume: Boolean = false,
    @SerialName("crossfade_secs") val crossfadeSecs: Int = 0,
    @SerialName("offline_mode") val offlineMode: Boolean = false,
    @SerialName("winter_fx") val winterFx: Boolean = true,
    @SerialName("snow_style") val snowStyle: String = "Mixed",
    @SerialName("snow_density") val snowDensity: String = "Normal",
    @SerialName("reduce_motion") val reduceMotion: Boolean = false,
    @SerialName("show_fps") val showFps: Boolean = false,
    @SerialName("lyric_font") val lyricFont: Int = 0,
    @SerialName("lyric_size") val lyricSize: Int = 1,
    @SerialName("lyric_align") val lyricAlign: Int = 1,
    @SerialName("wave_style") val waveStyle: Int = 0,
    @SerialName("home_cover_size") val homeCoverSize: Int = 1,
    @SerialName("new_year_greeted") val newYearGreeted: Int = 0,
    @SerialName("new_year_upcoming_greeted") val newYearUpcomingGreeted: Int = 0,
) {
    companion object {
        val codec = Json {
            ignoreUnknownKeys = true
            encodeDefaults = true
            coerceInputValues = true
        }

        fun decode(raw: String): GlintSettings = runCatching {
            codec.decodeFromString(serializer(), raw)
        }.getOrDefault(GlintSettings())

        fun encode(settings: GlintSettings): String =
            codec.encodeToString(serializer(), settings)
    }
}
