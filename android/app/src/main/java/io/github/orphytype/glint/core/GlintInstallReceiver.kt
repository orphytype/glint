package io.github.orphytype.glint.core

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.Uri
import android.os.Build
import android.provider.Settings
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import java.io.File
import java.io.FileInputStream

enum class ApkInstallStart {
    LAUNCHED,
    NEEDS_PERMISSION,
    FAILED,
}

sealed interface ApkInstallOutcome {
    data object Succeeded : ApkInstallOutcome
    data object Aborted : ApkInstallOutcome
    data class Failed(val status: Int, val message: String?) : ApkInstallOutcome
}

class GlintInstallReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
        val msg = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE)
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
                    } catch (e: Throwable) {
                        ApkInstaller.emitOutcome(ApkInstallOutcome.Failed(status, e.message))
                    }
                } else {
                    ApkInstaller.emitOutcome(ApkInstallOutcome.Failed(status, msg))
                }
            }
            PackageInstaller.STATUS_SUCCESS -> {
                ApkInstaller.emitOutcome(ApkInstallOutcome.Succeeded)
            }
            PackageInstaller.STATUS_FAILURE_ABORTED -> {
                ApkInstaller.emitOutcome(ApkInstallOutcome.Aborted)
            }
            else -> {
                ApkInstaller.emitOutcome(ApkInstallOutcome.Failed(status, msg))
            }
        }
    }
}

object ApkInstaller {
    private val _outcomes = MutableSharedFlow<ApkInstallOutcome>(extraBufferCapacity = 4)
    val outcomes: SharedFlow<ApkInstallOutcome> = _outcomes.asSharedFlow()

    internal fun emitOutcome(outcome: ApkInstallOutcome) {
        _outcomes.tryEmit(outcome)
    }

    fun canInstall(context: Context): Boolean =
        context.packageManager.canRequestPackageInstalls()

    fun openInstallPermissionSettings(context: Context): Boolean {
        return try {
            val intent = Intent(
                Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:${context.packageName}"),
            ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            context.startActivity(intent)
            true
        } catch (_: Throwable) {
            false
        }
    }

    fun install(context: Context, apkPath: String): ApkInstallStart {
        val file = File(apkPath)
        if (!file.isFile) return ApkInstallStart.FAILED
        if (!canInstall(context)) {
            openInstallPermissionSettings(context)
            return ApkInstallStart.NEEDS_PERMISSION
        }
        var session: PackageInstaller.Session? = null
        return try {
            val installer = context.packageManager.packageInstaller
            val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply {
                setSize(file.length())
                setAppPackageName(context.packageName)
            }
            val sessionId = installer.createSession(params)
            session = installer.openSession(sessionId)
            session.openWrite("glint-update.apk", 0L, file.length()).use { out ->
                FileInputStream(file).use { input ->
                    val buf = ByteArray(64 * 1024)
                    while (true) {
                        val read = input.read(buf)
                        if (read <= 0) break
                        out.write(buf, 0, read)
                    }
                }
                session.fsync(out)
            }
            val callback = Intent(context, GlintInstallReceiver::class.java)
            val flags = PendingIntent.FLAG_UPDATE_CURRENT or
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
            val pending = PendingIntent.getBroadcast(context, sessionId, callback, flags)
            session.commit(pending.intentSender)
            session.close()
            session = null
            ApkInstallStart.LAUNCHED
        } catch (_: Throwable) {
            try {
                session?.abandon()
            } catch (_: Throwable) {
            }
            ApkInstallStart.FAILED
        }
    }
}
