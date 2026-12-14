/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 18:34:16.874380
+ Revised: 	2026/12/14 19:37:43.714014
*/

// timtapper's update install, copied beside MainActivity.kt (packaging/android/activity.py) before Gradle runs.
//
// A verified update (crates/platform/updater/src/install/android.rs) goes to Android through a PackageInstaller
// session, the API Android gives an app to update itself (renar-admin does the same), not as an APK opened with
// ACTION_VIEW, which Android treats like a file opened from a browser. The session is written and committed on the
// caller's thread (the updater's worker); Android then asks the person through its own confirmation screen, which
// also shows a refused install. Every outcome is logged under `timtapper.update`. Android lets an app open that screen
// only while it is in front: one asked for while the person is in another app waits, and opens when they come back
// (MainActivity.onResume calls showWaiting).
package dev.dioxus.main

import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageInstaller
import android.os.Build
import android.util.Log
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import java.io.File

class UpdateInstaller(private val activity: Activity) {
    /** Writes the APK at `path` into a session and commits it; null once committed, else why not. */
    fun install(path: String): String? {
        val apk = File(path)
        val installer = activity.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        params.setAppPackageName(activity.packageName)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_REQUIRED)
        }
        val sessionId = try {
            installer.createSession(params)
        } catch (e: Exception) { // IOException, or SecurityException where Android refuses the app sessions
            Log.e(TAG, "no install session", e)
            return "could not start the install: ${e.message}"
        }
        try {
            installer.openSession(sessionId).use { session ->
                session.openWrite(ENTRY, 0, apk.length()).use { out ->
                    apk.inputStream().use { it.copyTo(out) }
                    session.fsync(out)
                }
                session.commit(statusSender(sessionId))
            }
        } catch (e: Exception) {
            installer.abandonSession(sessionId)
            Log.e(TAG, "install session not written", e)
            return "could not hand the update to Android: ${e.message}"
        }
        Log.i(TAG, "install session committed: ${apk.length()} bytes")
        return null
    }

    /** Where Android answers the session: the confirmation screen to open, or the result. */
    private fun statusSender(sessionId: Int): android.content.IntentSender {
        val action = "${activity.packageName}.INSTALL_STATUS.$sessionId"
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
                if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                    val confirm = confirmation(intent)
                    if (confirm == null) {
                        Log.e(TAG, "install needs confirming but Android gave no screen for it")
                    } else {
                        show(activity, confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
                    }
                    return
                }
                activity.applicationContext.unregisterReceiver(this)
                val message = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE).orEmpty()
                when (status) {
                    PackageInstaller.STATUS_SUCCESS -> Log.i(TAG, "update installed")
                    PackageInstaller.STATUS_FAILURE_ABORTED -> Log.i(TAG, "update install cancelled: $message")
                    else -> Log.e(TAG, "update install refused: status $status: $message")
                }
            }
        }
        ContextCompat.registerReceiver(
            activity.applicationContext, receiver, IntentFilter(action), ContextCompat.RECEIVER_NOT_EXPORTED
        )
        val flags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
        val answer = Intent(action).setPackage(activity.packageName)
        return PendingIntent.getBroadcast(activity, sessionId, answer, flags or PendingIntent.FLAG_UPDATE_CURRENT)
            .intentSender
    }

    private fun confirmation(intent: Intent): Intent? =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java)
        } else {
            @Suppress("DEPRECATION")
            intent.getParcelableExtra(Intent.EXTRA_INTENT)
        }

    companion object {
        private const val TAG = "timtapper.update"
        private const val ENTRY = "update.apk"

        /** A confirmation screen asked for while the app wasn't in front. */
        private var waiting: Intent? = null

        /** Opens the confirmation now if the app is in front, else when it next is. */
        private fun show(activity: Activity, confirm: Intent) {
            val inFront = (activity as? LifecycleOwner)?.lifecycle?.currentState?.isAtLeast(Lifecycle.State.RESUMED)
            if (inFront == true) {
                activity.startActivity(confirm)
            } else {
                Log.i(TAG, "install confirmation waits for the app to be in front")
                waiting = confirm
            }
        }

        /** Opens a confirmation that waited for the app to come to the front. */
        fun showWaiting(activity: Activity) {
            val confirm = waiting ?: return
            waiting = null
            Log.i(TAG, "opening the install confirmation that waited")
            activity.startActivity(confirm)
        }
    }
}
