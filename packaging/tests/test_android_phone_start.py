#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 10:59:28.655204
Revised: 2026/12/24 18:20:38.704065

android_phone.Phone: a start that fails puts back what it changed on the phone, and stops only an emulator this run
booted. Adb and the emulator are faked: no device is touched and the PIN is never typed.
"""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tests" / "rendered_rust"))

import android_display
import android_phone
from android_phone import Phone, PhoneError

STAY_ON_WAS = "0"
IME_WAS = "1"
RUNNING = "emulator-5554"


class FakeEmulator:
    """The process of an emulator this run booted: running until `adb emu kill`."""

    def poll(self):
        return None

    def wait(self, timeout=None) -> int:
        return 0

    def kill(self) -> None:
        pass


class FakeAdb:
    """Answers the settings a start reads, records every call, and fails the shell call `fail_on` names."""

    def __init__(self) -> None:
        self.calls: list[tuple] = []
        self.fail_on: tuple | None = None
        self.locked = True  # unlock() raises while the phone is locked
        self.phones: list[Phone] = []  # the Phone each fake boot made

    def shell(self, phone, *args, check=True) -> str:
        self.calls.append(("shell", *args))
        if args == self.fail_on:
            raise PhoneError("adb shell failed")
        answers = {
            ("settings", "get", "global", android_phone.STAY_ON): STAY_ON_WAS,
            ("settings", "get", "secure", android_phone.SOFT_KEYBOARD_SETTING): IME_WAS,
            ("cmd", "uimode", "night"): "Night mode: no",
            ("wm", "density"): "Physical density: 420",
            ("getprop", "sys.boot_completed"): "1",
        }
        return answers.get(args, "")

    def run(self, phone, *args, **kwargs) -> str:
        self.calls.append(("run", *args))
        return ""

    def unlock(self, phone) -> None:
        if self.locked:
            raise PhoneError("the phone's user stayed locked after entering the PIN")

    def boot(self, phone, emulator, avd) -> str:
        self.phones.append(phone)
        phone.emulator = FakeEmulator()
        phone._emulator_log = phone.log_path.open("w", encoding="utf-8")
        return RUNNING


def patch_phone(monkeypatch, adb: FakeAdb, booted: bool) -> None:
    """Phone's adb and emulator calls go to `adb`; the emulator is booted by this run when `booted` says so, else one
    is already running."""
    monkeypatch.setattr(android_phone, "sdk_tool", lambda relative: Path(relative))
    monkeypatch.setattr(Phone, "shell", lambda self, *a, **k: adb.shell(self, *a, **k))
    monkeypatch.setattr(Phone, "run", lambda self, *a, **k: adb.run(self, *a, **k))
    monkeypatch.setattr(Phone, "unlock", lambda self: adb.unlock(self))
    monkeypatch.setattr(Phone, "_settled_bars", lambda self, timeout=10: (0, 0))
    if booted:
        monkeypatch.setattr(Phone, "_running_device", lambda self: None)
        monkeypatch.setattr(Phone, "_boot", lambda self, emulator, avd: adb.boot(self, emulator, avd))
    else:
        monkeypatch.setattr(Phone, "_running_device", lambda self: RUNNING)


def start_fails(tmp_path: Path) -> None:
    with pytest.raises(PhoneError, match="stayed locked"):
        Phone(tmp_path / "emulator.log")


def test_a_running_phone_gets_its_settings_back_and_is_not_stopped(monkeypatch, tmp_path):
    adb = FakeAdb()
    patch_phone(monkeypatch, adb, booted=False)

    start_fails(tmp_path)

    assert ("shell", "settings", "put", "global", android_phone.STAY_ON, STAY_ON_WAS) in adb.calls
    assert ("run", "emu", "kill") not in adb.calls
    assert not any(call[0] == "run" and call[1] == "input" for call in adb.calls)  # no PIN typed


def test_a_failure_after_the_keyboard_change_restores_both_settings(monkeypatch, tmp_path):
    adb = FakeAdb()
    adb.locked = False
    adb.fail_on = ("cmd", "uimode", "night", "no")  # after the soft keyboard setting went off
    patch_phone(monkeypatch, adb, booted=False)

    with pytest.raises(PhoneError, match="adb shell failed"):
        Phone(tmp_path / "emulator.log")

    assert ("shell", "settings", "put", "secure", android_phone.SOFT_KEYBOARD_SETTING, "0") in adb.calls
    assert ("shell", "settings", "put", "secure", android_phone.SOFT_KEYBOARD_SETTING, IME_WAS) in adb.calls
    assert ("shell", "settings", "put", "global", android_phone.STAY_ON, STAY_ON_WAS) in adb.calls


def test_an_emulator_this_run_booted_is_stopped_and_its_log_closed(monkeypatch, tmp_path):
    adb = FakeAdb()
    patch_phone(monkeypatch, adb, booted=True)

    start_fails(tmp_path)

    phone = adb.phones[0]
    assert ("run", "emu", "kill") in adb.calls
    assert phone.emulator is None
    assert phone._emulator_log.closed


# `dumpsys window` at 945 px wide, as the emulator gave it on 2026-12-21: one window still holds the 1080 px bars
RESIZED_DUMP = """
      InsetsSource id=1 type=statusBars frame=[0,0][1080,136] visible=true
      InsetsSource id=2 type=navigationBars frame=[0,2337][1080,2400] visible=true
      InsetsSource id=3 type=statusBars frame=[0,0][945,119] visible=true
      InsetsSource id=4 type=navigationBars frame=[0,2337][945,2400] visible=true
"""


def test_the_bars_are_read_at_the_displays_width_whatever_the_order():
    assert android_display.bars_at(RESIZED_DUMP, 945) == (119, 63)
    assert android_display.bars_at(RESIZED_DUMP, 1080) == (136, 63)
    reordered = "\n".join(reversed(RESIZED_DUMP.splitlines()))
    assert android_display.bars_at(reordered, 945) == (119, 63)


def test_a_dump_without_bars_at_the_width_is_an_error():
    with pytest.raises(PhoneError, match="no bar 720 px wide"):
        android_display.bars_at(RESIZED_DUMP, 720)


def settling_dump(status_bottom: int, cutout: int | None) -> str:
    """`dumpsys window displays` at 945 px wide: the status bar frame (it lags) and the cutout inset (it does not)."""
    inset = "" if cutout is None else f"mDisplayCutout=DisplayCutout{{insets=Rect(0, {cutout} - 0, 0) waterfall=x}}\n"
    return (
        inset
        + f"""
      InsetsSource id=3 type=statusBars frame=[0,0][945,{status_bottom}] visible=true
      InsetsSource id=4 type=navigationBars frame=[0,2329][945,2392] visible=true
"""
    )


def settle_on(monkeypatch, dumps: list[str], timeout: float = 60) -> tuple[int, int]:
    """Phone._settled_bars reading `dumps` one by one (the poll's sleep is skipped, the readings are what is tested)."""
    monkeypatch.setattr(android_phone.time, "sleep", lambda seconds: None)
    readings = iter(dumps)
    monkeypatch.setattr(Phone, "display_dump", lambda self: next(readings))
    monkeypatch.setattr(Phone, "display_width", lambda self: 945)
    return Phone._settled_bars(Phone.__new__(Phone), timeout=timeout)


def test_the_bars_settle_once_the_status_bar_has_reached_the_cutout(monkeypatch):
    """The cutout's inset changes at once after a resize, the status bar's frame about a second later (on the emulator,
    up to six seconds): two readings that agreed on the old height settled on it, 17 px off."""
    stale = settling_dump(status_bottom=136, cutout=119)
    assert settle_on(monkeypatch, [stale, stale, stale, settling_dump(119, 119)]) == (119, 63)


def test_a_display_without_a_cutout_settles_when_its_bars_read_the_same_twice(monkeypatch):
    still = settling_dump(status_bottom=100, cutout=None)
    assert settle_on(monkeypatch, [settling_dump(90, None), still, still]) == (100, 63)


def test_bars_that_never_settle_are_an_error(monkeypatch):
    stale = settling_dump(status_bottom=136, cutout=119)
    with pytest.raises(PhoneError, match="never settled"):
        settle_on(monkeypatch, [stale], timeout=0)


@pytest.mark.parametrize(("serial", "refused"), [("abc123", True), ("emulator-5554", False)])
def test_a_test_of_the_real_package_refuses_a_real_phone_and_puts_it_back(monkeypatch, tmp_path, serial, refused):
    adb = FakeAdb()
    adb.locked = False
    patch_phone(monkeypatch, adb, booted=False)
    monkeypatch.setattr(Phone, "_running_device", lambda self: serial)
    phone = Phone(tmp_path / "emulator.log")
    if refused:
        with pytest.raises(PhoneError, match="real phone"):
            phone.require_emulator()
    else:
        phone.require_emulator()
    put_back = ("shell", "settings", "put", "global", android_phone.STAY_ON, STAY_ON_WAS) in adb.calls
    assert put_back == refused
    assert not any("uninstall" in call for call in adb.calls)
