package io.github.orphytype.glint.ui.screens.login

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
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
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.orphytype.glint.core.Haptics
import io.github.orphytype.glint.ui.components.RuneSpinner
import io.github.orphytype.glint.ui.i18n.LocalStrings
import io.github.orphytype.glint.ui.icons.GlintIcons
import io.github.orphytype.glint.ui.theme.GlintTheme
import io.github.orphytype.glint.ui.theme.OnestFontFamily
import io.github.orphytype.glint.model.authorizeUrl
import io.github.orphytype.glint.model.extractToken
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sin

@Composable
fun LoginScreen(
    checking: Boolean,
    errorMessage: String?,
    onLoginWithToken: (String) -> Unit,
    onToggleLang: (() -> Unit)? = null,
) {
    val strings = LocalStrings.current
    val colors = GlintTheme.colors
    val context = LocalContext.current

    var rawInput by remember { mutableStateOf("") }
    var reveal by remember { mutableStateOf(false) }
    var localError by remember { mutableStateOf<String?>(null) }
    var copiedNotice by remember { mutableStateOf(false) }

    val tokenValid = remember(rawInput) { extractToken(rawInput) != null }
    val hasInput = rawInput.trim().isNotEmpty()

    fun submit() {
        val parsed = extractToken(rawInput)
        if (parsed != null) {
            localError = null
            onLoginWithToken(rawInput)
        } else {
            Haptics.heavy()
            localError = strings.loginInvalidToken
        }
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bg),
    ) {
        if (checking) {
            Column(
                modifier = Modifier.align(Alignment.Center),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                GlintBrandMark(size = 56.dp)
                RuneSpinner(
                    color = colors.solid,
                    size = 24.dp,
                    strokeWidth = 2.2.dp,
                )
                Text(
                    text = strings.loginChecking,
                    style = MaterialTheme.typography.bodyMedium,
                    color = colors.text2,
                )
            }
            return@Box
        }

        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .navigationBarsPadding()
                .imePadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 16.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {

            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(9.dp),
                ) {
                    GlintBrandMark(size = 28.dp)
                    Text(
                        text = "Glint",
                        fontFamily = OnestFontFamily,
                        fontSize = 16.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = (-0.2).sp,
                        color = colors.text,
                    )
                }
                if (onToggleLang != null) {
                    Box(
                        modifier = Modifier
                            .height(30.dp)
                            .clip(RoundedCornerShape(15.dp))
                            .background(colors.glassFill)
                            .clickable {
                                Haptics.tick()
                                onToggleLang()
                            }
                            .padding(horizontal = 12.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = if (strings.isEn) "Русский" else "English",
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Medium,
                            color = colors.text2,
                        )
                    }
                }
            }

            LoginVinylIllustration(
                accent = colors.accent,
                isLight = colors.isLight,
                modifier = Modifier
                    .fillMaxWidth()
                    .height(152.dp),
            )

            Column(
                modifier = Modifier.fillMaxWidth(),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                Text(
                    text = if (strings.isEn) "Welcome" else "Добро пожаловать",
                    fontSize = 24.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = (-0.45).sp,
                    lineHeight = 29.sp,
                    color = colors.text,
                    textAlign = TextAlign.Center,
                )
                Text(
                    text = if (strings.isEn) {
                        "Sign in with your Yandex Music token to access your library and My Wave"
                    } else {
                        "Войдите с токеном Яндекс Музыки, чтобы открыть медиатеку и Мою волну"
                    },
                    fontSize = 14.sp,
                    lineHeight = 20.sp,
                    color = colors.text2,
                    textAlign = TextAlign.Center,
                )
            }

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(24.dp))
                    .background(colors.surface2)
                    .padding(18.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
            ) {

                Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        StepBadge("1")
                        Text(
                            text = if (strings.isEn) "Sign in via browser" else "Авторизуйтесь в браузере",
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Medium,
                            color = colors.text2,
                        )
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Row(
                            modifier = Modifier
                                .weight(1f)
                                .height(48.dp)
                                .clip(RoundedCornerShape(15.dp))
                                .background(colors.glassFill)
                                .clickable {
                                    Haptics.light()
                                    val intent = Intent(Intent.ACTION_VIEW, Uri.parse(authorizeUrl()))
                                    runCatching { context.startActivity(intent) }
                                }
                                .padding(horizontal = 16.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.Center,
                        ) {
                            Icon(GlintIcons.External, null, tint = colors.text, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(9.dp))
                            Text(
                                text = if (strings.isEn) "Open Yandex" else "Открыть Яндекс",
                                fontSize = 14.sp,
                                fontWeight = FontWeight.Medium,
                                color = colors.text,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Box(
                            modifier = Modifier
                                .size(48.dp)
                                .clip(RoundedCornerShape(15.dp))
                                .background(colors.glassFill)
                                .clickable {
                                    Haptics.tick()
                                    val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
                                    cm?.setPrimaryClip(ClipData.newPlainText("Yandex Music Login", authorizeUrl()))
                                    copiedNotice = true
                                },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = if (copiedNotice) GlintIcons.Check else GlintIcons.Copy,
                                contentDescription = null,
                                tint = if (copiedNotice) Color(0xFF3DD27F) else colors.text2,
                                modifier = Modifier.size(16.5.dp),
                            )
                        }
                    }
                }

                Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        StepBadge("2")
                        Text(
                            text = if (strings.isEn) "Paste the page URL or token" else "Вставьте адрес страницы или токен",
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Medium,
                            color = colors.text2,
                        )
                    }

                    val err = localError ?: errorMessage
                    val fieldFill = when {
                        tokenValid -> Color(0xFF3DD27F).copy(alpha = if (colors.isLight) 0.10f else 0.12f)
                        err != null -> Color(0xFFFF6B5E).copy(alpha = if (colors.isLight) 0.10f else 0.12f)
                        else -> colors.glassFill
                    }

                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(48.dp)
                            .clip(RoundedCornerShape(15.dp))
                            .background(fieldFill)
                            .padding(start = 15.dp, end = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .padding(end = 4.dp),
                            contentAlignment = Alignment.CenterStart,
                        ) {
                            if (rawInput.isEmpty()) {
                                Text(
                                    text = strings.loginTokenHint,
                                    fontSize = 15.sp,
                                    color = colors.text3,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            BasicTextField(
                                value = rawInput,
                                onValueChange = {
                                    rawInput = it
                                    localError = null
                                },
                                singleLine = true,
                                textStyle = TextStyle(
                                    fontFamily = OnestFontFamily,
                                    fontSize = 15.sp,
                                    color = colors.text,
                                ),
                                cursorBrush = SolidColor(colors.accent),
                                visualTransformation = if (reveal) VisualTransformation.None else PasswordVisualTransformation(),
                                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                                keyboardActions = KeyboardActions(onDone = { submit() }),
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }

                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(CircleShape)
                                .clickable {
                                    Haptics.tick()
                                    val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
                                    val clip = cm?.primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.trim()
                                    if (!clip.isNullOrEmpty()) {
                                        rawInput = clip
                                        localError = null
                                    }
                                },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(GlintIcons.Paste, null, tint = colors.text2, modifier = Modifier.size(16.5.dp))
                        }

                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(CircleShape)
                                .clickable {
                                    Haptics.tick()
                                    reveal = !reveal
                                },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = if (reveal) GlintIcons.EyeOff else GlintIcons.Eye,
                                contentDescription = null,
                                tint = if (reveal) colors.text else colors.text3,
                                modifier = Modifier.size(16.5.dp),
                            )
                        }
                    }
                }

                val err = localError ?: errorMessage
                if (tokenValid) {
                    Row(
                        modifier = Modifier.padding(start = 2.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Icon(GlintIcons.Check, null, tint = Color(0xFF3DD27F), modifier = Modifier.size(14.dp))
                        Text(
                            text = if (strings.isEn) "Token found" else "Токен распознан",
                            fontSize = 12.5.sp,
                            color = Color(0xFF3DD27F),
                        )
                    }
                } else if (err != null) {
                    Text(
                        text = err,
                        fontSize = 12.5.sp,
                        color = Color(0xFFFF6B5E),
                        modifier = Modifier.padding(start = 2.dp),
                    )
                }

                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = 4.dp)
                        .height(48.dp)
                        .alpha(if (hasInput) 1f else 0.34f)
                        .clip(RoundedCornerShape(15.dp))
                        .background(colors.solid)
                        .clickable(enabled = hasInput) { submit() },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = strings.loginSignIn,
                        fontSize = 14.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = colors.onSolid,
                    )
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 4.dp),
                verticalAlignment = Alignment.Top,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Icon(
                    imageVector = GlintIcons.Lock,
                    contentDescription = null,
                    tint = colors.text3,
                    modifier = Modifier
                        .padding(top = 2.dp)
                        .size(13.dp),
                )
                Text(
                    text = if (strings.isEn) {
                        "Your token stays encrypted on this device and is only sent to Yandex Music."
                    } else {
                        "Токен хранится в зашифрованном виде только на этом устройстве и отправляется только в Яндекс Музыку."
                    },
                    fontSize = 12.sp,
                    lineHeight = 16.5.sp,
                    color = colors.text3,
                )
            }
        }
    }
}

@Composable
private fun StepBadge(num: String) {
    val colors = GlintTheme.colors
    Box(
        modifier = Modifier
            .size(20.dp)
            .clip(CircleShape)
            .background(colors.glassFill),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = num,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
            color = colors.text2,
        )
    }
}

internal fun buildPebblePoints(samples: Int = 128): List<Offset> {
    val grid = 48f
    val edge = 2f
    val seed = 1.9f
    val tau = (2.0 * PI).toFloat()
    fun pebbleR(a: Float): Float {
        val w = 0.045f * sin(3f * a + seed) + 0.030f * sin(5f * a + seed * 1.7f) + 0.018f * sin(7f * a + seed * 2.3f)
        return 1f + 0.45f * w
    }
    var x0 = Float.MAX_VALUE
    var y0 = Float.MAX_VALUE
    var x1 = -Float.MAX_VALUE
    var y1 = -Float.MAX_VALUE
    for (i in 0 until samples) {
        val a = i.toFloat() / samples * tau
        val r = pebbleR(a)
        val x = r * cos(a)
        val y = r * sin(a)
        if (x < x0) x0 = x
        if (y < y0) y0 = y
        if (x > x1) x1 = x
        if (y > y1) y1 = y
    }
    val cx = (x0 + x1) * 0.5f
    val cy = (y0 + y1) * 0.5f
    val k = (grid - 2f * edge) / maxOf(x1 - x0, y1 - y0)
    return List(samples) { i ->
        val a = i.toFloat() / samples * tau
        val r = pebbleR(a)
        Offset((r * cos(a) - cx) * k + grid * 0.5f, (r * sin(a) - cy) * k + grid * 0.5f)
    }
}

internal fun buildGlintStarPoints(samples: Int = 128): List<Offset> {
    val tau = (2.0 * PI).toFloat()
    fun glintR(a: Float): Float {
        val frac = (((a + (PI / 4.0).toFloat()) / (PI / 2.0).toFloat()) % 1f + 1f) % 1f
        val tri = abs(frac * 2f - 1f)
        return 0.30f + 0.70f * (1f - tri).pow(2.4f)
    }
    val glintReach = 20f * (44f / 48f) * 0.5f
    return List(samples) { i ->
        val a = i.toFloat() / samples * tau
        val r = glintR(a) * glintReach
        Offset(19f + r * cos(a), 17f + r * sin(a))
    }
}

@Composable
fun GlintBrandMark(
    size: Dp,
    modifier: Modifier = Modifier,
) {
    val colors = GlintTheme.colors
    val pebblePts = remember { buildPebblePoints(128) }
    val glintPts = remember { buildGlintStarPoints(128) }
    Canvas(modifier = modifier.size(size)) {
        val side = min(this.size.width, this.size.height)
        val grid = 48f
        val edge = 2f
        val scale = (side * 0.88f) / (grid - 2f * edge)

        fun mapPt(pt: Offset): Offset = Offset(
            side * 0.5f + (pt.x - grid * 0.5f) * scale,
            side * 0.5f + (pt.y - grid * 0.5f) * scale,
        )

        val pebblePath = Path()
        pebblePts.forEachIndexed { i, raw ->
            val pt = mapPt(raw)
            if (i == 0) pebblePath.moveTo(pt.x, pt.y) else pebblePath.lineTo(pt.x, pt.y)
        }
        pebblePath.close()
        drawPath(pebblePath, color = colors.solid)

        val glintPath = Path()
        glintPts.forEachIndexed { i, raw ->
            val pt = mapPt(raw)
            if (i == 0) glintPath.moveTo(pt.x, pt.y) else glintPath.lineTo(pt.x, pt.y)
        }
        glintPath.close()
        drawPath(glintPath, color = colors.onSolid)
    }
}

@Composable
private fun LoginVinylIllustration(
    accent: Color,
    isLight: Boolean,
    modifier: Modifier = Modifier,
) {
    Canvas(modifier = modifier) {
        val baseW = 212f
        val baseH = 140f
        val s = min(size.width / baseW, size.height / baseH)
        val boxW = baseW * s
        val boxH = baseH * s
        val ox = (size.width - boxW) * 0.5f
        val oy = (size.height - boxH) * 0.5f

        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(accent.copy(alpha = if (isLight) 0.16f else 0.24f), Color.Transparent),
                center = Offset(ox + boxW * 0.5f, oy + boxH * 0.5f),
                radius = 74f * s,
            ),
            radius = 74f * s,
            center = Offset(ox + boxW * 0.5f, oy + boxH * 0.5f),
        )

        val discD = 120f * s
        val discR = discD * 0.5f
        val vc = Offset(ox + 84f * s + discR, oy + boxH * 0.5f)
        drawCircle(
            brush = Brush.linearGradient(
                colors = if (isLight) {
                    listOf(Color(0xFF28282C), Color(0xFF19191C), Color(0xFF111113))
                } else {
                    listOf(Color(0xFF1C1C1F), Color(0xFF121214), Color(0xFF0B0B0C))
                },
                start = Offset(vc.x - discR, vc.y - discR),
                end = Offset(vc.x + discR, vc.y + discR),
            ),
            radius = discR,
            center = vc,
        )
        val grooveCol = Color.White.copy(alpha = if (isLight) 0.08f else 0.06f)
        for (frac in floatArrayOf(0.85f, 0.72f, 0.59f)) {
            drawCircle(color = grooveCol, radius = discR * frac, center = vc, style = Stroke(width = maxOf(0.9f * s, 1f)))
        }
        val sheenCol = Color.White.copy(alpha = if (isLight) 0.16f else 0.11f)
        for ((frac, startDeg, sweepDeg) in listOf(Triple(0.79f, -53f, 37f), Triple(0.66f, -47f, 28f), Triple(0.79f, 128f, 31f))) {
            val r = discR * frac
            drawArc(
                color = sheenCol,
                startAngle = startDeg,
                sweepAngle = sweepDeg,
                useCenter = false,
                topLeft = Offset(vc.x - r, vc.y - r),
                size = Size(r * 2f, r * 2f),
                style = Stroke(width = maxOf(1.5f * s, 1.5f), cap = StrokeCap.Round),
            )
        }
        drawCircle(color = accent.copy(alpha = if (isLight) 0.84f else 0.76f), radius = discR * 0.34f, center = vc)
        drawCircle(color = if (isLight) Color(0xFF1B1B1E) else Color(0xFF101012), radius = discR * 0.085f, center = vc)

        val sleeveD = 124f * s
        val sleeveR = 24f * s
        val sx = ox + 8f * s
        val sy = oy + (boxH - sleeveD) * 0.5f
        drawRoundRect(
            brush = Brush.linearGradient(
                colors = if (isLight) listOf(Color(0xFFFFFFFF), Color(0xFFF2F2F5)) else listOf(Color(0xFF2F2F33), Color(0xFF212124)),
                start = Offset(sx, sy),
                end = Offset(sx + sleeveD, sy + sleeveD),
            ),
            topLeft = Offset(sx, sy),
            size = Size(sleeveD, sleeveD),
            cornerRadius = CornerRadius(sleeveR, sleeveR),
        )

        val barW = (5.0f * s).coerceIn(3.5f, 8f)
        val barGap = (6.0f * s).coerceIn(4f, 10f)
        val bars = listOf(16f to 0.34f, 30f to 0.62f, 44f to 0.90f, 26f to 0.62f, 18f to 0.34f)
        val totalBarsW = bars.size * barW + (bars.size - 1) * barGap
        val startX = sx + (sleeveD - totalBarsW) * 0.5f
        val midY = sy + sleeveD * 0.5f
        val barBase = if (isLight) Color(0xFF18181B) else Color.White
        bars.forEachIndexed { i, (bh, a) ->
            val hPx = maxOf(bh * s, 8f)
            val bx = startX + i * (barW + barGap)
            drawRoundRect(
                color = barBase.copy(alpha = a),
                topLeft = Offset(bx, midY - hPx * 0.5f),
                size = Size(barW, hPx),
                cornerRadius = CornerRadius(barW * 0.5f, barW * 0.5f),
            )
        }
    }
}
