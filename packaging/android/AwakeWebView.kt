/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 02:54:33.125789
+ Revised: 	2026/12/27 06:08:12.509065
*/

// The WebView under wry's (RustWebView.kt, whose superclass packaging/android/activity.py changes to this one).
//
// Out of sight, Chromium freezes a page after five minutes: no script of it runs any more. Dioxus runs none of the
// app's tasks until the page has answered its last update, so an event followed live stood still after its first change,
// with the service (KeepRunning.kt) holding the process awake for nothing. While the app works (`keepAwake`), this view
// says its window is still shown, so the page is never frozen; when the work ends, it says what is true again.
package dev.dioxus.main

import android.content.Context
import android.view.View
import android.webkit.WebView

open class AwakeWebView(context: Context) : WebView(context) {
    private var awake = false
    private var paused = false

    /** Whether the page has work to go on with out of sight; on the UI thread. */
    fun keepAwake(on: Boolean) {
        if (awake == on) return
        awake = on
        if (paused) {
            if (on) super.onResume() else super.onPause()
        }
        super.onWindowVisibilityChanged(shown(windowVisibility))
    }

    private fun shown(window: Int): Int = if (awake) View.VISIBLE else window

    override fun onPause() {
        paused = true
        if (!awake) super.onPause()
    }

    override fun onResume() {
        paused = false
        super.onResume()
    }

    override fun onWindowVisibilityChanged(visibility: Int) = super.onWindowVisibilityChanged(shown(visibility))
}
