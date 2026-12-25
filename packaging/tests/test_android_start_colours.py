#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/25 03:53:24.707659
Revised: 2026/12/25 11:27:55.350520

What a cold start of the release APK shows, frame by frame, on a phone in light and in dark mode (marker
`rust_android`): from Android's start screen to the first page, the page area and both system bars stay in the start
screen's colour for the phone's mode. A dark start once flashed the light theme for a frame, with a grey and a black
bar before it; the pictures of a settled screen can't show either. Start-up times: test_start_time.py.

Build the release files first (packaging/android/build.py).
"""

import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pytest
from PIL import Image

from test_start_time import ACTIVITY, PACKAGE, release_file

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "tests" / "rendered_rust"), str(ROOT / "packaging" / "android")]
from start_screen import DARK, LIGHT  # noqa: E402  (packaging/android, on the path just above)

SIZE = (270, 600)
RECORD_SECONDS = 12
# the recorder's own rounding of a colour, per channel
SAME_COLOUR = 14
# the strips judged, as shares of the height: inside the status bar, the page's middle, inside the navigation bar
STRIPS = {"status bar": (0.004, 0.024), "page": (0.25, 0.75), "navigation bar": (0.984, 0.998)}


def colour_of(hex_colour: str) -> tuple[int, int, int]:
    return tuple(bytes.fromhex(hex_colour.removeprefix("#")))


def close(one: tuple[int, int, int], other: tuple[int, int, int]) -> bool:
    return max(abs(a - b) for a, b in zip(one, other, strict=True)) <= SAME_COLOUR


def strip_colours(frame: Image.Image) -> dict[str, tuple[int, int, int]]:
    """The commonest colour of each strip."""
    strips = {
        name: frame.crop((0, round(frame.height * top), frame.width, round(frame.height * bottom)))
        for name, (top, bottom) in STRIPS.items()
    }
    return {name: max(strip.getcolors(strip.width * strip.height))[1] for name, strip in strips.items()}


def wrong_frames(frames: list[Image.Image], wanted: tuple[int, int, int]) -> list[str]:
    """Every strip in another colour, from the first frame whose three strips have `wanted`: the start screen."""
    seen = [strip_colours(frame) for frame in frames]
    started = next((i for i, strips in enumerate(seen) if all(close(c, wanted) for c in strips.values())), None)
    assert started is not None, f"the start screen never showed in {wanted}: {seen}"
    return [
        f"frame {i} of {len(seen)}: the {name} is {colour}"
        for i, strips in enumerate(seen[started:], started)
        for name, colour in strips.items()
        if not close(colour, wanted)
    ]


def test_a_flash_or_an_unpainted_bar_is_found():
    wanted = colour_of(DARK)
    home, good = Image.new("RGB", SIZE, "#3060a0"), Image.new("RGB", SIZE, DARK)
    flash, bar = good.copy(), good.copy()
    flash.paste(LIGHT, (0, 30, 270, 580))
    bar.paste("#757575", (0, 0, 270, 30))
    assert wrong_frames([home, good, good], wanted) == []
    assert wrong_frames([home, good, bar, flash, good], wanted) == [
        "frame 2 of 5: the status bar is (117, 117, 117)",
        "frame 3 of 5: the page is (251, 241, 199)",
    ]


def recorded_start(phone) -> list[Image.Image]:
    """The frames of a first launch, as from the app's icon."""
    phone.shell("pm", "clear", PACKAGE)
    phone.shell("input", "keyevent", "KEYCODE_HOME")
    time.sleep(2)
    size = "x".join(map(str, SIZE))
    record = ("screenrecord", "--output-format=raw-frames", f"--size={size}", "-")
    recorder = subprocess.Popen(["adb", "-s", phone.serial, "exec-out", *record], stdout=subprocess.PIPE)
    with ThreadPoolExecutor(max_workers=1) as pool:
        received = pool.submit(recorder.stdout.read)
        try:
            time.sleep(1.5)
            launcher = ("-a", "android.intent.action.MAIN", "-c", "android.intent.category.LAUNCHER")
            phone.shell("am", "start", *launcher, "-n", ACTIVITY)
            time.sleep(RECORD_SECONDS)
            # stopped from here: with raw frames its own time limit is only looked at when the screen changes
            phone.shell("pkill", "-KILL", "-x", "screenrecord", check=False)
            raw = received.result(timeout=30)
        finally:
            recorder.kill()  # which also ends the read, so the pool can close
            recorder.wait()
    length = SIZE[0] * SIZE[1] * 3
    whole = len(raw) // length * length  # the last one may be cut off
    assert whole, f"the recorder sent {len(raw)} bytes: not one {size} frame"
    return [Image.frombytes("RGB", SIZE, raw[at : at + length]) for at in range(0, whole, length)]


@pytest.mark.rust_android
def test_every_frame_of_a_start_has_the_phones_brightness(tmp_path):
    from android_phone import Phone

    phone = Phone(tmp_path / "emulator.log")
    phone.require_emulator()  # it uninstalls the real app's package
    try:
        phone.go_offline()
        phone.uninstall(PACKAGE)
        phone.install(release_file("x86_64.apk"))
        for night, colour in (("yes", DARK), ("no", LIGHT)):
            phone.shell("cmd", "uimode", "night", night)
            wrong = wrong_frames(recorded_start(phone), colour_of(colour))
            assert not wrong, f"night mode {night}: {wrong}"
    finally:
        phone.shell("cmd", "uimode", "night", "no")
        phone.stop(PACKAGE)
        phone.uninstall(PACKAGE)
        phone.close()
