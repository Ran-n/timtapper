#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 23:53:18.605889
Revised: 2026/12/14 18:34:16.613146

Put timtapper's own Android parts into the Gradle project dx generated, before Gradle builds it (dx 0.7.10 writes
its own project on every build):

- MainActivity.kt, which answers the back button and shares files, and UpdateInstaller.kt beside it, which installs a
  verified update through a PackageInstaller session (the in-app updater), with the permission that needs;
- the FileProvider shares go through (authority `<package>.files`, the app's cache folder's `shared/`), added to the
  manifest with its paths file, so a shared card never lands in the gallery;
- the launcher icon (launcher_icon.py) and the start screen's colour (start_screen.py);
- the API level it targets, and a Gradle plugin that builds for it (sdk_level.py).

Used by packaging/android/build.py (the release artifacts) and tests/rendered_rust/build_driven.py (the driven one).
A release also gets `release_network`: dx's template lets the app speak plain HTTP to 127.0.0.1 (its developer
server's), which a release never needs; the driven build keeps it for the update tests' local server.
"""

import re
import shutil
from pathlib import Path

from launcher_icon import install_icon
from sdk_level import raise_sdk
from start_screen import install_start_screen

HERE = Path(__file__).resolve().parent
SOURCES = (HERE / "MainActivity.kt", HERE / "UpdateInstaller.kt")
MAIN = Path("app") / "src" / "main"
GENERATED = MAIN / "kotlin" / "dev" / "dioxus" / "main" / "MainActivity.kt"
NETWORK = MAIN / "res" / "xml" / "network_security_config.xml"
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

# a release talks to nothing in plain HTTP (dx's template allows it to 127.0.0.1, for its developer server)
RELEASE_NETWORK = """<?xml version="1.0" encoding="utf-8"?>
<network-security-config>
    <base-config cleartextTrafficPermitted="false" />
</network-security-config>
"""

PERMISSION = '    <uses-permission android:name="android.permission.REQUEST_INSTALL_PACKAGES" />\n'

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
# follows them by itself.
CONFIG_CHANGES = (
    "mcc|mnc|locale|touchscreen|keyboard|keyboardHidden|navigation|screenLayout|fontScale|uiMode|orientation"
    "|density|screenSize|smallestScreenSize|layoutDirection|colorMode|fontWeightAdjustment|grammaticalGender"
)


def install_activity(gradle_project: Path) -> None:
    """Replaces dx's MainActivity.kt in `gradle_project` with timtapper's, makes the activity take every configuration
    change in place, adds the share FileProvider, puts in the launcher icon and the start screen's colour, and raises
    the API level."""
    target = gradle_project / GENERATED
    manifest = gradle_project / MANIFEST
    for needed in (target, manifest):
        if not needed.exists():
            raise SystemExit(f"{needed} is missing: dx changed its Gradle project")
    for source in SOURCES:
        shutil.copyfile(source, target.parent / source.name)
    take_config_changes(manifest)
    add_provider(manifest)
    paths = gradle_project / PATHS
    paths.parent.mkdir(parents=True, exist_ok=True)
    paths.write_text(PATHS_XML, encoding="utf-8")
    install_icon(gradle_project)
    install_start_screen(gradle_project)
    raise_sdk(gradle_project)


def take_config_changes(manifest: Path) -> None:
    """The activity's `android:configChanges` set to [`CONFIG_CHANGES`], whatever dx wrote."""
    text = manifest.read_text(encoding="utf-8")
    activity = re.search(r'<activity\b[^>]*android:name="dev\.dioxus\.main\.MainActivity"[^>]*>', text, re.DOTALL)
    if activity is None:
        raise SystemExit(f"{manifest}: no dev.dioxus.main.MainActivity, dx changed its manifest")
    tag = re.sub(r'\s*android:configChanges="[^"]*"', "", activity.group())
    tag = tag.replace("<activity", f'<activity android:configChanges="{CONFIG_CHANGES}"', 1)
    manifest.write_text(text[: activity.start()] + tag + text[activity.end() :], encoding="utf-8")


def add_provider(manifest: Path) -> None:
    """The install permission and the FileProvider in `manifest`, once (dx rewrites the manifest only when its
    settings change)."""
    text = manifest.read_text(encoding="utf-8")
    if "androidx.core.content.FileProvider" in text:
        return
    if text.count("<application") != 1:
        raise SystemExit(f"{manifest}: expected one <application>, dx changed its manifest")
    text = text.replace("<application", PERMISSION + "\n    <application")
    if text.count("</application>") != 1:
        raise SystemExit(f"{manifest}: expected one </application>, dx changed its manifest")
    manifest.write_text(text.replace("</application>", PROVIDER.lstrip("\n") + "</application>"), encoding="utf-8")


def release_network(gradle_project: Path) -> None:
    """A release's network config in `gradle_project`: no plain HTTP anywhere, in place of dx's, which allows it to
    127.0.0.1."""
    network = gradle_project / NETWORK
    if not network.exists():
        raise SystemExit(f"{network} is missing: dx changed its Gradle project")
    network.write_text(RELEASE_NETWORK, encoding="utf-8")
