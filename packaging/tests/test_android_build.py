#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:30:25.587195
Revised: 2026/12/06 17:13:49.935228

packaging/android/build.py and activity.py: version codes, file names, checksums and the manifest's FileProvider,
without building anything.
"""

import re
import sys
from pathlib import Path

import blake3
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "android"))
import activity  # noqa: E402
import build  # noqa: E402
import release_files  # noqa: E402

VERSION = "1.6.0"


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
        "universal": 106000000,
        "bundle": 106000000,
    }


def test_every_code_sorts_above_the_python_releases():
    python_1_5_0_highest = 105004000  # x86_64, the highest offset
    assert min(a.version_code(VERSION) for a in build.ARTIFACTS) > python_1_5_0_highest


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


def gradle_project(root: Path) -> Path:
    (root / activity.GENERATED).parent.mkdir(parents=True)
    (root / activity.GENERATED).write_text("dx's activity")
    (root / activity.MANIFEST).write_text(MANIFEST)
    return root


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
    assert '<cache-path name="updates" path="updates/" />' in paths
    assert (project / activity.GENERATED).read_text() == activity.SOURCE.read_text()


def test_the_activity_takes_every_configuration_change_in_place(tmp_path):
    """A change the activity doesn't declare recreates it, which tao can't survive: dark mode, a SIM or network
    change, a new language or font size each aborted the app."""
    project = gradle_project(tmp_path)
    activity.install_activity(project)
    activity.install_activity(project)
    manifest = (project / activity.MANIFEST).read_text()
    assert manifest.count("android:configChanges=") == 1
    declared = re.search(r'android:configChanges="([^"]*)"', manifest).group(1).split("|")
    for change in ["uiMode", "mcc", "mnc", "locale", "layoutDirection", "fontScale", "density", "orientation"]:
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
    import signing  # noqa: PLC0415 - packaging/android, on the path set above

    commands = []
    monkeypatch.setattr(signing, "build_tools", lambda: tmp_path)
    monkeypatch.setattr(signing.subprocess, "run", lambda command, **_: commands.append(command))
    unsigned = tmp_path / "app-release-unsigned.apk"
    (tmp_path / "aligned.apk").write_bytes(b"aligned")
    signing.sign_apk(unsigned, tmp_path / "out.apk", signing.UploadKey("upload.jks", "upload", "secret"))
    zipalign, apksigner = commands
    assert zipalign[0].endswith("zipalign.exe") and apksigner[0].endswith("apksigner.bat")
    assert apksigner[apksigner.index("--v4-signing-enabled") + 1] == "false", "a .idsig file would ship"
    assert "secret" not in apksigner, "the password goes through the environment, never the command line"
