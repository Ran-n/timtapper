/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 09:02:46.137283
+ Revised: 	2026/12/24 10:49:10.656216
*/

// timtapper opened again while its last process is still there, copied beside MainActivity.kt
// (packaging/android/activity.py) before Gradle runs.
//
// Android may put a new MainActivity into the process whose last one it destroyed (opened again right after a
// swipe-away, or after Android destroyed the activity itself), and tao can start only once in a process. MainActivity
// then opens this activity, which activity.py puts in a process of its own (`:reopen`): it ends the used process, waits
// until it is gone, and opens the app as its icon does, in a new one. It never loads the app's library.
package dev.dioxus.main

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.os.Process
import android.os.SystemClock
import android.util.Log
import java.io.File

class ReopenActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val used = intent.getIntExtra(USED_PROCESS, 0)
        Log.i(TAG, "opening the app again in a new process, instead of $used")
        Thread({
            end(used)
            runOnUiThread {
                startActivity(asFromItsIcon())
                finish()
            }
        }, "timtapper-reopen").start()
    }

    /** Ends the process `pid` (Android lets an app end only its own) and waits until it is gone. */
    private fun end(pid: Int) {
        if (pid <= 0 || pid == Process.myPid()) return
        Process.killProcess(pid)
        val deadline = SystemClock.uptimeMillis() + END_TIMEOUT_MS
        while (File("/proc/$pid").exists()) {
            if (SystemClock.uptimeMillis() > deadline) {
                Log.w(TAG, "the process $pid is still there: opening the app all the same")
                return
            }
            Thread.sleep(END_POLL_MS)
        }
    }

    /**
     * The launcher's own intent, on an emptied task. The task keeps it: one that differs (the package set too, as
     * `getLaunchIntentForPackage` does) would make the icon add a second MainActivity instead of showing the first.
     */
    private fun asFromItsIcon(): Intent =
        Intent(Intent.ACTION_MAIN)
            .addCategory(Intent.CATEGORY_LAUNCHER)
            .setClass(this, MainActivity::class.java)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)

    companion object {
        private const val TAG = "timtapper.reopen"
        private const val USED_PROCESS = "used_process"
        private const val END_TIMEOUT_MS = 2_000L
        private const val END_POLL_MS = 10L

        /** Opens the app again in place of this process. */
        fun insteadOfThisProcess(context: Context): Intent =
            Intent(context, ReopenActivity::class.java).putExtra(USED_PROCESS, Process.myPid())
    }
}
