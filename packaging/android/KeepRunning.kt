/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 01:46:20.258160
+ Revised: 	2026/12/27 06:08:12.606143
*/

// Keeps timtapper working after the person leaves it, copied beside MainActivity.kt (packaging/android/activity.py) before
// Gradle runs. While an import runs or an event is followed live, the app asks for this foreground service
// (crates/platform/notify/src/work.rs): Android then neither freezes the process nor cuts its network, and shows a quiet
// notification for as long. The service does no work itself: it only holds the process and the processor awake.
//
// Android's rules it follows: a service may start only while the app is on screen, so one that is refused starts when the
// app is opened again (`resume`); it must show its notification once started, even if it is no longer wanted by then; and
// from Android 15 a dataSync service may run six hours a day out of sight (`onTimeout`), after which the person is told to
// open the app, which starts the count again. Swiping the app away in Recents ends the service with it.
package dev.dioxus.main

import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.util.Log

class KeepRunning : Service() {
    private var awake: PowerManager.WakeLock? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        starting = false
        // first of all, and also when nothing is wanted any more: Android ends an app whose service doesn't show itself
        if (!show(wanted ?: last)) {
            stopSelf()
            return START_NOT_STICKY
        }
        if (wanted == null) {
            stopSelf(startId) // not when another start has come since
        } else {
            running = this
            stayAwake()
        }
        return START_NOT_STICKY
    }

    private fun show(work: Work?): Boolean = try {
        val note = build(this, work ?: Work("Timtapper", "", ""))
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(NOTE_ID, note, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
        } else {
            startForeground(NOTE_ID, note)
        }
        true
    } catch (e: IllegalStateException) { // the day's six hours are used up
        Log.w(TAG, "not kept running: ${e.javaClass.simpleName}")
        false
    }

    private fun stayAwake() {
        if (awake != null) return
        val power = getSystemService(Context.POWER_SERVICE) as PowerManager
        awake = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "timtapper:work").apply { acquire(LONGEST_MS) }
    }

    /** Android 15 and later: the six hours are over. The work is still wanted, so opening the app starts it again. */
    override fun onTimeout(startId: Int, fgsType: Int) {
        Log.w(TAG, "Android's time limit was reached: the work waits for the app to be opened")
        wanted?.let { tellPaused(this, it) }
        running = null
        stopSelf()
    }

    override fun onDestroy() {
        if (running === this) running = null
        awake?.let { if (it.isHeld) it.release() }
        awake = null
        super.onDestroy()
    }

    /** What the notification says: its title, what is going on, and what to say when Android's limit pauses it. */
    data class Work(val channel: String, val text: String, val paused: String)

    companion object {
        private const val TAG = "timtapper.work"
        private const val CHANNEL_ID = "timtapper-work"
        private const val NOTE_ID = 4611
        private const val PAUSED_ID = 4612
        private const val LONGEST_MS = 12 * 60 * 60 * 1000L

        // all of these on the UI thread only
        private var wanted: Work? = null
        private var last: Work? = null
        private var running: KeepRunning? = null
        private var starting = false

        /** Keeps the app running for `work`, or changes what the notification says; on the UI thread. */
        fun ask(activity: Activity, work: Work) {
            wanted = work
            last = work
            val service = running
            when {
                service != null -> manager(service).notify(NOTE_ID, build(service, work))
                !starting -> start(activity)
            }
        }

        /** Nothing needs the app any more; on the UI thread. A service still starting ends once it has shown itself. */
        fun release() {
            wanted = null
            running?.stopSelf()
            running = null // work that comes before it is gone starts a service again, not a note on this one
        }

        /** The app is on screen: starts what is wanted and was refused or paused while it wasn't. */
        fun resume(activity: Activity) {
            manager(activity).cancel(PAUSED_ID)
            if (wanted != null && running == null && !starting) start(activity)
        }

        private fun start(activity: Activity) {
            val intent = Intent(activity, KeepRunning::class.java)
            try {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    activity.startForegroundService(intent)
                } else {
                    activity.startService(intent)
                }
                starting = true
            } catch (e: IllegalStateException) { // not allowed while the app is out of sight
                Log.w(TAG, "waits for the app to be opened: ${e.javaClass.simpleName}")
            }
        }

        private fun tellPaused(context: Context, work: Work) {
            manager(context).notify(PAUSED_ID, build(context, work.copy(text = work.paused), ongoing = false))
        }

        private fun build(context: Context, work: Work, ongoing: Boolean = true): Notification {
            val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                // low: it shows in the list and makes no sound
                manager(context).createNotificationChannel(
                    NotificationChannel(CHANNEL_ID, work.channel, NotificationManager.IMPORTANCE_LOW),
                )
                Notification.Builder(context, CHANNEL_ID)
            } else {
                @Suppress("DEPRECATION")
                Notification.Builder(context).setPriority(Notification.PRIORITY_LOW)
            }
            return builder
                .setContentTitle("Timtapper")
                .setContentText(work.text)
                .setSmallIcon(context.applicationInfo.icon)
                .setContentIntent(openApp(context))
                .setOngoing(ongoing)
                .setAutoCancel(!ongoing)
                .setOnlyAlertOnce(true)
                .build()
        }

        private fun openApp(context: Context): PendingIntent {
            val intent = context.packageManager.getLaunchIntentForPackage(context.packageName)
                ?: Intent(context, MainActivity::class.java)
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_REORDER_TO_FRONT)
            val flags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            return PendingIntent.getActivity(context, 1, intent, flags)
        }

        private fun manager(context: Context) =
            context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
    }
}
