package io.github.orphytype.glint.core

import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager
import java.util.Calendar

object SeasonalIconManager {
    private const val PREFS_NAME = "glint_launcher"
    private const val KEY_SEASONAL_ICON = "seasonal_icon"

    private const val ALIAS_DEFAULT = "io.github.orphytype.glint.LauncherDefault"
    private const val ALIAS_WINTER = "io.github.orphytype.glint.LauncherWinter"
    private const val ALIAS_SPRING = "io.github.orphytype.glint.LauncherSpring"
    private const val ALIAS_SUMMER = "io.github.orphytype.glint.LauncherSummer"
    private const val ALIAS_AUTUMN = "io.github.orphytype.glint.LauncherAutumn"

    private val ALL_ALIASES = arrayOf(
        ALIAS_DEFAULT,
        ALIAS_WINTER,
        ALIAS_SPRING,
        ALIAS_SUMMER,
        ALIAS_AUTUMN,
    )

    fun setEnabled(context: Context, enabled: Boolean) {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putBoolean(KEY_SEASONAL_ICON, enabled)
            .apply()
    }

    fun isEnabled(context: Context): Boolean =
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .getBoolean(KEY_SEASONAL_ICON, true)

    private fun desiredAlias(context: Context): String {
        if (!isEnabled(context)) return ALIAS_DEFAULT
        return when (Calendar.getInstance().get(Calendar.MONTH)) {
            Calendar.MARCH, Calendar.APRIL, Calendar.MAY -> ALIAS_SPRING
            Calendar.JUNE, Calendar.JULY, Calendar.AUGUST -> ALIAS_SUMMER
            Calendar.SEPTEMBER, Calendar.OCTOBER, Calendar.NOVEMBER -> ALIAS_AUTUMN
            else -> ALIAS_WINTER
        }
    }

    fun applyIfNeeded(context: Context) {
        try {
            val pm = context.packageManager
            val target = desiredAlias(context)
            val alreadyOnlyTarget = ALL_ALIASES.all { alias ->
                val state = pm.getComponentEnabledSetting(ComponentName(context.packageName, alias))
                if (alias == target) {
                    state == PackageManager.COMPONENT_ENABLED_STATE_ENABLED ||
                        (alias == ALIAS_DEFAULT && state == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT)
                } else {
                    state == PackageManager.COMPONENT_ENABLED_STATE_DISABLED ||
                        (alias != ALIAS_DEFAULT && state == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT)
                }
            }
            if (alreadyOnlyTarget) return

            pm.setComponentEnabledSetting(
                ComponentName(context.packageName, target),
                PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
                PackageManager.DONT_KILL_APP,
            )
            for (alias in ALL_ALIASES) {
                if (alias == target) continue
                pm.setComponentEnabledSetting(
                    ComponentName(context.packageName, alias),
                    PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                    PackageManager.DONT_KILL_APP,
                )
            }
        } catch (_: Throwable) {
        }
    }
}
