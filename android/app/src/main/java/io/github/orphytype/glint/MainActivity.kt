package io.github.orphytype.glint

import android.content.Intent
import android.graphics.Color as AndroidColor
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import coil3.compose.setSingletonImageLoaderFactory
import io.github.orphytype.glint.ui.i18n.ProvideGlintStrings
import io.github.orphytype.glint.ui.navigation.GlintShell
import io.github.orphytype.glint.ui.theme.GlintTheme

class MainActivity : ComponentActivity() {

    private val glintApp: GlintApp
        get() = application as GlintApp

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(AndroidColor.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(AndroidColor.TRANSPARENT),
        )
        handleDeepLink(intent)

        setContent {
            val controller = glintApp.controller
            setSingletonImageLoaderFactory { glintApp.imageLoader }

            val settings by controller.settings.collectAsState()
            val playback by controller.playback.collectAsState()
            val paletteMap by controller.paletteMap.collectAsState()

            val isLight = when (settings.theme) {
                "Light" -> true
                "System" -> !isSystemInDarkTheme()
                else -> false
            }
            LaunchedEffect(isLight) {
                if (isLight) {
                    enableEdgeToEdge(
                        statusBarStyle = SystemBarStyle.light(AndroidColor.TRANSPARENT, AndroidColor.TRANSPARENT),
                        navigationBarStyle = SystemBarStyle.light(AndroidColor.TRANSPARENT, AndroidColor.TRANSPARENT),
                    )
                } else {
                    enableEdgeToEdge(
                        statusBarStyle = SystemBarStyle.dark(AndroidColor.TRANSPARENT),
                        navigationBarStyle = SystemBarStyle.dark(AndroidColor.TRANSPARENT),
                    )
                }
            }

            val adaptiveAccent = remember(playback.current?.coverUrl, paletteMap) {
                controller.paletteFor(playback.current?.coverUrl).accent
            }

            GlintTheme(
                themeMode = settings.theme,
                accentIndex = settings.accent,
                adaptiveColor = adaptiveAccent,
            ) {
                ProvideGlintStrings(lang = settings.lang) {
                    GlintShell(controller = controller)
                }
            }
        }
    }

    override fun onResume() {
        super.onResume()
        glintApp.controller.onAppResumed()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleDeepLink(intent)
    }

    private fun handleDeepLink(intent: Intent?) {
        if (intent?.action != Intent.ACTION_VIEW) return
        val url = intent.dataString ?: return
        if (url.startsWith("https://music.yandex.ru/") || url.startsWith("https://music.yandex.com/")) {
            intent.data = null
            glintApp.controller.deliverDeepLink(url)
        }
    }
}
