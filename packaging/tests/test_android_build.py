#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:30:25.587195
Revised: 2026/12/27 06:08:12.932539

packaging/android/build.py, activity.py and launcher_icon.py: version codes, file names, checksums, the manifest's
FileProvider and the launcher icon, without building anything.
"""

import re
import subprocess
import sys
import zipfile
from pathlib import Path

import blake3
import pytest
from PIL import Image, ImageColor

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "android"))
import activity
import app_icon  # packaging/, which launcher_icon puts on the path
import build
import launcher_icon
import release_files
import sdk_level
import start_screen

VERSION = "1.6.0"
MAIN_ACTIVITY = activity.HERE / "MainActivity.kt"


def test_every_artifact_is_named_after_the_version():
    names = [a.name(VERSION) for a in build.ARTIFACTS]
    assert names == [
        "timtapper-1.6.0-arm64-v8a.apk",
        "timtapper-1.6.0-armeabi-v7a.apk",
        "timtapper-1.6.0-x86_64.apk",
        "timtapper-1.6.0-universal.apk",
        "timtapper-1.6.0.aab",
    ]


def test_version_codes_follow_the_python_build():
    codes = {a.label: a.version_code(VERSION) for a in build.ARTIFACTS}
    assert codes == {
        "arm64-v8a": 106002000,
        "armeabi-v7a": 106001000,
        "x86_64": 106004000,
        "universal": 106005000,
        "bundle": 106000000,
    }


def test_every_code_sorts_above_the_python_releases():
    python_1_5_0_highest = 105004000  # x86_64, the highest offset
    assert min(a.version_code(VERSION) for a in build.ARTIFACTS) > python_1_5_0_highest


@pytest.mark.regression
def test_the_universal_apk_installs_over_any_abis_of_its_version():
    """Android refuses a lower code than the installed one. The universal APK, the one the README recommends, had no
    offset, so it was refused over an ABI's APK of the same version, and uninstalling that one deletes the events."""
    codes = {a.label: a.version_code(VERSION) for a in build.ARTIFACTS if a.label != "bundle"}
    assert max(codes, key=codes.get) == "universal"
    assert codes["universal"] < min(a.version_code("1.6.1") for a in build.ARTIFACTS), "every update still installs"


@pytest.mark.parametrize("version", ["1.100.0", "1.0.100", "1.5", "v1.5.0"])
def test_a_version_the_code_cannot_hold_is_refused(version):
    with pytest.raises(SystemExit):
        build.version_code(version, "x86_64")


def test_the_apks_carry_one_abi_and_the_universal_and_bundle_all():
    by_label = {a.label: a for a in build.ARTIFACTS}
    assert by_label["x86_64"].abis == ("x86_64",)
    assert set(by_label["universal"].abis) == set(by_label["bundle"].abis) == set(build.TRIPLES)
    assert by_label["bundle"].task == "bundleRelease"


def test_the_checksum_is_b3sums_format(tmp_path):
    apk = tmp_path / "timtapper-1.6.0-x86_64.apk"
    apk.write_bytes(b"apk bytes")
    checksum = release_files.write_checksum(apk)
    assert checksum.name == "timtapper-1.6.0-x86_64.apk.b3"
    assert checksum.read_bytes() == f"{blake3.blake3(b'apk bytes').hexdigest()}  {apk.name}\n".encode()


MANIFEST = """<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <application android:label="@string/app_name">
        <activity android:configChanges="orientation|screenLayout|screenSize|keyboardHidden" android:exported="true"
            android:label="@string/app_name" android:name="dev.dioxus.main.MainActivity">
        </activity>
    </application>
</manifest>
"""


# wry's activity, as wry 0.53 writes it (its calls into tao; the rest left out)
WRY_ACTIVITY = """abstract class WryActivity : AppCompatActivity() {
    open val handleBackNavigation: Boolean = true

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        create(this)
    }

    override fun onStart() {
        super.onStart()
        start()
    }

    override fun onResume() {
        super.onResume()
        resume()
    }

    override fun onPause() {
        super.onPause()
        pause()
    }

    override fun onStop() {
        super.onStop()
        stop()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        focus(hasFocus)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        save()
    }

    override fun onDestroy() {
        super.onDestroy()
        destroy()
        onActivityDestroy()
    }

    override fun onLowMemory() {
        super.onLowMemory()
        memory()
    }
    private external fun create(activity: WryActivity)
    private external fun destroy()
}
"""


# wry's web view, its first lines
WRY_WEB_VIEW = """@SuppressLint("RestrictedApi")
class RustWebView(context: Context, val initScripts: Array<String>, val id: String): WebView(context) {
    val isDocumentStartScriptEnabled: Boolean
}
"""


DX_APP_BUILD = """android {
    namespace="com.breren.timtapper"
    compileSdk = 34
    defaultConfig {
        applicationId = "com.breren.timtapper"
        minSdk = 24
        targetSdk = 34
    }
}
"""
DX_ROOT_BUILD = """buildscript {
    dependencies {
        classpath("com.android.tools.build:gradle:8.7.0")
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.0.20")
    }
}
"""


def gradle_project(root: Path) -> Path:
    (root / activity.GENERATED).parent.mkdir(parents=True)
    (root / activity.GENERATED).write_text("dx's activity")
    (root / activity.WRY_ACTIVITY).write_text(WRY_ACTIVITY)
    (root / activity.WRY_WEB_VIEW).write_text(WRY_WEB_VIEW)
    (root / activity.MANIFEST).write_text(MANIFEST)
    (root / sdk_level.APP_BUILD).write_text(DX_APP_BUILD)
    (root / sdk_level.ROOT_BUILD).write_text(DX_ROOT_BUILD)
    dx_resources(root)
    return root


def test_the_app_targets_the_newest_android_with_a_plugin_that_builds_for_it(tmp_path):
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)  # dx's project patched twice reads the same
    app = (project / sdk_level.APP_BUILD).read_text()
    assert "compileSdk = 36" in app and "targetSdk = 36" in app and "minSdk = 24" in app, app
    root = (project / sdk_level.ROOT_BUILD).read_text()
    assert 'classpath("com.android.tools.build:gradle:8.13.0")' in root and "kotlin-gradle-plugin:2.0.20" in root


@pytest.mark.parametrize(("file", "text"), [("APP_BUILD", "targetSdk = 34"), ("ROOT_BUILD", "gradle:8.7.0")])
def test_a_dx_project_without_its_sdk_lines_is_refused(tmp_path, file, text):
    project = gradle_project(tmp_path)
    path = project / getattr(sdk_level, file)
    path.write_text(path.read_text().replace(text, ""))
    with pytest.raises(SystemExit):
        sdk_level.raise_sdk(project)


def test_the_activity_answers_back_through_the_dispatcher_and_keeps_clear_of_the_bars():
    """An app targeting Android 16 gets no KEYCODE_BACK, and from API 35 it is drawn edge to edge."""
    source = MAIN_ACTIVITY.read_text(encoding="utf-8")
    assert "override fun onKeyDown" not in source and "KeyEvent.KEYCODE_BACK" not in source
    assert "onBackPressedDispatcher.addCallback(this, back)" in source
    assert "setOnApplyWindowInsetsListener" in source and "WindowInsetsCompat.Type.ime()" in source


DX_STYLES = """<resources>

    <!-- Base application theme. -->
    <style name="AppTheme" parent="@style/Theme.AppCompat.Light.NoActionBar">
        <!-- Customize your theme here. -->
    </style>
</resources>
"""


def dx_resources(root: Path) -> None:
    """The launcher icon and theme files dx 0.7.10 writes into its Gradle project."""
    res = root / launcher_icon.RES
    for name in [*launcher_icon.DX_ICON, "mipmap-anydpi-v26/ic_launcher.xml", "values/colors.xml"]:
        (res / name).parent.mkdir(parents=True, exist_ok=True)
        (res / name).write_text("dx's")
    for density in launcher_icon.DENSITIES:
        (res / f"mipmap-{density}").mkdir(parents=True)
        (res / f"mipmap-{density}" / "ic_launcher.webp").write_bytes(b"dx's webp")
    (res / "values" / "styles.xml").write_text(DX_STYLES)


def test_the_activity_and_file_provider_go_in_once(tmp_path):
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)
    manifest = (project / activity.MANIFEST).read_text()
    assert manifest.count("androidx.core.content.FileProvider") == 1
    assert manifest.count("android.permission.REQUEST_INSTALL_PACKAGES") == 1  # the updater's APK hand-off
    assert manifest.index("REQUEST_INSTALL_PACKAGES") < manifest.index("<application")
    assert manifest.index("FileProvider") < manifest.index("</application>")
    assert 'android:authorities="${applicationId}.files"' in manifest
    paths = (project / activity.PATHS).read_text()
    assert '<cache-path name="shared" path="shared/" />' in paths
    assert "updates" not in paths  # an update goes to Android through a session, not the provider
    for source in activity.SOURCES:
        assert (project / activity.GENERATED).parent.joinpath(source.name).read_text() == source.read_text()


@pytest.mark.regression
def test_only_the_activity_that_runs_the_app_calls_tao_and_none_tears_it_down(tmp_path):
    """tao starts once in a process: an activity Android puts into a used one aborted the app."""
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)
    wry = (project / activity.WRY_ACTIVITY).read_text()
    assert wry.count("open val runsApp: Boolean = true") == 1
    for call in activity.TAO_CALLS:
        assert wry.count(f"        if (runsApp) {call}\n") == 1, call
    teardown = wry[wry.index("override fun onDestroy") : wry.index("override fun onLowMemory")]
    assert "super.onDestroy()" in teardown
    assert " destroy()" not in teardown and "onActivityDestroy()" not in teardown


@pytest.mark.parametrize("line", ["        create(this)\n", "        onActivityDestroy()\n"])
def test_a_changed_wry_activity_is_refused(tmp_path, line):
    project = gradle_project(tmp_path)
    path = project / activity.WRY_ACTIVITY
    path.write_text(path.read_text().replace(line, ""))
    with pytest.raises(SystemExit, match="wry changed its activity"):
        activity.install_activity(project)


@pytest.mark.regression
@pytest.mark.regression
def test_the_web_view_is_built_on_the_one_that_stays_awake(tmp_path):
    """Chromium froze a page five minutes out of sight, and an event followed live stood still with it."""
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)
    view = (project / activity.WRY_WEB_VIEW).read_text()
    assert view.count("val id: String): AwakeWebView(context) {") == 1 and "): WebView(" not in view
    source = MAIN_ACTIVITY.read_text(encoding="utf-8")
    assert "keepAwake(true)" in source and "keepAwake(false)" in source


def test_a_changed_wry_web_view_is_refused(tmp_path):
    project = gradle_project(tmp_path)
    (project / activity.WRY_WEB_VIEW).write_text("class RustWebView")
    with pytest.raises(SystemExit, match="wry changed its web view"):
        activity.install_activity(project)


def test_a_used_process_hands_over_to_an_activity_in_a_process_of_its_own(tmp_path):
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)
    manifest = (project / activity.MANIFEST).read_text()
    (reopen,) = re.findall(r"<activity [^>]*ReopenActivity[^>]*>", manifest)
    assert 'android:process=":reopen"' in reopen and 'android:exported="false"' in reopen
    main = MAIN_ACTIVITY.read_text(encoding="utf-8")
    assert "startActivity(ReopenActivity.insteadOfThisProcess(this))" in main
    # not before the activity that ran the app is destroyed: Android would end the app opened in the new process
    assert "ending.postDelayed(handOver, if (appShown) HAND_OVER_TIMEOUT_MS else 0)" in main
    destroyed = main[main.index("override fun onDestroy") : main.index("override fun onResume")]
    # ended inside the callback, Android never hears of the destroyed activity and ends the app opened again
    assert "ending.postDelayed({ Process.killProcess(Process.myPid()) }" in destroyed
    assert "getLaunchIntentForPackage(" not in (activity.HERE / "ReopenActivity.kt").read_text(encoding="utf-8")


def test_google_plays_manifest_loses_the_install_permission_and_the_next_apk_has_it_again(tmp_path):
    """The bundle is built last, in the project the next release's APKs start from."""
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    manifest = project / activity.MANIFEST
    activity.forbid_installs(manifest)
    activity.forbid_installs(manifest)
    assert "REQUEST_INSTALL_PACKAGES" not in manifest.read_text()
    assert "POST_NOTIFICATIONS" in manifest.read_text() and "FileProvider" in manifest.read_text()
    activity.install_activity(project)
    activity.allow_installs(manifest)
    assert manifest.read_text().count("android.permission.REQUEST_INSTALL_PACKAGES") == 1


def test_the_apks_and_the_bundle_carry_their_own_libraries(tmp_path, monkeypatch):
    """One dx build for each ABI and kind: an APK's knows its ABI, the bundle's that Google Play updates it."""
    monkeypatch.setattr(build, "STAGE", tmp_path / "stage")
    monkeypatch.setattr(build, "ASSETS", tmp_path / "assets")
    monkeypatch.setattr(build, "JNI_LIBS", tmp_path / "jniLibs")

    def dx(command, *, env, **_):
        abi = next(abi for abi, triple in build.TRIPLES.items() if triple == command[-1])
        (build.JNI_LIBS / abi).mkdir(parents=True, exist_ok=True)
        (build.JNI_LIBS / abi / "libmain.so").write_text(env["TIMTAPPER_RELEASE_TARGET"])

    monkeypatch.setattr(build.subprocess, "run", dx)
    monkeypatch.setattr(build.release_env, "scrub", lambda _: None)
    build.build_libraries({})
    carried = {}
    for artifact in build.ARTIFACTS:
        build.use_abis(artifact.abis, artifact.stage)
        carried[artifact.label] = {p.parent.name: p.read_text() for p in build.JNI_LIBS.rglob("libmain.so")}
    own = {abi: f"android-{abi}" for abi in build.TRIPLES}
    assert carried.pop("bundle") == dict.fromkeys(build.TRIPLES, "android-aab")
    assert carried.pop("universal") == own
    assert carried == {abi: {abi: target} for abi, target in own.items()}


@pytest.mark.parametrize(
    ("name", "encoding"),
    [
        ("AndroidManifest.xml", "utf-16-le"),
        ("AndroidManifest.xml", "utf-8"),
        ("base/manifest/AndroidManifest.xml", "utf-8"),
    ],
)
def test_a_built_files_install_permission_is_seen(tmp_path, name, encoding):
    built = tmp_path / "built"
    for permission, asks in (("REQUEST_INSTALL_PACKAGES", True), ("INTERNET", False)):
        with zipfile.ZipFile(built, "w") as archive:
            archive.writestr(name, b"\x03\x00" + f"android.permission.{permission}".encode(encoding))
        assert build.asks_to_install(built) is asks


@pytest.mark.parametrize(("label", "asks"), [("universal", False), ("bundle", True)])
def test_a_file_with_the_wrong_install_permission_is_never_signed(tmp_path, monkeypatch, label, asks):
    signed = []
    monkeypatch.setattr(build, "use_abis", lambda *_: None)
    monkeypatch.setattr(build, "set_version", lambda *_: None)
    monkeypatch.setattr(build, "gradle", lambda *_: tmp_path / "unsigned")
    monkeypatch.setattr(build, "allow_installs", lambda _: None)
    monkeypatch.setattr(build, "forbid_installs", lambda _: None)
    monkeypatch.setattr(build.release_env, "check", lambda _: None)
    monkeypatch.setattr(build, "asks_to_install", lambda _: asks)
    monkeypatch.setattr(build, "sign_apk", lambda *_: signed.append("apk"))
    monkeypatch.setattr(build, "sign_bundle", lambda *_: signed.append("bundle"))
    artifact = next(a for a in build.ARTIFACTS if a.label == label)
    with pytest.raises(SystemExit, match="permission to install apps"):
        build.make(artifact, VERSION, {}, key=None)
    assert not signed


def test_the_notification_permission_goes_in_once_even_after_the_provider(tmp_path):
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    manifest_path = project / activity.MANIFEST
    text = manifest_path.read_text().replace(activity.NOTIFICATION_PERMISSION + "\n", "")
    manifest_path.write_text(text)  # a manifest patched before the permission existed
    activity.add_notification_permission(manifest_path)
    activity.add_notification_permission(manifest_path)
    manifest = manifest_path.read_text()
    assert manifest.count("android.permission.POST_NOTIFICATIONS") == 1
    assert manifest.index("POST_NOTIFICATIONS") < manifest.index("<application")
    assert (project / activity.GENERATED).parent.joinpath("LiveNotifier.kt").exists()


def test_the_service_that_keeps_the_app_running_goes_in_once_with_its_permissions(tmp_path):
    """Android 14 and later end an app whose foreground service has no type or lacks that type's permission."""
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)
    manifest = (project / activity.MANIFEST).read_text()
    for name in ("FOREGROUND_SERVICE", "FOREGROUND_SERVICE_DATA_SYNC", "WAKE_LOCK"):
        assert manifest.count(f'"android.permission.{name}"') == 1
    assert manifest.count('android:name="dev.dioxus.main.KeepRunning"') == 1
    assert 'android:foregroundServiceType="dataSync"' in manifest
    service = (project / activity.GENERATED).with_name("KeepRunning.kt")
    assert service.exists()
    activity.clear_the_way(project)  # before the next dx build, which couldn't compile it
    activity.clear_the_way(project)
    assert not service.exists()


def test_an_update_is_installed_through_a_package_installer_session():
    """Android's API for an app updating itself, as renar-admin does; not an APK opened like a browser download."""
    activity_source = MAIN_ACTIVITY.read_text(encoding="utf-8")
    installer = (activity.HERE / "UpdateInstaller.kt").read_text(encoding="utf-8")
    assert "return UpdateInstaller(this).install(path)" in activity_source
    assert "package-archive" not in activity_source and "ACTION_VIEW" not in activity_source
    assert "setAppPackageName(activity.packageName)" in installer
    assert "session.commit(statusSender(sessionId))" in installer
    assert "STATUS_PENDING_USER_ACTION" in installer and "abandonSession(sessionId)" in installer
    # Android opens the confirmation only for an app in front: one asked for in the background waits for onResume
    assert "Lifecycle.State.RESUMED" in installer
    assert "UpdateInstaller.showWaiting(this)" in activity_source


def test_the_build_keeps_dxs_local_page_channel():
    """Dioxus sends every page update over ws://127.0.0.1, which dx's network config allows: 2.3.0's release replaced
    that config with one allowing no plain HTTP and opened on a blank window."""
    for source in (Path(build.__file__), Path(activity.__file__)):
        assert "network_security_config" not in source.read_text(encoding="utf-8"), source


def test_the_launcher_icon_replaces_dioxus_own(tmp_path):
    """dx writes Dioxus' icon on every build: timtapper's goes in instead, once, at every density."""
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)
    res = project / launcher_icon.RES
    assert not list(res.rglob("ic_launcher.png")), "a second ic_launcher beside dx's name is a duplicate resource"
    assert not any((res / name).exists() for name in launcher_icon.DX_ICON)
    for density, scale in launcher_icon.DENSITIES.items():
        with Image.open(res / f"mipmap-{density}" / "ic_launcher.webp") as legacy:
            assert legacy.size == (round(48 * scale),) * 2  # ours, not dx's
        with Image.open(res / f"mipmap-{density}" / "ic_launcher_foreground.png") as layer:
            assert layer.size == (round(108 * scale),) * 2
            assert layer.getpixel((0, 0)) == ImageColor.getrgb(app_icon.BACKGROUND)  # the frame meets the background
    adaptive = (res / "mipmap-anydpi-v26" / "ic_launcher.xml").read_text()
    assert "@mipmap/ic_launcher_foreground" in adaptive and "@color/timtapper_launcher_background" in adaptive
    assert app_icon.BACKGROUND in (res / "values" / "timtapper_launcher.xml").read_text()
    assert (res / "values" / "colors.xml").read_text() == "dx's"  # dx's other resources stay


def test_the_start_screen_is_the_default_themes_background_not_white(tmp_path):
    """dx's theme left the window white: Android 12's splash screen and the WebView before its first frame showed
    white, on a dark phone too."""
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)
    res = project / start_screen.RES
    styles = (res / "values" / "styles.xml").read_text()
    assert styles.count('<item name="android:windowBackground">@color/timtapper_window</item>') == 1
    assert 'parent="@style/Theme.AppCompat.Light.NoActionBar"' in styles  # the WebView's colour handling stays
    assert start_screen.LIGHT in (res / "values" / "timtapper_window.xml").read_text()
    assert start_screen.DARK in (res / "values-night" / "timtapper_window.xml").read_text()
    assert "setBackgroundColor(Color.TRANSPARENT)" in MAIN_ACTIVITY.read_text()


def test_the_start_screen_colours_are_the_default_themes():
    palettes = (Path(__file__).resolve().parents[2] / "crates/ui/shared/src/palettes.rs").read_text()
    gruvbox = palettes[palettes.index('key: "gruvbox"') :]
    light, dark = re.findall(r'bg: "(#[0-9a-f]{6})"', gruvbox)[:2]
    assert (light, dark) == (start_screen.LIGHT, start_screen.DARK)


def test_the_launcher_icon_survives_dx_rebuilding_its_project(tmp_path):
    """The driven build's dx assembles the Gradle project it last left: an icon of ours under another name than dx's
    stayed beside dx's freshly written one, and Gradle refused the duplicate `ic_launcher`."""
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    dx_resources_again(project)
    res = project / launcher_icon.RES
    for density in launcher_icon.DENSITIES:
        names = sorted(p.name for p in (res / f"mipmap-{density}").glob("ic_launcher.*"))
        assert names == ["ic_launcher.webp"], names


def dx_resources_again(root: Path) -> None:
    """What dx's next build writes over the project: its launcher icon files again, the rest left as they were."""
    res = root / launcher_icon.RES
    for density in launcher_icon.DENSITIES:
        (res / f"mipmap-{density}" / "ic_launcher.webp").write_bytes(b"dx's webp")


def test_a_dx_project_without_its_theme_is_refused(tmp_path):
    project = gradle_project(tmp_path)
    (project / start_screen.RES / "values" / "styles.xml").write_text("<resources />")
    with pytest.raises(SystemExit, match="dx changed its theme"):
        activity.install_activity(project)


def test_a_dx_project_without_its_launcher_icon_is_refused(tmp_path):
    project = gradle_project(tmp_path)
    (project / launcher_icon.RES / "mipmap-anydpi-v26" / "ic_launcher.xml").unlink()
    with pytest.raises(SystemExit, match="dx changed its launcher icon"):
        activity.install_activity(project)


def test_the_activity_takes_every_configuration_change_in_place(tmp_path):
    """A change the activity doesn't declare recreates it, which tao can't survive: dark mode, a SIM or network
    change, a new language or font size each aborted the app."""
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)
    manifest = (project / activity.MANIFEST).read_text()
    assert manifest.count("android:configChanges=") == 1
    declared = re.search(r'android:configChanges="([^"]*)"', manifest).group(1).split("|")
    for change in [
        "uiMode",
        "mcc",
        "mnc",
        "locale",
        "layoutDirection",
        "fontScale",
        "density",
        "orientation",
        "assetsPaths",
    ]:
        assert change in declared, change
    assert 'android:name="dev.dioxus.main.MainActivity"' in manifest and 'android:exported="true"' in manifest


def test_a_manifest_without_dioxus_activity_is_refused(tmp_path):
    project = gradle_project(tmp_path)
    (project / activity.MANIFEST).write_text(MANIFEST.replace("dev.dioxus.main.MainActivity", "other.Activity"))
    with pytest.raises(SystemExit, match="no dev.dioxus.main.MainActivity"):
        activity.install_activity(project)


def test_a_changed_dx_project_is_refused(tmp_path):
    with pytest.raises(SystemExit, match="missing"):
        activity.install_activity(tmp_path)


def test_an_apk_is_aligned_then_signed_without_a_v4_signature_file(tmp_path, monkeypatch):
    import signing  # packaging/android, on the path set above

    commands = []
    monkeypatch.setattr(signing, "build_tools", lambda: tmp_path)
    monkeypatch.setattr(signing.subprocess, "run", lambda command, **_: commands.append(command))
    unsigned = tmp_path / "app-release-unsigned.apk"
    (tmp_path / "aligned.apk").write_bytes(b"aligned")
    signing.sign_apk(unsigned, tmp_path / "out.apk", signing.UploadKey("upload.jks", "upload", "secret"))
    zipalign, apksigner = commands
    assert zipalign[0].endswith(signing.tool("zipalign", ".exe"))
    assert apksigner[0].endswith(signing.tool("apksigner", ".bat"))
    assert apksigner[apksigner.index("--v4-signing-enabled") + 1] == "false", "a .idsig file would ship"
    assert "secret" not in apksigner, "the password goes through the environment, never the command line"


def test_the_picker_refuses_a_backup_over_the_apps_size_limit() -> None:
    """The activity stops reading a picked file at the same limit the app's backup reader has."""
    rust = (activity.HERE.parents[1] / "crates/model/backup/src/event.rs").read_text(encoding="utf-8")
    kotlin = MAIN_ACTIVITY.read_text(encoding="utf-8")
    assert "pub const MAX_BYTES: usize = 50 << 20;" in rust
    assert "const val MAX_PICKED_BYTES = 50 shl 20" in kotlin
    assert 'picked.put("tooLarge", true)' in kotlin


def test_a_picked_file_is_read_off_the_ui_thread_and_answered_on_it() -> None:
    """A file near the limit is read and encoded on a worker, and the page is answered on the UI thread while
    the screen is still there; running out of memory, reading or answering, is answered and logged: an unanswered page
    left Import busy."""
    kotlin = MAIN_ACTIVITY.read_text(encoding="utf-8")
    assert "reads.execute {" in kotlin
    assert "runOnUiThread { answerPicked(script) }" in kotlin
    assert "isDestroyed" in kotlin
    assert kotlin.count("catch (e: OutOfMemoryError)") == 2
    assert "view.evaluateJavascript(failedPick(e), null)" in kotlin
    assert "reads.shutdownNow()" in kotlin
    assert "one byte past" not in kotlin, "readAtMost reads a whole chunk past the limit, not one byte"


def test_a_second_install_replaces_the_one_waiting_and_releases_its_session() -> None:
    """A session asked for while the app is away waits for it; a newer one abandons it and unregisters its receiver,
    and a commit that fails unregisters the receiver it registered."""
    installer = (activity.HERE / "UpdateInstaller.kt").read_text(encoding="utf-8")
    assert "waiting?.let { supersede(activity, it) }" in installer
    assert "unregister(activity.applicationContext, receiver)" in installer
    assert "abandon(installer, sessionId)" in installer
    assert "installer.abandonSession(" in installer.split("private fun abandon")[1]


def test_the_newest_build_tools_win_by_version_not_text(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """35.0.0 is newer than 9.0.0, though "9" sorts after "3" as text."""
    import signing

    for name in ("9.0.0", "35.0.0", "34.0.0-rc1"):
        (tmp_path / "build-tools" / name).mkdir(parents=True)
    monkeypatch.setenv("ANDROID_HOME", str(tmp_path))
    assert signing.build_tools().name == "35.0.0"


def test_signing_uses_the_plain_key_only_while_no_encrypted_one_exists(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """With no `.gpg` key the plain one is piped to the signing tool; with one, the plain one is never read."""
    calls: list[tuple[list[str], bytes | None]] = []

    def run(cmd: list[str], **kwargs: object) -> object:
        calls.append((cmd, kwargs.get("input")))  # type: ignore[arg-type]
        return type("Done", (), {"returncode": 0})()

    encrypted = tmp_path / "timtapper-release-signing.key.gpg"
    plain = tmp_path / "timtapper-release-signing.key"
    plain.write_bytes(b"secret")
    monkeypatch.setattr(release_files, "SIGNING_KEY", encrypted)
    monkeypatch.setattr(release_files, "PLAIN_SIGNING_KEY", plain)
    monkeypatch.setattr(release_files.subprocess, "run", run)
    release_files.sign([tmp_path / "a.exe"], key=encrypted)
    assert calls[0][0][-3:-1] == ["sign", "-"]
    assert calls[0][1] == b"secret"
    assert calls[1][0][-2] == "verify"
    encrypted.write_bytes(b"x")
    monkeypatch.setattr(release_files, "sign_encrypted", lambda paths, key: run(["gpg", str(key)]))
    calls.clear()
    release_files.sign([tmp_path / "a.exe"], key=encrypted)
    assert calls[0] == (["gpg", str(encrypted)], None)


@pytest.mark.regression
def test_a_bundle_gets_its_release_name_only_once_signed(monkeypatch, tmp_path):
    """jarsigner signed the release file in place: a failure left an unsigned one in dist/ under the release's name."""
    import signing

    unsigned = tmp_path / "app-release.aab"
    unsigned.write_bytes(b"bundle")
    out = tmp_path / "dist" / "timtapper-1.6.0.aab"
    out.parent.mkdir()
    key = signing.UploadKey("upload.jks", "upload", "secret")

    def jarsigner(command, **_):
        bundle = Path(command[-2])
        bundle.write_bytes(bundle.read_bytes() + b" signed")

    def refused(command, **_):
        raise subprocess.CalledProcessError(1, command)

    monkeypatch.setattr(signing.subprocess, "run", refused)
    with pytest.raises(subprocess.CalledProcessError):
        signing.sign_bundle(unsigned, out, key)
    assert not out.exists() and [f.name for f in tmp_path.glob("*.aab")] == [unsigned.name]
    monkeypatch.setattr(signing.subprocess, "run", jarsigner)
    signing.sign_bundle(unsigned, out, key)
    assert out.read_bytes() == b"bundle signed" and unsigned.read_bytes() == b"bundle"


def test_off_windows_cargo_links_with_the_ndks_own_clang(tmp_path: Path) -> None:
    folder = tmp_path / "toolchains" / "llvm" / "prebuilt" / "linux-x86_64" / "bin"
    folder.mkdir(parents=True)
    assert build.unix_linkers(tmp_path) == {
        "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER": str(folder / "aarch64-linux-android28-clang"),
        "CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER": str(folder / "armv7a-linux-androideabi28-clang"),
        "CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER": str(folder / "x86_64-linux-android28-clang"),
    }


def test_an_ndk_without_a_toolchain_is_refused(tmp_path: Path) -> None:
    with pytest.raises(SystemExit, match="no linker"):
        build.unix_linkers(tmp_path)


def test_the_unix_linkers_are_for_the_api_level_the_windows_wrappers_use() -> None:
    for wrapper in Path(build.__file__).parent.glob("link-*.cmd"):
        target = wrapper.stem.removeprefix("link-").replace("armv7-", "armv7a-")
        assert f'ndk_link.py" {target}{build.LINK_API} ' in wrapper.read_text(encoding="utf-8")


def test_an_unsigned_build_leaves_no_signature_of_an_earlier_one(tmp_path):
    rebuilt = tmp_path / "timtapper-1.0.0-x86_64.apk"
    rebuilt.write_bytes(b"new")
    old = tmp_path / f"{rebuilt.name}.minisig"
    old.write_text("the signature of the file before")
    release_files.finish([rebuilt], signed=False)
    assert not old.exists() and (tmp_path / f"{rebuilt.name}.b3").is_file()
