package io.github.orphytype.glint.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.ExperimentalTextApi
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.orphytype.glint.R

@OptIn(ExperimentalTextApi::class)
val OnestFontFamily: FontFamily = FontFamily(
    Font(R.font.onest, weight = FontWeight.Normal, variationSettings = FontVariation.Settings(FontVariation.weight(400))),
    Font(R.font.onest, weight = FontWeight.Medium, variationSettings = FontVariation.Settings(FontVariation.weight(500))),
    Font(R.font.onest, weight = FontWeight.SemiBold, variationSettings = FontVariation.Settings(FontVariation.weight(600))),
    Font(R.font.onest, weight = FontWeight.Bold, variationSettings = FontVariation.Settings(FontVariation.weight(700))),
    Font(R.font.onest, weight = FontWeight.ExtraBold, variationSettings = FontVariation.Settings(FontVariation.weight(800))),
)

@OptIn(ExperimentalTextApi::class)
val CormorantFontFamily: FontFamily = FontFamily(
    Font(R.font.cormorant, weight = FontWeight.Normal, variationSettings = FontVariation.Settings(FontVariation.weight(500))),
    Font(R.font.cormorant, weight = FontWeight.Medium, variationSettings = FontVariation.Settings(FontVariation.weight(500))),
    Font(R.font.cormorant, weight = FontWeight.SemiBold, variationSettings = FontVariation.Settings(FontVariation.weight(600))),
    Font(R.font.cormorant, weight = FontWeight.Bold, variationSettings = FontVariation.Settings(FontVariation.weight(700))),
)

@Immutable
data class GlintColors(
    val isLight: Boolean,
    val bg: Color,
    val chromeBg: Color,
    val surface1: Color,
    val surface2: Color,
    val surface3: Color,
    val surface4: Color,
    val surface5: Color,
    val text: Color,
    val text2: Color,
    val text3: Color,
    val solid: Color,
    val onSolid: Color,
    val accent: Color,
    val likeRed: Color,
    val glassFill: Color,
    val glassHover: Color,
    val glassPress: Color,
    val pillActive: Color,
    val sheetFill: Color,
    val sheetBorder: Color,
    val blockFill: Color,
    val blockRaised: Color,
    val blockSep: Color,
    val chipFill: Color,
    val scrim: Color,
)

@Immutable
data class GlintRadii(
    val xs: Dp = 8.dp,
    val sm: Dp = 10.dp,
    val md: Dp = 14.dp,
    val lg: Dp = 18.dp,
    val xl: Dp = 22.dp,
    val pill: Dp = 999.dp,
)

val AccentPresets = listOf(
    "adaptive" to Color(0xFF3D6BFF),
    "blue" to Color(0xFF3D6BFF),
    "lime" to Color(0xFFC4F02E),
    "red" to Color(0xFFFF4A35),
    "amber" to Color(0xFFFFB02E),
    "mono" to Color(0xFFEEEEEC),
)

fun resolveAccent(accentIndex: Int, adaptiveColor: Color, isLight: Boolean): Color {
    val idx = accentIndex.coerceIn(0, AccentPresets.lastIndex)
    if (idx == AccentPresets.lastIndex) {
        return if (isLight) Color(0xFF161618) else Color(0xFFFFFFFF)
    }
    return if (idx == 0) adaptiveColor else AccentPresets[idx].second
}

fun darkGlintColors(accent: Color): GlintColors = GlintColors(
    isLight = false,
    bg = Color(0xFF0D0D0E),
    chromeBg = Color(0xFF050506),
    surface1 = Color(0xFF0D0D0E),
    surface2 = Color(0xFF161617),
    surface3 = Color(0xFF1E1E1F),
    surface4 = Color(0xFF262628),
    surface5 = Color(0xFF303032),
    text = Color(0xFFFFFFFF).copy(alpha = 0.96f),
    text2 = Color(0xFFFFFFFF).copy(alpha = 0.66f),
    text3 = Color(0xFFFFFFFF).copy(alpha = 0.46f),
    solid = Color(0xFFFFFFFF),
    onSolid = Color(0xFF0A0B0E),
    accent = accent,
    likeRed = Color(0xFFFF385C),
    glassFill = Color(0xFFFFFFFF).copy(alpha = 0.07f),
    glassHover = Color(0xFFFFFFFF).copy(alpha = 0.11f),
    glassPress = Color(0xFFFFFFFF).copy(alpha = 0.15f),
    pillActive = Color(0xFF303032),
    sheetFill = Color(0xFF1E1E1F).copy(alpha = 0.99f),
    sheetBorder = Color(0xFFE4E9FF).copy(alpha = 0.09f),
    blockFill = Color(0xFFE4E9FF).copy(alpha = 0.038f),
    blockRaised = Color(0xFFE4E9FF).copy(alpha = 0.09f),
    blockSep = Color(0xFFE4E9FF).copy(alpha = 0.07f),
    chipFill = Color(0xFFE4E9FF).copy(alpha = 0.062f),
    scrim = Color(0xFF000000).copy(alpha = 0.54f),
)

fun lightGlintColors(accent: Color): GlintColors = GlintColors(
    isLight = true,
    bg = Color(0xFFF5F5F7),
    chromeBg = Color(0xFFE9E9EE),
    surface1 = Color(0xFFF5F5F7),
    surface2 = Color(0xFFFFFFFF),
    surface3 = Color(0xFFFFFFFF),
    surface4 = Color(0xFFFFFFFF),
    surface5 = Color(0xFFFFFFFF),
    text = Color(0xFF161618).copy(alpha = 0.96f),
    text2 = Color(0xFF161618).copy(alpha = 0.62f),
    text3 = Color(0xFF161618).copy(alpha = 0.44f),
    solid = Color(0xFF161618),
    onSolid = Color(0xFFFFFFFF),
    accent = accent,
    likeRed = Color(0xFFFF385C),
    glassFill = Color(0xFF0F172A).copy(alpha = 0.055f),
    glassHover = Color(0xFF0F172A).copy(alpha = 0.095f),
    glassPress = Color(0xFF0F172A).copy(alpha = 0.14f),
    pillActive = Color(0xFFFFFFFF),
    sheetFill = Color(0xFFFFFFFF).copy(alpha = 0.99f),
    sheetBorder = Color(0xFF0F172A).copy(alpha = 0.08f),
    blockFill = Color(0xFF0F172A).copy(alpha = 0.032f),
    blockRaised = Color(0xFF0F172A).copy(alpha = 0.065f),
    blockSep = Color(0xFF0F172A).copy(alpha = 0.065f),
    chipFill = Color(0xFF0F172A).copy(alpha = 0.055f),
    scrim = Color(0xFF000000).copy(alpha = 0.24f),
)

val LocalGlintColors = staticCompositionLocalOf { darkGlintColors(Color(0xFF3D6BFF)) }
val LocalGlintRadii = staticCompositionLocalOf { GlintRadii() }

object GlintTheme {
    val colors: GlintColors
        @Composable get() = LocalGlintColors.current

    val radii: GlintRadii
        @Composable get() = LocalGlintRadii.current
}

private val GlintTypography = Typography(
    displaySmall = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Bold,
        fontSize = 32.sp,
        lineHeight = 37.sp,
        letterSpacing = (-0.75).sp,
    ),
    headlineLarge = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Bold,
        fontSize = 25.sp,
        lineHeight = 30.sp,
        letterSpacing = (-0.5).sp,
    ),
    headlineMedium = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Bold,
        fontSize = 24.sp,
        lineHeight = 29.sp,
        letterSpacing = (-0.45).sp,
    ),
    headlineSmall = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.SemiBold,
        fontSize = 18.sp,
        lineHeight = 23.sp,
        letterSpacing = (-0.2).sp,
    ),
    titleLarge = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.SemiBold,
        fontSize = 17.5.sp,
        lineHeight = 23.sp,
        letterSpacing = (-0.2).sp,
    ),
    titleMedium = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Medium,
        fontSize = 15.sp,
        lineHeight = 20.sp,
    ),
    titleSmall = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Medium,
        fontSize = 14.sp,
        lineHeight = 19.sp,
    ),
    bodyLarge = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Normal,
        fontSize = 15.sp,
        lineHeight = 20.sp,
    ),
    bodyMedium = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Normal,
        fontSize = 14.sp,
        lineHeight = 20.sp,
    ),
    bodySmall = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Normal,
        fontSize = 12.5.sp,
        lineHeight = 17.sp,
    ),
    labelLarge = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Medium,
        fontSize = 14.sp,
        lineHeight = 18.sp,
    ),
    labelMedium = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Medium,
        fontSize = 12.5.sp,
        lineHeight = 16.sp,
    ),
    labelSmall = TextStyle(
        fontFamily = OnestFontFamily,
        fontWeight = FontWeight.Medium,
        fontSize = 11.5.sp,
        lineHeight = 15.sp,
    ),
)

@Composable
fun GlintTheme(
    themeMode: String = "Dark",
    accentIndex: Int = 0,
    adaptiveColor: Color = Color(0xFF3D6BFF),
    content: @Composable () -> Unit,
) {
    val isLight = when (themeMode) {
        "Light" -> true
        "System" -> !isSystemInDarkTheme()
        else -> false
    }
    val accent = resolveAccent(accentIndex, adaptiveColor, isLight)
    val colors = if (isLight) lightGlintColors(accent) else darkGlintColors(accent)
    val m3Scheme = if (isLight) {
        lightColorScheme(
            primary = accent,
            onPrimary = colors.onSolid,
            background = colors.bg,
            onBackground = colors.text,
            surface = colors.surface2,
            onSurface = colors.text,
            surfaceVariant = colors.surface3,
            onSurfaceVariant = colors.text2,
            outline = colors.sheetBorder,
        )
    } else {
        darkColorScheme(
            primary = accent,
            onPrimary = colors.onSolid,
            background = colors.bg,
            onBackground = colors.text,
            surface = colors.surface2,
            onSurface = colors.text,
            surfaceVariant = colors.surface3,
            onSurfaceVariant = colors.text2,
            outline = colors.sheetBorder,
        )
    }

    CompositionLocalProvider(
        LocalGlintColors provides colors,
        LocalGlintRadii provides GlintRadii(),
    ) {
        MaterialTheme(
            colorScheme = m3Scheme,
            typography = GlintTypography,
            content = content,
        )
    }
}
