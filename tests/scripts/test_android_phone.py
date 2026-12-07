#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 19:34:49.935648
Revised: 2026/12/06 19:34:49.935648

scripts/android_phone.py without a phone: clearing another app's error dialog, which took the back key and the
touches meant for the app under test on a freshly booted emulator.
"""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))

from android_phone import Phone, PhoneError  # noqa: E402

LAUNCHER = "com.google.android.apps.nexuslauncher"


class FakeAdb(Phone):
    """A Phone whose adb answers `focus` for the focused window and records every other call."""

    def __init__(self, focus: str) -> None:  # pylint: disable=super-init-not-called
        self.focus = focus
        self.calls: list[tuple[str, ...]] = []

    def run(self, *args: str, binary: bool = False, check: bool = True, timeout: float = 120):
        if args == ("shell", "dumpsys window | grep mCurrentFocus"):
            return f"  mCurrentFocus={self.focus}\n"
        self.calls.append(args)
        return ""


def test_another_apps_not_responding_dialog_is_closed():
    phone = FakeAdb(f"Window{{b0d75b4 u0 Application Not Responding: {LAUNCHER}}}")
    phone.clear_way()
    assert phone.calls == [("shell", "am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS")]


def test_another_apps_crash_dialog_is_closed():
    phone = FakeAdb(f"Window{{1 u0 Application Error: {LAUNCHER}}}")
    phone.clear_way()
    assert len(phone.calls) == 1


@pytest.mark.parametrize("package", ["com.breren.timtapper", "com.breren.timtapper.driven"])
def test_the_app_under_tests_own_error_is_a_failure(package):
    phone = FakeAdb(f"Window{{1 u0 Application Not Responding: {package}}}")
    with pytest.raises(PhoneError, match=f"{package}: Application Not Responding"):
        phone.clear_way()
    assert phone.calls == []


@pytest.mark.parametrize(
    "focus",
    [
        "Window{32c9469 u0 com.breren.timtapper.driven/dev.dioxus.main.MainActivity}",
        "Window{1 u0 android/com.android.internal.app.ChooserActivity}",  # a share sheet the test means to close
        "null",
    ],
)
def test_anything_else_is_left_alone(focus):
    phone = FakeAdb(focus)
    phone.clear_way()
    assert phone.calls == []


def test_keys_and_touches_clear_the_way_first():
    phone = FakeAdb(f"Window{{1 u0 Application Not Responding: {LAUNCHER}}}")
    phone.insets = (0, 0)
    phone.keys("back")
    phone.tap(1, 2)
    phone.combination("ctrl", "a")
    broadcasts = [c for c in phone.calls if "CLOSE_SYSTEM_DIALOGS" in c[-1]]
    assert len(broadcasts) == 3
    assert phone.calls[1] == ("shell", "input keyevent 4")
