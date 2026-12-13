/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 23:53:18.632521
+ Revised: 	2026/12/13 08:39:03.015126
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
// carries the phone's setting: `systemDark` answers it at start (crates/platform/android/src/system.rs) and
// `onConfigurationChanged` sets it on every change.
//
// `pickFile` (crates/platform/android/src/picker.rs) opens Android's document picker: Dioxus 0.7.10's mobile
// build answers every file input with no file (its picker is desktop-only), so the page asks for a file this way
// and gets it back through `window.timtapperPicked` (name and base64 bytes, an error, or null when cancelled).
//
// `installApk` (crates/platform/updater/src/install/android.rs) hands a verified update to the package installer
// through the same provider.
//
// `onDestroy` stops the app's background work first (`stopBackgroundWork`, crates/app/timtapper/src/shutdown.rs): the
// app never finishes its activity, so this happens when it is swiped away in Recents or Android destroys it. Then it
// ends the process, since tao can't run a recreated activity: the next open starts fresh on the remembered tab.
//
// `shareFile` (called from crates/platform/share_sheet/src/android.rs) hands a file to Android's share sheet through
// the app's FileProvider (the authority `<package>.files`, which activity.py adds to the manifest): the file lives in
// the app's cache folder, so a shared card never lands in the gallery, and a failed write leaves nothing behind.
package dev.dioxus.main

import android.content.ClipData
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Process
import android.provider.OpenableColumns
import android.provider.Settings
import android.util.Base64
import androidx.activity.result.contract.ActivityResultContracts
import org.json.JSONObject
import android.view.KeyEvent
import android.webkit.WebView
import androidx.annotation.Keep
import androidx.core.content.FileProvider
import java.io.File

typealias BuildConfig = com.breren.timtapper.BuildConfig

class MainActivity : WryActivity() {
    private var page: WebView? = null

    override fun onWebViewCreate(webView: WebView) {
        page = webView
        // transparent until the page paints its own background: the window's (start_screen.py) shows through, not
        // the WebView's white
        webView.setBackgroundColor(Color.TRANSPARENT)
    }

    /** Whether the phone is in dark mode now. */
    @Keep
    fun systemDark(): Boolean = isDark(resources.configuration)

    /** Stops the app's background work and logs "stopped" (crates/app/timtapper/src/shutdown.rs). */
    private external fun stopBackgroundWork()

    override fun onDestroy() {
        stopBackgroundWork()
        // tao 0.34 can't outlive its activity: once WryActivity.onDestroy tears it down, the app's threads abort on a
        // destroyed mutex, and a recreated activity would start the app's main again in this process. So the process
        // ends here, its work stopped and every write already saved: the next open starts fresh on the remembered tab.
        Process.killProcess(Process.myPid())
        super.onDestroy() // reached only if the kill is refused
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        val brightness = if (isDark(newConfig)) "dark" else "light"
        page?.evaluateJavascript("document.documentElement.dataset.system = '$brightness'", null)
    }

    private fun isDark(config: Configuration): Boolean =
        (config.uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES

    override fun onKeyDown(keyCode: Int, event: KeyEvent?): Boolean {
        val view = page
        if (keyCode != KeyEvent.KEYCODE_BACK || view == null) {
            return super.onKeyDown(keyCode, event)
        }
        view.evaluateJavascript("window.timtapperBack ? window.timtapperBack() : 'exit'") { answer ->
            if (answer == "\"exit\"") {
                moveTaskToBack(true)
            }
        }
        return true
    }

    private val picker = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri -> deliverPicked(uri) }

    /** Opens the document picker for the comma-separated MIME types `mimes`; the answer goes to the page. */
    @Keep
    fun pickFile(mimes: String) {
        runOnUiThread { picker.launch(mimes.split(',').map { it.trim() }.toTypedArray()) }
    }

    private fun deliverPicked(uri: Uri?) {
        val answer = if (uri == null) {
            "null"
        } else {
            try {
                val bytes = contentResolver.openInputStream(uri)?.use { it.readBytes() }
                    ?: throw java.io.IOException("the file couldn't be opened")
                val picked = JSONObject()
                picked.put("name", displayName(uri))
                picked.put("data", Base64.encodeToString(bytes, Base64.NO_WRAP))
                picked.toString()
            } catch (e: Exception) {
                JSONObject().put("error", e.message ?: e.javaClass.simpleName).toString()
            }
        }
        page?.evaluateJavascript("window.timtapperPicked && window.timtapperPicked($answer)", null)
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
     * Hands the verified update at `path` (in the cache folder's updates/) to the package installer; null when it
     * opened, else why not. Without permission to install apps, Android's screen for that opens instead.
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
        val uri = FileProvider.getUriForFile(this, "$packageName.files", File(path))
        val install = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "application/vnd.android.package-archive")
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        startActivity(install)
        return null
    }

    private companion object {
        const val SHARED_FOLDER = "shared"
    }
}
