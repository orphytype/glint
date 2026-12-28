package io.github.orphytype.glint

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.os.Build

class GlintInstallReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
        when (status) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                val confirmIntent: Intent? = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java)
                } else {
                    @Suppress("DEPRECATION")
                    intent.getParcelableExtra(Intent.EXTRA_INTENT)
                }
                if (confirmIntent != null) {
                    confirmIntent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    try {
                        context.startActivity(confirmIntent)
                    } catch (_: Throwable) {
                        GlintApp.notifyInstallResult(GlintApp.INSTALL_RESULT_FAILED)
                    }
                } else {
                    GlintApp.notifyInstallResult(GlintApp.INSTALL_RESULT_FAILED)
                }
            }
            PackageInstaller.STATUS_SUCCESS -> {
                GlintApp.notifyInstallResult(GlintApp.INSTALL_RESULT_SUCCESS)
            }
            PackageInstaller.STATUS_FAILURE_ABORTED -> {
                GlintApp.notifyInstallResult(GlintApp.INSTALL_RESULT_ABORTED)
            }
            else -> {
                GlintApp.notifyInstallResult(GlintApp.INSTALL_RESULT_FAILED)
            }
        }
    }
}
