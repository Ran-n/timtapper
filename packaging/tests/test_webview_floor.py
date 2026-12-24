#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/14 02:11:37.839571
Revised: 2026/12/24 10:49:10.508846

packaging/android/webview_floor.py and the workspace's .browserslistrc: a built APK's stylesheets keep to what
Android 11's stock WebView (Chrome 83) knows, without building anything.
"""

import subprocess
import sys
import zipfile
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "android"))
import build
import webview_floor

ROOT = Path(__file__).resolve().parents[2]


def package(tmp_path: Path, css: str) -> Path:
    """An APK stand-in holding one stylesheet, `css`, where dx puts it."""
    apk = tmp_path / "app.apk"
    with zipfile.ZipFile(apk, "w") as archive:
        archive.writestr("assets/shared-dxh1.css", css)
        archive.writestr("assets/logo.svg", "<svg/>")
    return apk


def test_stylesheets_chrome_83_reads_pass(tmp_path):
    webview_floor.check(package(tmp_path, ".scrim{position:fixed;top:0;right:0;bottom:0;left:0;display:flex;gap:8px}"))


@pytest.mark.parametrize(
    "css",
    [
        ".scrim{position:fixed;inset:0}",
        ".sheet{height:92dvh}",
        "a:is(.b,.c){color:red}",
        "input{accent-color:#458588}",
    ],
)
def test_a_stylesheet_using_anything_newer_stops_the_build(tmp_path, css):
    with pytest.raises(SystemExit, match="newer than Chrome 83"):
        webview_floor.check(package(tmp_path, css))


def test_a_feature_named_only_in_a_comment_passes(tmp_path):
    webview_floor.check(package(tmp_path, "/* not inset: Chrome 87 */.scrim{top:0}"))


def test_the_minifier_targets_android_11s_webview():
    targets = [line.split("#")[0].strip() for line in (ROOT / ".browserslistrc").read_text().splitlines()]
    assert "chrome >= 83" in targets
    assert "android >= 83" in targets


def test_the_build_checks_each_package_before_it_is_signed(tmp_path, monkeypatch):
    """Behaviour, not text: a comment that names the check doesn't make the build run it."""
    unsigned = tmp_path / "app.apk"
    events: list[tuple] = []
    monkeypatch.setattr(build, "use_abis", lambda abis, folder: None)
    monkeypatch.setattr(build, "allow_installs", lambda manifest: None)
    monkeypatch.setattr(build, "asks_to_install", lambda path: True)  # as an APK does
    monkeypatch.setattr(build, "set_version", lambda code, version: None)
    monkeypatch.setattr(build, "gradle", lambda task, env: unsigned)
    monkeypatch.setattr(build.release_env, "check", lambda path: events.append(("release_env", path)))
    monkeypatch.setattr(build.webview_floor, "check", lambda path: events.append(("floor", path)))
    monkeypatch.setattr(build, "sign_apk", lambda source, out, key: events.append(("sign", source)))

    build.make(build.ARTIFACTS[0], "1.6.0", {}, key=None)

    assert events == [("release_env", unsigned), ("floor", unsigned), ("sign", unsigned)]


def test_a_stylesheet_that_fails_the_check_is_never_signed(tmp_path, monkeypatch):
    signed: list[Path] = []
    monkeypatch.setattr(build, "use_abis", lambda abis, folder: None)
    monkeypatch.setattr(build, "allow_installs", lambda manifest: None)
    monkeypatch.setattr(build, "asks_to_install", lambda path: True)  # as an APK does
    monkeypatch.setattr(build, "set_version", lambda code, version: None)
    monkeypatch.setattr(build, "gradle", lambda task, env: tmp_path / "app.apk")
    monkeypatch.setattr(build.release_env, "check", lambda path: None)

    def too_new(path):
        raise SystemExit("newer than Chrome 83")

    monkeypatch.setattr(build.webview_floor, "check", too_new)
    monkeypatch.setattr(build, "sign_apk", lambda source, out, key: signed.append(source))

    with pytest.raises(SystemExit, match="newer than Chrome 83"):
        build.make(build.ARTIFACTS[0], "1.6.0", {}, key=None)
    assert signed == []


def test_the_old_assets_are_gone_before_the_first_library_build(tmp_path, monkeypatch):
    """dx adds each build's files beside the last one's, so the project's assets are emptied before the first dx."""
    assets = tmp_path / "assets"
    assets.mkdir()
    (assets / "old-dxh1.css").write_text("body{}", encoding="utf-8")
    seen_by_dx: list[bool] = []

    def dx(command, **kwargs):
        if command[0] == "dx":
            seen_by_dx.append((assets / "old-dxh1.css").exists())
        return subprocess.CompletedProcess(command, 0)

    monkeypatch.setattr(build, "ASSETS", assets)
    monkeypatch.setattr(build, "STAGE", tmp_path / "stage")
    monkeypatch.setattr(build, "stage", lambda abi, folder: None)  # the library copy is not under test here
    monkeypatch.setattr(build.subprocess, "run", dx)

    build.build_libraries({})

    assert seen_by_dx == [False] * 6  # each ABI, for the APKs and for the Google Play bundle
