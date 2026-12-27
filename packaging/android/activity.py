#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 23:53:18.605889
Revised: 2026/12/27 06:08:12.775428

Put timtapper's own Android parts into the Gradle project dx generated, before Gradle builds it (dx 0.7.10 writes
its own project on every build):

- MainActivity.kt, which answers the back button and shares files, and UpdateInstaller.kt beside it, which installs a
  verified update through a PackageInstaller session (the in-app updater), with the permission that needs (the Google
  Play bundle goes without it: build.py calls `forbid_installs`);
- ReopenActivity.kt, which opens the app in a new process when Android reuses one the app already ran in, in a process
  of its own, and the lines of dx's WryActivity.kt that let an activity run no app (tao starts once in a process);
- TcgPlusSignIn.kt (the Bandai TCG+ sign-in window) and TokenVault.kt (the Keystore-encrypted token), beside it;
- KeepRunning.kt, the foreground service that keeps an import or a live event going after the person leaves the app,
  with its permissions, and AwakeWebView.kt, which wry's web view is built on, so the page isn't frozen meanwhile;
- the FileProvider shares go through (authority `<package>.files`, the app's cache folder's `shared/`), added to the
  manifest with its paths file, so a shared card never lands in the gallery;
- the launcher icon (launcher_icon.py) and the start screen's colour (start_screen.py);
- the API level it targets, and a Gradle plugin that builds for it (sdk_level.py).

Used by packaging/android/build.py (the release artifacts) and tests/rendered_rust/build_driven.py (the driven one).
dx's network config is left as it is: it allows plain HTTP only to 127.0.0.1, and Dioxus 0.7.10 sends every page
update over `ws://127.0.0.1` (dioxus-desktop's edits.rs), so without it a release opens on a blank window (2.3.0).
"""

import re
import shutil
from pathlib import Path

from launcher_icon import install_icon
from sdk_level import raise_sdk
from start_screen import install_start_screen

HERE = Path(__file__).resolve().parent
SOURCES = (
    HERE / "MainActivity.kt",
    HERE / "UpdateInstaller.kt",
    HERE / "ReopenActivity.kt",
    HERE / "TcgPlusSignIn.kt",
    HERE / "TokenVault.kt",
    HERE / "LiveNotifier.kt",
    HERE / "KeepRunning.kt",
    HERE / "AwakeWebView.kt",
)
MAIN = Path("app") / "src" / "main"
GENERATED = MAIN / "kotlin" / "dev" / "dioxus" / "main" / "MainActivity.kt"
WRY_ACTIVITY = GENERATED.with_name("WryActivity.kt")
WRY_WEB_VIEW = GENERATED.with_name("RustWebView.kt")
MANIFEST = MAIN / "AndroidManifest.xml"
PATHS = MAIN / "res" / "xml" / "timtapper_shared_files.xml"

PROVIDER = """
        <provider android:name="androidx.core.content.FileProvider"
            android:authorities="${applicationId}.files"
            android:exported="false"
            android:grantUriPermissions="true">
            <meta-data android:name="android.support.FILE_PROVIDER_PATHS"
                android:resource="@xml/timtapper_shared_files" />
        </provider>
    """

PERMISSION = '    <uses-permission android:name="android.permission.REQUEST_INSTALL_PACKAGES" />\n'
NOTIFICATION_PERMISSION = '    <uses-permission android:name="android.permission.POST_NOTIFICATIONS" />'

# what a foreground service that fetches data needs (KeepRunning.kt), and the wake lock it holds
WORK_PERMISSIONS = "\n".join(
    f'    <uses-permission android:name="android.permission.{name}" />'
    for name in ("FOREGROUND_SERVICE", "FOREGROUND_SERVICE_DATA_SYNC", "WAKE_LOCK")
)
# stopWithTask: swiped away in Recents, the app is closed and so is its work
KEEP_RUNNING = """
        <service android:name="dev.dioxus.main.KeepRunning"
            android:foregroundServiceType="dataSync"
            android:stopWithTask="true"
            android:exported="false" />
    """

REOPEN = """
        <activity android:name="dev.dioxus.main.ReopenActivity"
            android:process=":reopen"
            android:excludeFromRecents="true"
            android:exported="false" />
    """

# WryActivity.kt's calls into tao, each made only by an activity that runs the app
TAO_CALLS = (
    "create(this)",
    "start()",
    "resume()",
    "pause()",
    "stop()",
    "focus(hasFocus)",
    "save()",
    "memory()",
)
# tao's teardown, taken out: it aborts the app's threads on a destroyed mutex, and the process ends soon after anyway
TAO_TEARDOWN = "        super.onDestroy()\n        destroy()\n        onActivityDestroy()\n"
WRY_OPEN = "    open val handleBackNavigation: Boolean = true\n"
RUNS_APP = "    open val runsApp: Boolean = true\n"
PLAIN_VIEW = "): WebView(context) {"
AWAKE_VIEW = "): AwakeWebView(context) {"

PATHS_XML = """<?xml version="1.0" encoding="utf-8"?>
<!-- what timtapper hands to other apps: shared cards (MainActivity.shareFile) -->
<paths>
    <cache-path name="shared" path="shared/" />
</paths>
"""


# Every configuration change the activity takes in place. Android destroys and recreates an activity for a change it
# doesn't declare, and tao can't survive its activity being destroyed (the process aborts: "pthread_mutex_lock called
# on a destroyed mutex"); dx declares only orientation|screenLayout|screenSize|keyboardHidden, so a SIM or network
# change (mcc/mnc), a new language, dark mode, the font size or the display size each killed the app. The WebView
# follows them by itself. `assetsPaths` is a theme overlay going on or off (new wallpaper colours, the navigation style,
# and Android's own just after a boot); its name needs compileSdk 36, and older phones honour it all the same.
CONFIG_CHANGES = (
    "mcc|mnc|locale|touchscreen|keyboard|keyboardHidden|navigation|screenLayout|fontScale|uiMode|orientation"
    "|density|screenSize|smallestScreenSize|layoutDirection|colorMode|fontWeightAdjustment|grammaticalGender"
    "|assetsPaths"
)


def install_activity(gradle_project: Path) -> None:
    """Replaces dx's MainActivity.kt in `gradle_project` with timtapper's, makes the activity take every configuration
    change in place, adds the share FileProvider, puts in the launcher icon and the start screen's colour, and raises
    the API level."""
    target = gradle_project / GENERATED
    manifest = gradle_project / MANIFEST
    wry_activity = gradle_project / WRY_ACTIVITY
    wry_web_view = gradle_project / WRY_WEB_VIEW
    for needed in (target, manifest, wry_activity, wry_web_view):
        if not needed.exists():
            raise SystemExit(f"{needed} is missing: dx changed its Gradle project")
    for source in SOURCES:
        shutil.copyfile(source, target.parent / source.name)
    run_the_app_once(wry_activity)
    build_on_the_awake_view(wry_web_view)
    take_config_changes(manifest)
    add_provider(manifest)
    add_reopen(manifest)
    allow_installs(manifest)
    add_notification_permission(manifest)
    add_keep_running(manifest)
    paths = gradle_project / PATHS
    paths.parent.mkdir(parents=True, exist_ok=True)
    paths.write_text(PATHS_XML, encoding="utf-8")
    install_icon(gradle_project)
    install_start_screen(gradle_project)
    raise_sdk(gradle_project)


def clear_the_way(gradle_project: Path) -> None:
    """Takes KeepRunning.kt out again before dx builds: dx compiles the project once itself, against API 34, and a file
    left by the last build that answers an API 35 callback (`onTimeout`) stopped every build after the first."""
    (gradle_project / GENERATED).with_name("KeepRunning.kt").unlink(missing_ok=True)


def run_the_app_once(wry_activity: Path) -> None:
    """WryActivity.kt calls tao only for an activity that runs the app (`runsApp`, MainActivity.kt's to say), and leaves
    out tao's teardown; once (wry writes the file only when it is built again)."""
    text = wry_activity.read_text(encoding="utf-8")
    if RUNS_APP in text:
        return
    calls = [f"        {call}\n" for call in TAO_CALLS]
    if any(text.count(line) != 1 for line in (WRY_OPEN, TAO_TEARDOWN, *calls)):
        raise SystemExit(f"{wry_activity}: wry changed its activity")
    text = text.replace(WRY_OPEN, WRY_OPEN + RUNS_APP).replace(TAO_TEARDOWN, "        super.onDestroy()\n")
    for line in calls:
        text = text.replace(line, f"        if (runsApp) {line.lstrip()}")
    wry_activity.write_text(text, encoding="utf-8")


def build_on_the_awake_view(wry_web_view: Path) -> None:
    """wry's web view extends AwakeWebView.kt instead of Android's own; once (wry writes the file only when it is built
    again)."""
    text = wry_web_view.read_text(encoding="utf-8")
    if AWAKE_VIEW in text:
        return
    if text.count(PLAIN_VIEW) != 1:
        raise SystemExit(f"{wry_web_view}: wry changed its web view")
    wry_web_view.write_text(text.replace(PLAIN_VIEW, AWAKE_VIEW), encoding="utf-8")


def take_config_changes(manifest: Path) -> None:
    """The activity's `android:configChanges` set to [`CONFIG_CHANGES`], whatever dx wrote."""
    text = manifest.read_text(encoding="utf-8")
    activity = re.search(r'<activity\b[^>]*android:name="dev\.dioxus\.main\.MainActivity"[^>]*>', text, re.DOTALL)
    if activity is None:
        raise SystemExit(f"{manifest}: no dev.dioxus.main.MainActivity, dx changed its manifest")
    tag = re.sub(r'\s*android:configChanges="[^"]*"', "", activity.group())
    tag = tag.replace("<activity", f'<activity android:configChanges="{CONFIG_CHANGES}"', 1)
    manifest.write_text(text[: activity.start()] + tag + text[activity.end() :], encoding="utf-8")


def add_notification_permission(manifest: Path) -> None:
    """The notification permission (Android 13 and later asks the person for it, when live notices are turned on) in
    `manifest`, once."""
    text = manifest.read_text(encoding="utf-8")
    if NOTIFICATION_PERMISSION in text:
        return
    manifest.write_text(before_application(manifest, text, NOTIFICATION_PERMISSION + "\n"), encoding="utf-8")


def add_keep_running(manifest: Path) -> None:
    """KeepRunning.kt's service in `manifest` with its permissions, once."""
    text = manifest.read_text(encoding="utf-8")
    if "dev.dioxus.main.KeepRunning" in text:
        return
    text = before_application(manifest, text, WORK_PERMISSIONS)
    manifest.write_text(in_application(manifest, text, KEEP_RUNNING), encoding="utf-8")


def before_application(manifest: Path, text: str, line: str) -> str:
    """`text`, the contents of `manifest`, with `line` before its <application>."""
    if text.count("<application") != 1:
        raise SystemExit(f"{manifest}: expected one <application>, dx changed its manifest")
    return text.replace("<application", f"{line.strip()}\n    <application")


def allow_installs(manifest: Path) -> None:
    """The permission to install the app's own updates in `manifest`, once: every APK has it."""
    text = manifest.read_text(encoding="utf-8")
    if PERMISSION.strip() not in text:
        manifest.write_text(before_application(manifest, text, PERMISSION), encoding="utf-8")


def forbid_installs(manifest: Path) -> None:
    """That permission out of `manifest`: Google Play refuses apps that update themselves, so its bundle has none."""
    text = manifest.read_text(encoding="utf-8")
    manifest.write_text(text.replace(PERMISSION.strip(), ""), encoding="utf-8")


def add_reopen(manifest: Path) -> None:
    """ReopenActivity.kt's activity in `manifest`, once, in a process of its own."""
    text = manifest.read_text(encoding="utf-8")
    if "dev.dioxus.main.ReopenActivity" not in text:
        manifest.write_text(in_application(manifest, text, REOPEN), encoding="utf-8")


def in_application(manifest: Path, text: str, element: str) -> str:
    """`text`, the contents of `manifest`, with `element` as the last one of its <application>."""
    if text.count("</application>") != 1:
        raise SystemExit(f"{manifest}: expected one </application>, dx changed its manifest")
    return text.replace("</application>", element.lstrip("\n") + "</application>")


def add_provider(manifest: Path) -> None:
    """The FileProvider in `manifest`, once (dx rewrites the manifest only when its
    settings change)."""
    text = manifest.read_text(encoding="utf-8")
    if "androidx.core.content.FileProvider" in text:
        return
    manifest.write_text(in_application(manifest, text, PROVIDER), encoding="utf-8")
