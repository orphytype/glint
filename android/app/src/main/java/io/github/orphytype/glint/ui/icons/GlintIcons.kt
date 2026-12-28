package io.github.orphytype.glint.ui.icons

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.dp

object GlintIcons {
    private val White = SolidColor(Color.White)

    private fun svg(
        name: String,
        block: ImageVector.Builder.() -> Unit,
    ): ImageVector = ImageVector.Builder(
        name = name,
        defaultWidth = 24.dp,
        defaultHeight = 24.dp,
        viewportWidth = 24f,
        viewportHeight = 24f,
    ).apply(block).build()

    private fun ImageVector.Builder.strokePath(
        d: String,
        width: Float = 1.9f,
        cap: StrokeCap = StrokeCap.Round,
        join: StrokeJoin = StrokeJoin.Round,
    ) {
        addPath(
            pathData = PathParser().parsePathString(d).toNodes(),
            stroke = White,
            strokeLineWidth = width,
            strokeLineCap = cap,
            strokeLineJoin = join,
        )
    }

    private fun ImageVector.Builder.fillPath(
        d: String,
        fillType: PathFillType = PathFillType.NonZero,
        strokeWidth: Float = 0f,
    ) {
        addPath(
            pathData = PathParser().parsePathString(d).toNodes(),
            pathFillType = fillType,
            fill = White,
            stroke = if (strokeWidth > 0f) White else null,
            strokeLineWidth = strokeWidth,
            strokeLineCap = StrokeCap.Round,
            strokeLineJoin = StrokeJoin.Round,
        )
    }

    private fun ImageVector.Builder.circlePath(
        cx: Float,
        cy: Float,
        r: Float,
        filled: Boolean = true,
        strokeWidth: Float = 1.9f,
    ) {
        val d = "M ${cx - r} $cy A $r $r 0 1 0 ${cx + r} $cy A $r $r 0 1 0 ${cx - r} $cy Z"
        if (filled) fillPath(d) else strokePath(d, strokeWidth)
    }

    private fun ImageVector.Builder.roundRectPath(
        x: Float,
        y: Float,
        w: Float,
        h: Float,
        rx: Float,
        filled: Boolean = true,
        strokeWidth: Float = 1.6f,
    ) {
        val r = rx.coerceAtMost(minOf(w, h) * 0.5f)
        val x2 = x + w
        val y2 = y + h
        val d = "M ${x + r} $y H ${x2 - r} A $r $r 0 0 1 $x2 ${y + r} V ${y2 - r} A $r $r 0 0 1 ${x2 - r} $y2 H ${x + r} A $r $r 0 0 1 $x ${y2 - r} V ${y + r} A $r $r 0 0 1 ${x + r} $y Z"
        if (filled) fillPath(d) else strokePath(d, strokeWidth)
    }

    val Home: ImageVector by lazy {
        svg("nav_home") {
            strokePath("M12 3.2C12.7 8.4 15.6 11.3 20.8 12C15.6 12.7 12.7 15.6 12 20.8C11.3 15.6 8.4 12.7 3.2 12C8.4 11.3 11.3 8.4 12 3.2Z", 1.95f)
        }
    }

    val HomeOn: ImageVector by lazy {
        svg("nav_home_on") {
            fillPath("M12 2.8C12.8 8.3 15.7 11.2 21.2 12C15.7 12.8 12.8 15.7 12 21.2C11.2 15.7 8.3 12.8 2.8 12C8.3 11.2 11.2 8.3 12 2.8Z")
        }
    }

    val Explore: ImageVector by lazy {
        svg("nav_explore") {
            circlePath(12f, 12f, 8.6f, filled = false, strokeWidth = 1.9f)
            strokePath("M15.1 8.9C15.4 9.2 14.3 12.5 13.4 13.4C12.5 14.3 9.2 15.4 8.9 15.1C8.6 14.8 9.7 11.5 10.6 10.6C11.5 9.7 14.8 8.6 15.1 8.9Z", 1.85f)
        }
    }

    val ExploreOn: ImageVector by lazy {
        svg("nav_explore_on") {
            fillPath(
                "M12 3A9 9 0 1 0 12 21A9 9 0 1 0 12 3ZM15.5 8.5C15.1 8.1 11.5 9.3 10.4 10.4C9.3 11.5 8.1 15.1 8.5 15.5C8.9 15.9 12.5 14.7 13.6 13.6C14.7 12.5 15.9 8.9 15.5 8.5Z",
                fillType = PathFillType.EvenOdd,
            )
        }
    }

    val Search: ImageVector by lazy {
        svg("nav_search") {
            circlePath(10.8f, 10.8f, 6.7f, filled = false, strokeWidth = 2.0f)
            strokePath("M15.9 15.9L20.3 20.3", 2.1f)
        }
    }

    val SearchOn: ImageVector by lazy {
        svg("nav_search_on") {
            circlePath(10.8f, 10.8f, 6.7f, filled = false, strokeWidth = 2.5f)
            strokePath("M15.8 15.8L20.5 20.5", 2.6f)
        }
    }

    val Library: ImageVector by lazy {
        svg("nav_library") {
            strokePath("M5.4 7.4C5.4 5.3 7 3.8 9 3.8C10.4 3.8 11.4 4.5 12 5.6C12.6 4.5 13.6 3.8 15 3.8C17 3.8 18.6 5.3 18.6 7.4C18.6 11.1 12 15 12 15C12 15 5.4 11.1 5.4 7.4Z", 1.9f)
            strokePath("M5.5 16.4C7.7 18.1 9.8 19.2 12 19.8C14.2 19.2 16.3 18.1 18.5 16.4", 1.9f)
        }
    }

    val LibraryOn: ImageVector by lazy {
        svg("nav_library_on") {
            fillPath("M5.2 7.4C5.2 5.1 6.9 3.6 9 3.6C10.4 3.6 11.4 4.4 12 5.5C12.6 4.4 13.6 3.6 15 3.6C17.1 3.6 18.8 5.1 18.8 7.4C18.8 11.3 12 15.4 12 15.4C12 15.4 5.2 11.3 5.2 7.4Z")
            strokePath("M5.5 16.8C7.7 18.5 9.8 19.6 12 20.2C14.2 19.6 16.3 18.5 18.5 16.8", 2.1f)
        }
    }

    val Settings: ImageVector by lazy {
        svg("nav_settings") {
            strokePath("M4.5 8.5H19.5M4.5 15.5H19.5", 1.9f)
            circlePath(9.2f, 8.5f, 2.4f, filled = true)
            circlePath(14.8f, 15.5f, 2.4f, filled = true)
        }
    }

    val Wave: ImageVector by lazy {
        svg("wave_glyph") {

            strokePath(
                "M3.36 9.84V16.08 M7.68 4.80V17.76 M12.00 2.88V21.12 M16.32 6.96V18.48 M20.64 8.16V14.88",
                width = 2.52f,
            )
        }
    }

    val Play: ImageVector by lazy {
        svg("play") {
            fillPath("M8.1 5.9C8.1 4.6 9.5 3.9 10.6 4.6L19.1 10.3C20.0 10.9 20.0 13.1 19.1 13.7L10.6 19.4C9.5 20.1 8.1 19.4 8.1 18.1Z")
        }
    }

    val Pause: ImageVector by lazy {
        svg("pause") {
            roundRectPath(6.7f, 5.1f, 3.8f, 13.8f, 1.9f, filled = true)
            roundRectPath(13.5f, 5.1f, 3.8f, 13.8f, 1.9f, filled = true)
        }
    }

    val SkipNext: ImageVector by lazy {
        svg("next") {
            fillPath("M5 7.3C5 6.2 6.2 5.6 7.1 6.2L14.2 11.1C14.9 11.6 14.9 12.4 14.2 12.9L7.1 17.8C6.2 18.4 5 17.8 5 16.7Z")
            roundRectPath(16.4f, 5.8f, 2.6f, 12.4f, 1.3f, filled = true)
        }
    }

    val SkipPrev: ImageVector by lazy {
        svg("prev") {
            fillPath("M19 7.3C19 6.2 17.8 5.6 16.9 6.2L9.8 11.1C9.1 11.6 9.1 12.4 9.8 12.9L16.9 17.8C17.8 18.4 19 17.8 19 16.7Z")
            roundRectPath(5f, 5.8f, 2.6f, 12.4f, 1.3f, filled = true)
        }
    }

    val Shuffle: ImageVector by lazy {
        svg("shuffle") {
            strokePath("M4 7.5H6.2C8.4 7.5 9.7 8.5 11 10.4L13 13.6C14.3 15.5 15.6 16.5 17.8 16.5H20M4 16.5H6.2C7.6 16.5 8.6 16 9.5 15.1M14.5 8.9C15.4 8 16.4 7.5 17.8 7.5H20", 1.7f)
            strokePath("M17.8 5.3L20 7.5L17.8 9.7M17.8 14.3L20 16.5L17.8 18.7", 1.7f)
        }
    }

    val Repeat: ImageVector by lazy {
        svg("repeat") {
            strokePath("M5 12V10.6C5 8.3 6.8 6.5 9.1 6.5H18.5M19 12V13.4C19 15.7 17.2 17.5 14.9 17.5H5.5", 1.7f)
            strokePath("M16.3 4.3L18.5 6.5L16.3 8.7M7.7 15.3L5.5 17.5L7.7 19.7", 1.7f)
        }
    }

    val RepeatOne: ImageVector by lazy {
        svg("repeat_one") {
            strokePath("M5 12V10.6C5 8.3 6.8 6.5 9.1 6.5H18.5M19 12V13.4C19 15.7 17.2 17.5 14.9 17.5H5.5", 1.7f)
            strokePath("M16.3 4.3L18.5 6.5L16.3 8.7M7.7 15.3L5.5 17.5L7.7 19.7", 1.7f)
            strokePath("M11 10.5L12.3 9.7V14.3", 1.6f)
        }
    }

    val HeartOutline: ImageVector by lazy {
        svg("heart") {
            strokePath("M12 20.3C12 20.3 3.1 15.5 3.1 9.1C3.1 6.3 5.2 4.1 7.8 4.1C9.5 4.1 11.0 5.1 12 6.6C13.0 5.1 14.5 4.1 16.2 4.1C18.8 4.1 20.9 6.3 20.9 9.1C20.9 15.5 12 20.3 12 20.3Z", 1.75f)
        }
    }

    val HeartFilled: ImageVector by lazy {
        svg("heart_fill") {
            fillPath("M12 20.3C12 20.3 3.1 15.5 3.1 9.1C3.1 6.3 5.2 4.1 7.8 4.1C9.5 4.1 11.0 5.1 12 6.6C13.0 5.1 14.5 4.1 16.2 4.1C18.8 4.1 20.9 6.3 20.9 9.1C20.9 15.5 12 20.3 12 20.3Z", strokeWidth = 1.75f)
        }
    }

    val Dislike: ImageVector by lazy {
        svg("dislike") {
            strokePath("M12 20.3C12 20.3 3.1 15.5 3.1 9.1C3.1 6.3 5.2 4.1 7.8 4.1C9.5 4.1 11.0 5.1 12 6.6C13.0 5.1 14.5 4.1 16.2 4.1C18.8 4.1 20.9 6.3 20.9 9.1C20.9 15.5 12 20.3 12 20.3Z", 1.75f)
            strokePath("M12 6.6L10.6 10.2L13.4 12.4L11.6 16.1", 1.75f)
        }
    }

    val Lyrics: ImageVector by lazy {
        svg("lyrics") {
            strokePath("M4.0 5.3H14.8M9.4 5.3V13.8M13.8 9.9H20.0M13.8 13.8H20.0M9.4 18.6H20.0", 1.75f)
        }
    }

    val Queue: ImageVector by lazy {
        svg("queue") {
            strokePath("M4.2 5.4H19.8M4.2 10.7H19.8M4.2 16.0H11.5", 1.75f)
            fillPath("M15.0 13.4C15.0 12.8 15.7 12.4 16.2 12.7L19.8 15.0C20.3 15.3 20.3 16.1 19.8 16.4L16.2 18.7C15.7 19.0 15.0 18.6 15.0 18.0Z")
        }
    }

    val QualitySaver: ImageVector by lazy {
        svg("quality_saver") {
            roundRectPath(2.4f, 5.2f, 19.2f, 13.6f, 3.6f, filled = false, strokeWidth = 1.55f)
            strokePath("M6.8 8.9V15.1H10.3", 1.45f)
            roundRectPath(12.7f, 8.9f, 4.5f, 6.2f, 2.0f, filled = false, strokeWidth = 1.45f)
            strokePath("M15.7 13.7L17.6 15.6", 1.45f)
        }
    }

    val QualityBalanced: ImageVector by lazy {
        svg("quality_balanced") {
            roundRectPath(2.4f, 5.2f, 19.2f, 13.6f, 3.6f, filled = false, strokeWidth = 1.55f)
            strokePath("M10.4 9.7C10.1 9.1 9.5 8.8 8.6 8.8C7.4 8.8 6.6 9.5 6.6 10.4C6.6 11.3 7.3 11.7 8.6 12.0C9.8 12.3 10.6 12.7 10.6 13.7C10.6 14.6 9.8 15.2 8.5 15.2C7.6 15.2 6.8 14.9 6.4 14.3", 1.45f)
            roundRectPath(12.8f, 8.9f, 4.5f, 6.2f, 2.0f, filled = false, strokeWidth = 1.45f)
            strokePath("M15.8 13.7L17.7 15.6", 1.45f)
        }
    }

    val QualityBest: ImageVector by lazy {
        svg("quality_best") {
            roundRectPath(2.4f, 5.2f, 19.2f, 13.6f, 3.6f, filled = false, strokeWidth = 1.55f)
            strokePath("M6.6 8.9V15.1M10.5 8.9V15.1M6.6 12.0H10.5", 1.45f)
            roundRectPath(12.8f, 8.9f, 4.5f, 6.2f, 2.0f, filled = false, strokeWidth = 1.45f)
            strokePath("M15.8 13.7L17.7 15.6", 1.45f)
        }
    }

    val More: ImageVector by lazy {
        svg("more") {
            circlePath(5.5f, 12f, 1.75f, filled = true)
            circlePath(12f, 12f, 1.75f, filled = true)
            circlePath(18.5f, 12f, 1.75f, filled = true)
        }
    }

    val MoreVert: ImageVector by lazy {
        svg("more_vert") {
            circlePath(12f, 5.5f, 1.75f, filled = true)
            circlePath(12f, 12f, 1.75f, filled = true)
            circlePath(12f, 18.5f, 1.75f, filled = true)
        }
    }

    val Share: ImageVector by lazy {
        svg("share") {
            strokePath("M14 5.5L20.5 11.5L14 17.5V13.8C9.2 13.8 5.9 15.3 3.5 18.8C4.4 13.4 7.7 9.4 14 8.8V5.5Z", 1.9f)
        }
    }

    val Download: ImageVector by lazy {
        svg("download") {
            strokePath("M4.5 14.5V17.2A2.3 2.3 0 0 0 6.8 19.5H17.2A2.3 2.3 0 0 0 19.5 17.2V14.5", 1.85f)
            strokePath("M12 4.2L12 15.2", 1.85f)
            strokePath("M7.6 10.8L12 15.2L16.4 10.8", 1.85f)
        }
    }

    val Trash: ImageVector by lazy {
        svg("trash") {
            strokePath("M5 9V19.5A2.5 2.5 0 0 0 7.5 22H16.5A2.5 2.5 0 0 0 19 19.5V9", 2.0f)
            strokePath("M10 12L10 18", 2.0f)
            strokePath("M14 12L14 18", 2.0f)
            strokePath("M9 5V3A1 1 0 0 1 10 2H14A1 1 0 0 1 15 3V5M4 5L20 5", 2.0f)
        }
    }

    val ChevronDown: ImageVector by lazy {
        svg("chevron_down") {
            strokePath("M4 8L12 16L20 8", 2.0f)
        }
    }

    val Back: ImageVector by lazy {
        svg("chevron_left") {
            strokePath("M16 4L8 12L16 20", 2.0f)
        }
    }

    val ChevronRight: ImageVector by lazy {
        svg("chevron_right") {
            strokePath("M8 20L16 12L8 4", 2.0f)
        }
    }

    val Close: ImageVector by lazy {
        svg("close") {
            strokePath("M4 4L20 20M20 4L4 20", 2.0f)
        }
    }

    val Add: ImageVector by lazy {
        svg("plus") {
            strokePath("M12 2L12 22M2 12L22 12", 2.0f)
        }
    }

    val Check: ImageVector by lazy {
        svg("check") {
            strokePath("M2.991 11.784L9.316 18.11L20.991 5.29", 2.0f)
        }
    }

    val DragHandle: ImageVector by lazy {
        svg("drag_grip") {
            strokePath("M5 8H19M5 12H19M5 16H19", 1.8f)
        }
    }

    val Sparkle: ImageVector by lazy {
        svg("sparkle") {
            strokePath("M9.6 8.2C10.1 6.5 10.35 5.8 10.9 5.8C11.45 5.8 11.7 6.5 12.2 8.2L12.85 10.4C12.95 10.7 13.1 10.85 13.4 10.95L15.6 11.6C17.3 12.1 18.0 12.35 18.0 12.9C18.0 13.45 17.3 13.7 15.6 14.2L13.4 14.85C13.1 14.95 12.95 15.1 12.85 15.4L12.2 17.6C11.7 19.3 11.45 20.0 10.9 20.0C10.35 20.0 10.1 19.3 9.6 17.6L8.95 15.4C8.85 15.1 8.7 14.95 8.4 14.85L6.2 14.2C4.5 13.7 3.8 13.45 3.8 12.9C3.8 12.35 4.5 12.1 6.2 11.6L8.4 10.95C8.7 10.85 8.85 10.7 8.95 10.4Z", 1.8f)
            fillPath("M18.1 4.2C18.3 3.55 18.4 3.3 18.6 3.3C18.8 3.3 18.9 3.55 19.1 4.2L19.35 5.0C19.4 5.15 19.45 5.2 19.6 5.25L20.4 5.5C21.05 5.7 21.3 5.8 21.3 6.0C21.3 6.2 21.05 6.3 20.4 6.5L19.6 6.75C19.45 6.8 19.4 6.85 19.35 7.0L19.1 7.8C18.9 8.45 18.8 8.7 18.6 8.7C18.4 8.7 18.3 8.45 18.1 7.8L17.85 7.0C17.8 6.85 17.75 6.8 17.6 6.75L16.8 6.5C16.15 6.3 15.9 6.2 15.9 6.0C15.9 5.8 16.15 5.7 16.8 5.5L17.6 5.25C17.75 5.2 17.8 5.15 17.85 5.0Z")
        }
    }

    val QueueNext: ImageVector by lazy {
        svg("queue_next") {
            strokePath("M3 3L21 3", 2.0f)
            strokePath("M3 12L12 12", 2.0f)
            strokePath("M3 21L12 21", 2.0f)
            fillPath("M16 14.79C16 13.432 16 12.768 16.502 12.52C17.005 12.273 17.531 12.678 18.608 13.506L20.831 15.216C21.52 15.746 21.924 16.057 21.924 16.5C21.924 16.943 21.52 17.254 20.831 17.784L18.608 19.494C17.531 20.322 17.005 20.727 16.502 20.48C16 20.232 16 19.568 16 18.21Z")
        }
    }

    val Note: ImageVector by lazy {
        svg("note") {
            strokePath("M8 18L8 5.5L20 3L20 16", 2.0f)
            circlePath(5f, 18f, 3f, filled = false, strokeWidth = 2.0f)
            circlePath(17f, 16f, 3f, filled = false, strokeWidth = 2.0f)
        }
    }

    val Disc: ImageVector by lazy {
        svg("disc") {
            circlePath(12f, 12f, 10f, filled = false, strokeWidth = 2.0f)
            circlePath(12f, 12f, 1.75f, filled = false, strokeWidth = 2.0f)
            strokePath("M6.479 9.991A5.875 5.875 0 0 1 9.991 6.479", 2.0f)
        }
    }

    val User: ImageVector by lazy {
        svg("user") {
            circlePath(12f, 7.1f, 4.4f, filled = false, strokeWidth = 2.0f)
            strokePath("M4 19.645C4 17.08 6.08 15 8.645 15L15.355 15C17.92 15 20 17.08 20 19.645L20 19.645C20 20.393 19.393 21 18.645 21L5.355 21C4.607 21 4 20.393 4 19.645Z", 2.0f)
        }
    }

    val External: ImageVector by lazy {
        svg("external") {
            strokePath("M11 6H6A3 3 0 0 0 3 9V18A3 3 0 0 0 6 21H15A3 3 0 0 0 18 18V13", 2.0f)
            strokePath("M10 14L21 3M14.636 3L21 3L21 9.364", 2.0f)
        }
    }

    val Copy: ImageVector by lazy {
        svg("copy") {
            strokePath("M3 7.5C3 5.643 3 4.464 3.732 3.732C4.464 3 5.643 3 7.5 3L10.5 3C12.357 3 13.536 3 14.268 3.732C15 4.464 15 5.643 15 7.5L15 10.5C15 12.357 15 13.536 14.268 14.268C13.536 15 12.357 15 10.5 15L7.5 15C5.643 15 4.464 15 3.732 14.268C3 13.536 3 12.357 3 10.5Z", 2.0f)
            strokePath("M9 13.5C9 11.643 9 10.464 9.732 9.732C10.464 9 11.643 9 13.5 9L16.5 9C18.357 9 19.536 9 20.268 9.732C21 10.464 21 11.643 21 13.5L21 16.5C21 18.357 21 19.536 20.268 20.268C19.536 21 18.357 21 16.5 21L13.5 21C11.643 21 10.464 21 9.732 20.268C9 19.536 9 18.357 9 16.5Z", 2.0f)
        }
    }

    val Paste: ImageVector by lazy {
        svg("paste") {
            strokePath("M4 9.85C4 7.435 4 5.904 4.952 4.952C5.904 4 7.435 4 9.85 4L14.15 4C16.565 4 18.096 4 19.048 4.952C20 5.904 20 7.435 20 9.85L20 16.15C20 18.565 20 20.096 19.048 21.048C18.096 22 16.565 22 14.15 22L9.85 22C7.435 22 5.904 22 4.952 21.048C4 20.096 4 18.565 4 16.15Z", 2.0f)
            strokePath("M9 3.5C9 3.057 9 2.586 9.293 2.293C9.586 2 10.057 2 10.5 2L13.5 2C13.943 2 14.414 2 14.707 2.293C15 2.586 15 3.057 15 3.5L15 3.5C15 3.943 15 4.414 14.707 4.707C14.414 5 13.943 5 13.5 5L10.5 5C10.057 5 9.586 5 9.293 4.707C9 4.414 9 3.943 9 3.5Z", 2.0f)
            strokePath("M8 12L16 12", 2.0f)
            strokePath("M8 16L12.4 16", 2.0f)
        }
    }

    val Eye: ImageVector by lazy {
        svg("eye") {
            strokePath("M2 12A10.522 10.522 0 0 1 22 12A10.522 10.522 0 0 1 2 12Z", 2.0f)
            strokePath("M9.75 12A2.25 2.25 0 1 1 14.25 12A2.25 2.25 0 1 1 9.75 12Z", 2.0f)
        }
    }

    val EyeOff: ImageVector by lazy {
        svg("eye_off") {
            strokePath("M2 12A10.522 10.522 0 0 1 22 12A10.522 10.522 0 0 1 2 12Z", 2.0f)
            strokePath("M13.591 13.591A2.25 2.25 0 0 1 10.409 10.409", 2.0f)
            strokePath("M4.207 4.207L19.793 19.793", 2.0f)
        }
    }

    val Lock: ImageVector by lazy {
        svg("lock") {
            strokePath("M8 9V6A4 4 0 0 1 16 6V9", 2.0f)
            strokePath("M4 14.85C4 12.435 4 10.904 4.952 9.952C5.904 9 7.435 9 9.85 9L14.15 9C16.565 9 18.096 9 19.048 9.952C20 10.904 20 12.435 20 14.85L20 16.15C20 18.565 20 20.096 19.048 21.048C18.096 22 16.565 22 14.15 22L9.85 22C7.435 22 5.904 22 4.952 21.048C4 20.096 4 18.565 4 16.15Z", 2.0f)
            strokePath("M12 13.9L12 17.175", 2.0f)
        }
    }

    val SignOut: ImageVector by lazy {
        svg("sign_out") {
            strokePath("M11 3H7.5A3.5 3.5 0 0 0 4 6.5V17.5A3.5 3.5 0 0 0 7.5 21H11", 2.0f)
            strokePath("M10 12L22 12M16.5 6.5L22 12L16.5 17.5", 2.0f)
        }
    }

    val Info: ImageVector by lazy {
        svg("info") {
            strokePath("M2 12A10 10 0 1 1 22 12A10 10 0 1 1 2 12Z", 2.0f)
            fillPath("M10.4 7A1.6 1.6 0 1 1 13.6 7A1.6 1.6 0 1 1 10.4 7Z")
            strokePath("M12 11.25L12 17.75", 2.0f)
        }
    }

    val MoreHoriz: ImageVector by lazy {
        svg("more_horiz") {
            circlePath(5.5f, 12f, 1.55f, filled = true)
            circlePath(12f, 12f, 1.55f, filled = true)
            circlePath(18.5f, 12f, 1.55f, filled = true)
        }
    }

    val Sort: ImageVector by lazy {
        svg("sort") {
            strokePath("M3.5 6.5H20.5", 2.0f)
            strokePath("M6.5 12H17.5", 2.0f)
            strokePath("M10 17.5H14", 2.0f)
        }
    }

    val Delete: ImageVector by lazy {
        svg("trash") {
            strokePath("M4 7H20", 1.9f)
            strokePath("M9.5 3.5H14.5", 1.9f)
            strokePath("M6.5 7L7.4 18.6A2 2 0 0 0 9.4 20.5H14.6A2 2 0 0 0 16.6 18.6L17.5 7", 1.9f)
            strokePath("M10 11V16.5M14 11V16.5", 1.8f)
        }
    }

    val Edit: ImageVector by lazy {
        svg("edit") {
            strokePath("M4 20H8L18.5 9.5A2.1 2.1 0 0 0 15.5 6.5L5 17V20Z", 1.9f)
            strokePath("M13.5 8.5L16.5 11.5", 1.9f)
        }
    }

    val Artist: ImageVector get() = User
}
