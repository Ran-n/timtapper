#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/14 02:11:37.839571
Revised: 2026/12/15 16:15:55.343390

packaging/android/webview_floor.py and the workspace's .browserslistrc: a built APK's stylesheets keep to what
Android 11's stock WebView (Chrome 83) knows, without building anything.
"""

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


def test_the_build_checks_every_package_and_empties_the_old_assets_first():
    source = Path(build.__file__).read_text(encoding="utf-8")
    assert "webview_floor.check(unsigned)" in source
    assert "shutil.rmtree(ASSETS, ignore_errors=True)" in source
    assert build.ASSETS == build.GRADLE_PROJECT / "app" / "src" / "main" / "assets"
