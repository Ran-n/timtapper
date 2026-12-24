#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:31:47.093831
Revised: 2026/12/24 18:20:38.838721

The Rust release APK installed over the Python app on an Android emulator, as a person's phone updates: the Python
1.5.0 APK makes an event and is set to Nord, Dark and Español through its own Settings (touched through Flutter's
accessibility tree), the Rust APK goes over it (same package, same key, higher version code), and opens in Spanish,
on Nord's dark background, with the event listed; then Share opens Android's share sheet through the FileProvider.

Marker `rust_android` (never in a default run). Needs the Rust x86_64 APK from packaging/android/build.py
(TIMTAPPER_RUST_APK, default dist/timtapper-<workspace version>-x86_64.apk) and the Python 1.5.0 x86_64 APK
(TIMTAPPER_PYTHON_APK, default the main checkout's dist/timtapper-1.5.0-x86_64.apk). The emulator is
tests/rendered_rust/android_phone.py's (TIMTAPPER_AVD names the AVD).
"""

import os
import sys
import time
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests" / "rendered_rust"))
sys.path.insert(0, str(ROOT / "packaging" / "android"))

pytestmark = pytest.mark.rust_android

PACKAGE = "com.breren.timtapper"
PYTHON_APK = Path(
    os.environ.get("TIMTAPPER_PYTHON_APK") or ROOT.parent / "timtapper" / "dist" / "timtapper-1.5.0-x86_64.apk"
)
SHARE_SHEETS = ("ChooserActivity", "ResolverActivity")
NORD_DARK = (0x2E, 0x34, 0x40)  # Nord's dark background (crates/ui/shared/src/palettes.rs)
TIMEOUT = 60


def rust_apk() -> Path:
    """TIMTAPPER_RUST_APK, else the workspace version's (a release must be above 1.5.0, so a test build is often
    made as e.g. `build.py 1.5.1`)."""
    from build import workspace_version

    default = ROOT / "dist" / f"timtapper-{workspace_version()}-x86_64.apk"
    return Path(os.environ.get("TIMTAPPER_RUST_APK") or default)


def wait_for(check, what: str, timeout: float = TIMEOUT):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        found = check()
        if found:
            return found
        time.sleep(0.5)
    raise AssertionError(f"{what} within {timeout}s")


@pytest.fixture
def phone(tmp_path):
    for apk in (PYTHON_APK, rust_apk()):
        assert apk.is_file(), f"{apk} is missing (see this module's docstring)"
    from android_phone import Phone

    device = Phone(tmp_path / "emulator.log")
    device.require_emulator()  # it uninstalls the real app's package
    try:
        device.go_offline()  # the Python app checks optcgapi.com for new leaders at start; nothing leaves the machine
        device.uninstall(PACKAGE)  # a clean phone: the Python app's first install
        yield device
    finally:
        device.stop(PACKAGE)
        device.uninstall(PACKAGE)
        device.close()


def python_logs(phone) -> str:
    return phone.run("logcat", "-d", "-s", "flet.python:*")


def make_python_event(phone) -> None:
    """The Python app started on a fresh install, and one event made with its "New event" button."""
    phone.install(PYTHON_APK)
    phone.run("logcat", "-c")
    phone.launch(PACKAGE)
    wait_for(lambda: "timtapper.main: started" in python_logs(phone), "the Python app never started")
    time.sleep(1.5)  # its first frame
    shot = phone.screenshot()
    width, height = shot.width / phone.scale, shot.height / phone.scale
    phone.tap((width - 80) * phone.scale, (height - 124) * phone.scale)  # the floating "New event" button
    wait_for(lambda: "event 1 created" in python_logs(phone), "the Python app made no event", 20)
    phone.stop(PACKAGE)


def set_python_settings(phone) -> None:
    """The Python app's Settings: the Nord theme, Dark, and Español from the language menu, each saved as touched."""
    phone.launch(PACKAGE)
    phone.tap_on_screen("Settings", timeout=TIMEOUT)  # the tab, labelled "Settings, Tab 3 of 3"
    phone.tap_on_screen("Nord", exact=True)
    phone.tap_on_screen("Dark", exact=True)
    phone.tap_on_screen("English")  # the language menu, showing the language in use
    phone.tap_on_screen("Español", exact=True)
    assert phone.wait_on_screen("Ajustes"), "the Python app didn't switch to Spanish"
    phone.stop(PACKAGE)


def background(phone) -> tuple[int, int, int]:
    """The colour at the screen's right edge, halfway down: the page, beside any tile."""
    shot = phone.screenshot().convert("RGB")
    return shot.getpixel((shot.width - 3, shot.height // 2))


def test_the_rust_apk_installs_over_the_python_app_and_keeps_its_events_and_settings(phone):
    make_python_event(phone)
    set_python_settings(phone)
    phone.run("install", "-r", str(rust_apk()))  # an update: Android refuses another key or a lower code
    phone.shell("am", "start", "-W", "-n", f"{PACKAGE}/dev.dioxus.main.MainActivity")
    assert phone.wait_on_screen("#1", timeout=TIMEOUT), "the Python app's event is not listed"
    assert phone.wait_on_screen("Ajustes", exact=True), "the Rust app isn't in Spanish"
    phone.wait_still()
    assert background(phone) == NORD_DARK, "the Rust app isn't on Nord's dark background"
    phone.tap_on_screen("#1")
    phone.tap_on_screen("Compartir resultado")
    top = wait_for(lambda: any(s in phone.top_activity() for s in SHARE_SHEETS), "no share sheet came up", 20)
    assert top
    phone.keys("back")
