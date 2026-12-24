#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 19:35:47.802714
Revised: 2026/12/24 18:20:39.023938

The first-frame check's decision (`packaging/android/first_frame.py`): a drawn page passes, a window's plain
background fails, on synthetic screens (the emulator itself is the Android CI job's, not this test's).
"""

import sys
from pathlib import Path

import pytest
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "android"))
import first_frame

NORD_DARK = (0x2E, 0x34, 0x40)
SIZE = (360, 640)


PHONE = "abc123\tdevice"
EMULATOR = "emulator-5554\tdevice"


@pytest.mark.parametrize(
    ("devices", "wanted"),
    [([PHONE], None), ([PHONE], "abc123"), ([PHONE, EMULATOR], "abc123"), ([], None), ([EMULATOR], "emulator-5556")],
)
def test_nothing_but_a_running_emulator_is_ever_used(devices, wanted):
    """The check installs over the real app's package: a plugged-in phone would have its own app replaced."""
    with pytest.raises(SystemExit, match="emulator"):
        first_frame.emulator_of("\n".join(["List of devices attached", *devices, ""]), wanted)


@pytest.mark.parametrize("wanted", [None, "emulator-5554"])
def test_the_emulator_is_picked_beside_a_phone(wanted):
    listed = "\n".join(["List of devices attached", PHONE, EMULATOR, ""])
    assert first_frame.emulator_of(listed, wanted) == "emulator-5554"


def test_a_plain_background_is_not_a_drawn_screen():
    assert not first_frame.is_drawn(Image.new("RGB", SIZE, NORD_DARK))


def test_a_blank_white_window_is_not_a_drawn_screen():
    assert not first_frame.is_drawn(Image.new("RGB", SIZE, (255, 255, 255)))


def test_a_page_with_a_card_is_a_drawn_screen():
    screen = Image.new("RGB", SIZE, NORD_DARK)
    ImageDraw.Draw(screen).rectangle([40, 120, 320, 480], fill=(0xD8, 0xDE, 0xE9))
    assert first_frame.is_drawn(screen)


def test_a_few_stray_pixels_are_not_a_drawn_screen():
    screen = Image.new("RGB", SIZE, NORD_DARK)
    ImageDraw.Draw(screen).rectangle([0, 0, 9, 9], fill=(255, 255, 255))  # 100 of 230 400 pixels: under 2 %
    assert not first_frame.is_drawn(screen)


def test_a_colour_close_to_the_background_is_still_background():
    screen = Image.new("RGB", SIZE, NORD_DARK)
    near = tuple(c + 4 for c in NORD_DARK)  # within SAME_COLOUR: a gradient's step, not a page
    ImageDraw.Draw(screen).rectangle([0, 0, 359, 319], fill=near)
    assert not first_frame.is_drawn(screen)


def _phone(monkeypatch, *, ready_at: float, shows):
    """A phone and its clock in place of adb and time: the app logs that it is ready at `ready_at` seconds, and
    `shows(seconds)` is its screen."""
    now = [0.0]

    def adb(*args: str, binary: bool = False) -> str:
        return f"I RustStdoutStderr: {first_frame.READY}" if args[0] == "logcat" and now[0] >= ready_at else ""

    monkeypatch.setattr(first_frame, "adb", adb)
    monkeypatch.setattr(first_frame.time, "monotonic", lambda: now[0])
    monkeypatch.setattr(first_frame.time, "sleep", lambda seconds: now.__setitem__(0, now[0] + seconds))
    monkeypatch.setattr(first_frame, "screen", lambda: shows(now[0]))
    monkeypatch.setattr(first_frame, "focused_on_app", lambda: True)


def _drawn() -> Image.Image:
    picture = Image.new("RGB", SIZE, NORD_DARK)
    ImageDraw.Draw(picture).rectangle([40, 120, 320, 480], fill=(0xD8, 0xDE, 0xE9))
    return picture


def test_an_app_that_stays_blank_after_its_start_screen_fails(monkeypatch):
    blank = Image.new("RGB", SIZE, NORD_DARK)
    _phone(monkeypatch, ready_at=2, shows=lambda seconds: _drawn() if seconds < 4 else blank)
    assert not first_frame.first_screen_drawn()


def test_an_app_drawn_once_it_is_ready_passes(monkeypatch):
    _phone(monkeypatch, ready_at=20, shows=lambda _: _drawn())
    assert first_frame.first_screen_drawn()


def test_an_app_that_never_gets_ready_fails(monkeypatch):
    _phone(monkeypatch, ready_at=10_000, shows=lambda _: _drawn())
    assert not first_frame.first_screen_drawn()
