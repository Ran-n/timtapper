/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:44:05.213088
+ Revised: 	2026/12/21 17:09:44.250319
*/

// timtapper's system notifications for live TCG+ events, copied beside MainActivity.kt (packaging/android/activity.py)
// before Gradle runs. A notice goes on the "Live events" channel (Android 8 and later; earlier versions have no channels
// and get the notification plain). Tapping it brings the app to the front. Android 13 and later need the person's
// permission (POST_NOTIFICATIONS), which the app asks for only when the person turns live notices on
// (crates/platform/notify). Nothing here logs the text: it carries the names of the people at the table.
package dev.dioxus.main

import android.Manifest
import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.util.Log

class LiveNotifier(private val activity: Activity) {
    /** Posts a notice on `channel`; null once posted, else why not. */
    fun post(channel: String, title: String, body: String): String? {
        if (!permitted()) return "the notification permission is not granted"
        return try {
            val manager = activity.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                manager.createNotificationChannel(
                    NotificationChannel(CHANNEL_ID, channel, NotificationManager.IMPORTANCE_DEFAULT),
                )
            }
            manager.notify(nextId(), build(title, body))
            null
        } catch (e: Exception) {
            Log.e(TAG, "notification not posted: ${e.javaClass.simpleName}", e)
            "the notification could not be shown: ${e.message}"
        }
    }

    /** Whether the app may post now; before Android 13 no permission exists, so it may. */
    fun permitted(): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    /** Whether the app's notifications are switched on in the system settings. */
    fun enabled(): Boolean {
        val manager = activity.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        return manager.areNotificationsEnabled()
    }

    /** Asks Android for the permission, on the UI thread; does nothing where none is needed or it is granted. */
    fun request() {
        if (permitted()) return
        activity.runOnUiThread {
            activity.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), REQUEST_CODE)
        }
    }

    private fun build(title: String, body: String): Notification {
        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(activity, CHANNEL_ID)
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(activity)
        }
        return builder
            .setContentTitle(title)
            .setContentText(body)
            .setSmallIcon(activity.applicationInfo.icon)
            .setContentIntent(openApp())
            .setAutoCancel(true)
            .build()
    }

    /** Brings the app to the front when the notice is tapped (its launch activity, in the existing task). */
    private fun openApp(): PendingIntent {
        val intent = activity.packageManager.getLaunchIntentForPackage(activity.packageName)
            ?: Intent(activity, activity.javaClass)
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_REORDER_TO_FRONT)
        return PendingIntent.getActivity(
            activity,
            0,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun nextId(): Int = (System.currentTimeMillis() % Int.MAX_VALUE).toInt()

    companion object {
        private const val TAG = "timtapper.notify"
        private const val CHANNEL_ID = "timtapper-live-events"
        private const val REQUEST_CODE = 4610
    }
}
