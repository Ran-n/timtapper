/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 23:53:18.632521
+ Revised: 	2026/12/27 06:08:12.683406
*/

// timtapper's Android activity, copied over the one dx generates (packaging/android/activity.py) before Gradle runs.
//
// Android's back button is the app's to answer, as the Python app's was: an event screen returns to the screen
// before it, and on a tab a first press says "Press back again to exit" while a second within two seconds leaves.
// The page answers through `window.timtapperBack()` (crates/ui/workspace/src/back.rs). Leaving moves the app to
// the background, as Android's own back does on a root screen: the activity is never finished, since tao can't
// survive its activity being destroyed.
//
// Dark mode: the activity takes configuration changes in place (activity.py sets its configChanges), and the
// WebView takes `prefers-color-scheme` from the app's light theme, not the phone, so the page root's `data-system`
// carries the phone's setting: `systemDark` answers it at start (crates/platform/android/src/system.rs), before the
// page loads (crates/app/timtapper/src/launch.rs), and `onConfigurationChanged` sets it on every change.
//
// `pickFile` (crates/platform/android/src/picker.rs) opens Android's document picker: Dioxus 0.7.10's mobile
// build answers every file input with no file (its picker is desktop-only), so the page asks for a file this way
// and gets it back through `window.timtapperPicked` (name and base64 bytes, an error, or null when cancelled).
//
// `installApk` (crates/platform/updater/src/install/android.rs) hands a verified update to Android through a
// PackageInstaller session (UpdateInstaller.kt).
//
// `onDestroy` stops the app's background work (`stopBackgroundWork`, crates/app/timtapper/src/shutdown.rs): the app
// never finishes its activity, so this happens when it is swiped away in Recents or Android destroys it. The process
// ends a little later, once Android knows the activity is destroyed. tao starts only once in a process, so an activity
// that finds its process used runs no app: it hands over to ReopenActivity.kt, which opens the app in a new process, on
// the remembered tab.
//
// `shareFile` (called from crates/platform/share_sheet/src/android.rs) hands a file to Android's share sheet through
// the app's FileProvider (the authority `<package>.files`, which activity.py adds to the manifest): the file lives in
// the app's cache folder, so a shared card never lands in the gallery, and a failed write leaves nothing behind.
package dev.dioxus.main

import android.content.ClipData
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.provider.OpenableColumns
import android.provider.Settings
import android.util.Base64
import android.util.Log
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import org.json.JSONObject
import android.view.View
import android.webkit.WebView
import androidx.annotation.Keep
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import java.io.File

typealias BuildConfig = com.breren.timtapper.BuildConfig

class MainActivity : WryActivity() {
    private var page: WebView? = null

    /** Whether this activity runs the app: only the first one of a process can (activity.py makes WryActivity ask). */
    override val runsApp: Boolean = !processUsed

    /** WryActivity's own back handling asks the WebView, which an activity that runs no app doesn't have. */
    override val handleBackNavigation: Boolean get() = runsApp

    override fun onCreate(savedInstanceState: Bundle?) {
        processUsed = true
        super.onCreate(savedInstanceState)
        // before the first frame: the web view comes later, and until then the bars showed dx's grey and black
        paintBars(isDark(resources.configuration))
        if (runsApp) {
            appShown = true
        } else {
            ending.removeCallbacksAndMessages(null) // ReopenActivity ends this process, once it is up itself
            handingOver = handOver
            ending.postDelayed(handOver, if (appShown) HAND_OVER_TIMEOUT_MS else 0)
        }
    }

    /**
     * Opens the app in a new process. While the activity that ran it isn't destroyed yet, this waits for that (up to
     * HAND_OVER_TIMEOUT_MS): a process ended with a removed activity still in it makes Android end, a second after the
     * removal, whatever then runs under the app's name.
     */
    private val handOver = Runnable {
        handingOver = null
        startActivity(ReopenActivity.insteadOfThisProcess(this))
    }

    override fun onWebViewCreate(webView: WebView) {
        page = webView
        // transparent until the page paints its own background: the window's (start_screen.py) shows through, not
        // the WebView's white
        webView.setBackgroundColor(Color.TRANSPARENT)
        keepClearOfSystemBars()
        onBackPressedDispatcher.addCallback(this, back)
    }

    /**
     * Targeting API 35+ draws the app edge to edge (packaging/android/sdk_level.py): the page is padded clear of the
     * status and navigation bars, a display cutout and the keyboard (which no longer resizes the window).
     */
    private fun keepClearOfSystemBars() {
        val content = findViewById<View>(android.R.id.content)
        ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
            val kinds = WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or
                WindowInsetsCompat.Type.ime()
            val clear = insets.getInsets(kinds)
            view.setPadding(clear.left, clear.top, clear.right, clear.bottom)
            WindowInsetsCompat.CONSUMED
        }
    }

    /**
     * The bars in the start screen's colour for the phone's mode, with icons that read on it. The window's background
     * is set again since the activity takes a mode change in place: the drawable it opened with keeps the old mode's
     * colour. Before Android 15 the bars have a colour of their own (dx's theme leaves them grey and black); before
     * Android 8 the navigation bar's buttons are always white, so it keeps its black.
     */
    @Suppress("DEPRECATION")
    private fun paintBars(dark: Boolean) {
        val colour = ContextCompat.getColor(this, com.breren.timtapper.R.color.timtapper_window)
        window.setBackgroundDrawable(ColorDrawable(colour))
        if (Build.VERSION.SDK_INT in Build.VERSION_CODES.O until Build.VERSION_CODES.VANILLA_ICE_CREAM) {
            window.statusBarColor = colour
            window.navigationBarColor = colour
        }
        val bars = WindowCompat.getInsetsController(window, window.decorView)
        bars.isAppearanceLightStatusBars = !dark
        bars.isAppearanceLightNavigationBars = !dark
    }

    /**
     * The back key, asked of the page (crates/ui/workspace/src/back.rs): an event goes back, a tab asks for a second
     * press, and "exit" moves the app to the background. Through the back dispatcher: an app targeting Android 16
     * gets no KEYCODE_BACK.
     */
    private val back = object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() {
            val view = page
            if (view == null) {
                moveTaskToBack(true)
                return
            }
            view.evaluateJavascript("window.timtapperBack ? window.timtapperBack() : 'exit'") { answer ->
                // the page's answer to each press (handled or exit; null when the script didn't run)
                Log.i(BACK_TAG, "back: the page answered $answer")
                if (answer == "\"exit\"") {
                    moveTaskToBack(true)
                }
            }
        }
    }

    /** Whether the phone is in dark mode now. */
    @Keep
    fun systemDark(): Boolean = isDark(resources.configuration)

    /** Stops the app's background work and logs "stopped" (crates/app/timtapper/src/shutdown.rs). */
    private external fun stopBackgroundWork()

    override fun onDestroy() {
        super.onDestroy() // without tao's teardown, which aborts the app's threads (activity.py takes it out)
        reads.shutdownNow()
        if (!runsApp) return
        appShown = false
        // Not here, inside the callback: Android would never hear that the activity is destroyed, and a second later it
        // ends the app by name, which by then is the app opened again. Off the UI thread, since the work has up to
        // 1.5 s to stop and Android waits only one.
        Thread({
            stopBackgroundWork()
            val next = handingOver
            if (next == null) {
                ending.postDelayed({ Process.killProcess(Process.myPid()) }, END_DELAY_MS)
            } else {
                ending.removeCallbacks(next)
                ending.post(next)
            }
        }, "timtapper-stop").start()
    }

    /** Whether the person has the app on screen: between onResume and onPause. */
    @Volatile
    private var onScreen = false

    /** Asked before a notice goes to the system. The page can't say it: one out of sight may never answer. */
    @Keep
    fun isOnScreen(): Boolean = onScreen

    override fun onPause() {
        onScreen = false
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        onScreen = true
        UpdateInstaller.showWaiting(this) // an update's confirmation asked for while the app was in the background
        if (runsApp) KeepRunning.resume(this)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        val brightness = if (isDark(newConfig)) "dark" else "light"
        page?.evaluateJavascript("document.documentElement.dataset.system = '$brightness'", null)
        paintBars(isDark(newConfig))
    }

    private fun isDark(config: Configuration): Boolean =
        (config.uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES

    private val picker = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri -> deliverPicked(uri) }

    /** Opens the document picker for the comma-separated MIME types `mimes`; the answer goes to the page. */
    @Keep
    fun pickFile(mimes: String) {
        runOnUiThread { picker.launch(mimes.split(',').map { it.trim() }.toTypedArray()) }
    }

    /** Reads the picked file off the UI thread. The page asks for one pick at a time and waits for its answer. */
    private val reads = java.util.concurrent.Executors.newSingleThreadExecutor()

    private fun deliverPicked(uri: Uri?) {
        if (uri == null) {
            answerPicked(pickedScript("null"))
            return
        }
        reads.execute {
            val script = readPicked(uri)
            runOnUiThread { answerPicked(script) }
        }
    }

    /** The script that hands `answer` (JSON, or null) to the page. */
    private fun pickedScript(answer: String): String = "window.timtapperPicked && window.timtapperPicked($answer)"

    /** The script for the picked file, read and encoded here, off the UI thread; a failed read is logged. */
    private fun readPicked(uri: Uri): String = try {
        pickedScript(pickedAnswer(uri))
    } catch (e: Exception) {
        failedPick(e)
    } catch (e: OutOfMemoryError) {
        failedPick(e)
    }

    /** Logs why a picked file couldn't be read and returns the script that tells the page. */
    private fun failedPick(e: Throwable): String {
        Log.e(TAG, "the picked file couldn't be read", e)
        return pickedScript(JSONObject().put("error", e.message ?: e.javaClass.simpleName).toString())
    }

    /** The picked file as JSON: its name and base64 bytes, or a mark that it is over the limit. */
    private fun pickedAnswer(uri: Uri): String {
        val bytes = contentResolver.openInputStream(uri)?.use { readAtMost(it, MAX_PICKED_BYTES) }
            ?: throw java.io.IOException("the file couldn't be opened")
        val picked = JSONObject()
        picked.put("name", displayName(uri))
        if (bytes.size > MAX_PICKED_BYTES) {
            picked.put("tooLarge", true) // not handed on: the page says the file is too large
        } else {
            picked.put("data", Base64.encodeToString(bytes, Base64.NO_WRAP))
        }
        return picked.toString()
    }

    /**
     * Answers the page with `script` on the UI thread, unless the screen is gone. A file too big to send for the memory
     * left is answered as a failed read: without an answer the page would wait, and Import stay busy, for good.
     */
    private fun answerPicked(script: String) {
        val view = page
        if (isDestroyed || view == null) {
            Log.i(TAG, "the screen is gone: the pick's answer is not sent")
            return
        }
        try {
            view.evaluateJavascript(script, null)
        } catch (e: OutOfMemoryError) {
            view.evaluateJavascript(failedPick(e), null)
        }
    }

    /**
     * Reads `input` in chunks until more than `limit` bytes have come, so a file over it is known without reading all
     * of it; the result can hold up to one chunk more than `limit`.
     */
    private fun readAtMost(input: java.io.InputStream, limit: Int): ByteArray {
        val out = java.io.ByteArrayOutputStream()
        val buffer = ByteArray(64 * 1024)
        while (out.size() <= limit) {
            val read = input.read(buffer)
            if (read < 0) break
            out.write(buffer, 0, read)
        }
        return out.toByteArray()
    }

    private fun displayName(uri: Uri): String =
        contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
            if (cursor.moveToFirst()) cursor.getString(0) else null
        } ?: uri.lastPathSegment ?: "file"

    /** Shares `bytes` as `name`; null when the share sheet opened, else why it couldn't. */
    @Keep
    fun shareFile(name: String, mime: String, bytes: ByteArray): String? {
        val folder = File(cacheDir, SHARED_FOLDER)
        folder.listFiles()?.forEach { it.delete() } // only the latest share is kept
        if (!folder.isDirectory && !folder.mkdirs()) {
            return "could not create $folder"
        }
        val file = File(folder, name)
        try {
            file.writeBytes(bytes)
        } catch (e: java.io.IOException) {
            file.delete()
            return "could not write $name: ${e.message}"
        }
        val uri = FileProvider.getUriForFile(this, "$packageName.files", file)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = mime
            putExtra(Intent.EXTRA_STREAM, uri)
            clipData = ClipData.newRawUri(name, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        startActivity(Intent.createChooser(send, null))
        return null
    }

    /**
     * Hands the verified update at `path` (in the cache folder's updates/) to Android's package installer through a
     * session (UpdateInstaller.kt); null once committed, else why not. Without permission to install apps, Android's
     * screen for that opens instead.
     */
    @Keep
    fun installApk(path: String): String? {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !packageManager.canRequestPackageInstalls()) {
            startActivity(
                Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName"))
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            )
            return "allow timtapper to install apps, then try again"
        }
        return UpdateInstaller(this).install(path)
    }

    /**
     * Opens the Bandai TCG+ sign-in window for `config`, the JSON that crates/platform/tcg_plus_session starts it with
     * (TcgPlusSignIn.kt). Its answer comes through [tcgPlusPoll].
     */
    @Keep
    fun tcgPlusStart(config: String) {
        TcgPlusSignIn(this).start(config)
    }

    /** The sign-in window's answer (its JSON line) once it has one; null while the window is open. */
    @Keep
    fun tcgPlusPoll(): String? = TcgPlusSignIn.poll()

    /** Closes the sign-in window if it is open (the Rust side gave up waiting for it). */
    @Keep
    fun tcgPlusCancel() = TcgPlusSignIn.cancel()

    /** Stores `value` as the secret `name` (TokenVault.kt); a failure throws to the Rust side. */
    @Keep
    fun tokenSave(name: String, value: String) = TokenVault(this).save(name, value)

    /** The stored secret `name`, or null when there is none (TokenVault.kt). */
    @Keep
    fun tokenLoad(name: String): String? = TokenVault(this).load(name)

    /** Removes the stored secret `name` (TokenVault.kt). */
    @Keep
    fun tokenForget(name: String) = TokenVault(this).forget(name)

    /** Posts a live notice (LiveNotifier.kt); null once posted, else why not. */
    @Keep
    fun notifyPost(channel: String, title: String, body: String): String? =
        LiveNotifier(this).post(channel, title, body)

    /** Whether the app may post notices now (the Android 13 permission, or none needed). */
    @Keep
    fun notifyPermitted(): Boolean = LiveNotifier(this).permitted()

    /** Whether the app's notifications are switched on in the system settings. */
    @Keep
    fun notifyEnabled(): Boolean = LiveNotifier(this).enabled()

    /** Asks for the notification permission (LiveNotifier.kt). */
    @Keep
    fun notifyRequest() = LiveNotifier(this).request()

    /** Keeps the app running out of sight while it works (KeepRunning.kt), or changes what its notification says. */
    @Keep
    fun workGoing(channel: String, text: String, paused: String) =
        runOnUiThread {
            (page as? AwakeWebView)?.keepAwake(true)
            KeepRunning.ask(this, KeepRunning.Work(channel, text, paused))
        }

    /** The work is over: the app may rest again out of sight. */
    @Keep
    fun workDone() = runOnUiThread {
        (page as? AwakeWebView)?.keepAwake(false)
        KeepRunning.release()
    }

    private companion object {
        /** A backup's size limit, `timtapper_backup::MAX_BYTES` (50 MiB); `test_android_build.py` keeps them equal. */
        const val MAX_PICKED_BYTES = 50 shl 20
        const val SHARED_FOLDER = "shared"
        const val TAG = "timtapper.picker"
        const val BACK_TAG = "timtapper.back"

        /** From the work's stop to the process's end: longer than Android takes to note the destroyed activity. */
        const val END_DELAY_MS = 3_000L

        /** The longest an activity that runs no app waits for the one that did to be destroyed. */
        const val HAND_OVER_TIMEOUT_MS = 1_500L

        /** Whether the activity that ran the app in this process is still there. */
        @Volatile
        var appShown = false

        /** What opens the app in a new process, while it waits for that. */
        @Volatile
        var handingOver: Runnable? = null

        /** Whether an activity has already run the app in this process. */
        var processUsed = false

        /** Holds the process's end while it waits. */
        val ending = Handler(Looper.getMainLooper())
    }
}
