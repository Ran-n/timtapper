/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:58:09.960591
+ Revised: 	2026/12/21 14:43:18.613154
*/

// timtapper's Bandai TCG+ sign-in window, copied beside MainActivity.kt (packaging/activity.py) before Gradle runs.
//
// The window is a full-screen Dialog over the activity: a header with the title and a close mark, and a WebView that
// opens TCG+'s page. Each second it asks the page for the session token (the script comes from Rust,
// crates/platform/tcg_plus_session/src/page.rs, and reads it only while the page is on TCG+'s host). The first token
// is the answer; closing the window (the close mark, or Back) before that is "cancelled". The answer is one JSON line,
// the same one the Windows window gives (crates/platform/tcg_plus_session/src/answer.rs): Rust polls for it through
// MainActivity.tcgPlusPoll.
//
// Only TCG+'s own site is cleared before a sign-in (its local storage and cookies), so the app's own WebView data is
// left as it is; the page is never given the app's pages. Nothing here logs the token: the log lines name the page
// without its query, and the outcome.
package dev.dioxus.main

import android.app.Activity
import android.app.Dialog
import android.graphics.Color
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.Gravity
import android.view.ViewGroup
import android.webkit.CookieManager
import android.webkit.WebStorage
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.LinearLayout
import android.widget.TextView
import org.json.JSONObject
import org.json.JSONTokener
import java.net.URI

class TcgPlusSignIn(private val activity: Activity) {
    /** Opens the window for `config`, a JSON object: title, url, host and the token script. */
    fun start(config: String) {
        activity.runOnUiThread { open(config) }
    }

    private fun open(config: String) {
        val settings = JSONObject(config)
        val webView = createWebView() ?: return
        val dialog = Dialog(activity, android.R.style.Theme_DeviceDefault_NoActionBar_Fullscreen)
        val session = Session(dialog, webView, settings.getString("script"), settings.getString("url"))
        answer = null
        current = session
        dialog.setContentView(layout(settings.getString("title"), session))
        dialog.setOnCancelListener { finish(CANCELLED) }
        dialog.setOnDismissListener { release(session) }
        clearSite(session.url)
        configure(session, settings.getString("host"))
        webView.loadUrl(session.url)
        dialog.show()
        Log.i(TAG, "sign-in window opened")
    }

    /** The WebView, or null when Android has no WebView to show (the answer then says so). */
    private fun createWebView(): WebView? {
        val missing = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && WebView.getCurrentWebViewPackage() == null
        if (missing) {
            Log.e(TAG, "no WebView package: the sign-in window can't open")
            finish(ENGINE_MISSING)
            return null
        }
        return try {
            WebView(activity)
        } catch (e: RuntimeException) {
            Log.e(TAG, "the WebView didn't start", e)
            finish(failed("the web view didn't start: ${e.message}"))
            null
        }
    }

    private fun configure(session: Session, host: String) {
        session.webView.settings.javaScriptEnabled = true
        session.webView.settings.domStorageEnabled = true
        CookieManager.getInstance().setAcceptCookie(true)
        session.webView.webViewClient = Pages(session)
        Log.i(TAG, "sign-in page host: $host")
    }

    /**
     * The window's pages. The first page it opens is cleared of the site's own storage (asynchronous clearing is not
     * enough: the page would read the old token first), and the site is opened again; the token is asked for only from
     * that second page on.
     */
    private class Pages(private val session: Session) : WebViewClient() {
        private var cleared = false

        override fun onPageStarted(view: WebView, url: String, favicon: android.graphics.Bitmap?) {
            Log.i(TAG, "page started: ${withoutQuery(url)}")
        }

        override fun onPageFinished(view: WebView, url: String) {
            Log.i(TAG, "page finished: ${withoutQuery(url)}")
            if (cleared) {
                session.tick()
                return
            }
            cleared = true
            view.evaluateJavascript(CLEAR_SCRIPT) { raw ->
                if (raw != CLEARED) Log.e(TAG, "the site's storage wasn't cleared: $raw")
                view.loadUrl(session.url)
            }
        }
    }

    /** The window's header (title and close mark) above the page. */
    private fun layout(title: String, session: Session): LinearLayout {
        val header = LinearLayout(activity).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(PAD, PAD, PAD, PAD)
            setBackgroundColor(Color.rgb(0x22, 0x22, 0x22))
        }
        header.addView(TextView(activity).apply {
            text = title
            setTextColor(Color.WHITE)
            textSize = TITLE_SP
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        header.addView(TextView(activity).apply {
            text = CLOSE_MARK
            setTextColor(Color.WHITE)
            textSize = TITLE_SP
            setPadding(PAD, 0, PAD, 0)
            setOnClickListener { session.dialog.dismiss() }
        })
        return LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            addView(header, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            addView(session.webView, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        }
    }

    /** One window's state: its dialog, its page and the token script, and the timer that asks for the token. */
    private class Session(val dialog: Dialog, val webView: WebView, val script: String, val url: String) {
        val timer = Handler(Looper.getMainLooper())

        fun tick() {
            timer.removeCallbacksAndMessages(null)
            timer.postDelayed(::ask, POLL_MS)
        }

        private fun ask() {
            webView.evaluateJavascript(script) { raw ->
                val token = tokenOf(raw)
                if (token != null) {
                    finish(JSONObject().put("outcome", "token").put("token", token).toString())
                } else {
                    tick()
                }
            }
        }
    }

    companion object {
        private const val TAG = "timtapper.sign_in"
        private const val POLL_MS = 1000L
        private const val PAD = 24
        private const val TITLE_SP = 18f
        private const val CLOSE_MARK = "\u2715"
        private const val CLEAR_SCRIPT = "(() => { localStorage.clear(); sessionStorage.clear(); return \"cleared\"; })()"
        private const val CLEARED = "\"cleared\""
        private const val CANCELLED = "{\"outcome\":\"cancelled\"}"
        private const val ENGINE_MISSING = "{\"outcome\":\"engine_missing\"}"

        /** The answer to the last window: null while it is open. Read by the Rust side on its own thread. */
        @Volatile
        private var answer: String? = null

        /** The window open now, if any. Touched on the main thread only. */
        private var current: Session? = null

        /** The window's answer, once it has one (its JSON line); null while it is open. */
        fun poll(): String? = answer

        /** Closes the window (Rust's timeout): no answer is given, and the poll ends. */
        fun cancel() {
            Handler(Looper.getMainLooper()).post { current?.dialog?.dismiss() }
        }

        private fun failed(detail: String): String = JSONObject().put("outcome", "failed").put("detail", detail).toString()

        /** The token in the script's result (JSON: a string or null), or null when there is none yet. */
        private fun tokenOf(raw: String?): String? {
            val value = try {
                JSONTokener(raw ?: "null").nextValue()
            } catch (e: org.json.JSONException) {
                Log.e(TAG, "the page's answer couldn't be read", e)
                return null
            }
            return (value as? String)?.takeIf { it.isNotEmpty() }
        }

        /** Sets the answer, once, and closes the window. */
        private fun finish(result: String) {
            if (answer != null) return
            answer = result
            Log.i(TAG, "sign-in answered: ${if (result.startsWith("{\"outcome\":\"token\"")) "token" else result}")
            current?.dialog?.dismiss()
        }

        /** Stops the window's timer and page after it closes; a window still unanswered is cancelled. */
        private fun release(session: Session) {
            session.timer.removeCallbacksAndMessages(null)
            session.webView.stopLoading()
            session.webView.destroy()
            clearSite(session.url) // the site's storage holds the session: it goes, the token is kept by the Keystore
            if (current === session) current = null
            if (answer == null) finish(CANCELLED)
        }

        /** Forgets TCG+'s own local storage and cookies, before a sign-in and after it. Other sites are kept. */
        private fun clearSite(url: String) {
            val uri = URI(url)
            val origin = "${uri.scheme}://${uri.authority}" // with the port: WebStorage keys an origin by it
            WebStorage.getInstance().deleteOrigin(origin)
            val cookies = CookieManager.getInstance()
            cookies.getCookie(url)?.split(";")?.forEach { pair ->
                val name = pair.substringBefore("=").trim()
                if (name.isNotEmpty()) cookies.setCookie(url, "$name=; Max-Age=0; Path=/")
            }
            cookies.flush()
        }

        private fun withoutQuery(url: String): String = url.substringBefore("?").substringBefore("#")
    }
}
