#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:31:47.093831
Revised: 2026/12/10 21:15:20.960145

The Rust release APK installed over the Python app on an Android emulator, as a person's phone updates: the Python
1.5.0 APK makes an event, the Rust APK goes over it (same package, same key, higher version code), and the event is
still listed; then Share opens Android's share sheet through the FileProvider.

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
    try:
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


def test_the_rust_apk_installs_over_the_python_app_and_keeps_its_events(phone):
    make_python_event(phone)
    phone.run("install", "-r", str(rust_apk()))  # an update: Android refuses another key or a lower code
    phone.shell("am", "start", "-W", "-n", f"{PACKAGE}/dev.dioxus.main.MainActivity")
    assert phone.wait_on_screen("#1", timeout=TIMEOUT), "the Python app's event is not listed"
    phone.tap_on_screen("#1")
    phone.tap_on_screen("Share result")
    top = wait_for(lambda: any(s in phone.top_activity() for s in SHARE_SHEETS), "no share sheet came up", 20)
    assert top
    phone.keys("back")
