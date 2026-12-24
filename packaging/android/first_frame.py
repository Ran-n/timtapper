#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 19:35:43.672646
Revised: 2026/12/24 18:20:37.503595

The emulator check of the Android CI job (`bash packaging/ci.sh android-check`, run inside
reactivecircus/android-emulator-runner): installs the release APK on the running emulator, starts the app and checks
that its first screen is drawn. A screen that is only the window's background (a WebView that never painted, a crash
before the first frame) fails. It installs the real app's package, so it runs on an emulator only (`ANDROID_SERIAL`,
else the one running), never on a phone. Usage: python packaging/android/first_frame.py <apk>
"""

import functools
import io
import logging
import os
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image

PACKAGE = "com.breren.timtapper"
# the share of screen pixels that must differ from the screen's commonest colour: a page's text, a logo or a card
# clears it, a blank or single-coloured window never does
DRAWN_SHARE = 0.02
# a colour within this much (per channel) of the commonest one counts as the background
SAME_COLOUR = 12
FIRST_FRAME_TIMEOUT = 90
POLL = 3
# the app's own log line once its first screen is built, and the seconds after it in which Android's start screen, a
# drawn picture itself, gives way to the app: judged sooner, an app that stays blank passed by its start screen
READY = "timtapper.app: ready"
START_SCREEN_GONE = 5
_log = logging.getLogger("packaging.android.first_frame")


def is_drawn(screen: Image.Image) -> bool:
    """Whether `screen` shows more than a plain background: at least `DRAWN_SHARE` of its pixels differ from the
    commonest colour by more than `SAME_COLOUR` on some channel."""
    histogram = screen.convert("RGB").getcolors(maxcolors=screen.width * screen.height)
    if not histogram:
        return False
    total = sum(count for count, _ in histogram)
    background = max(histogram)[1]
    differing = sum(
        count
        for count, colour in histogram
        if max(abs(a - b) for a, b in zip(colour, background, strict=True)) > SAME_COLOUR
    )
    return differing / total >= DRAWN_SHARE


def emulator_of(devices: str, wanted: str | None) -> str:
    """The serial of the emulator to check, from `adb devices`' output: `wanted` (ANDROID_SERIAL) when given, else the
    first one listed. Anything but an emulator is refused: this installs over the real app, which a phone may hold."""
    listed = [line.split()[0] for line in devices.splitlines()[1:] if line.strip()]
    emulators = [serial for serial in listed if serial.startswith("emulator-")]
    if wanted and wanted not in emulators:
        raise SystemExit(f"ANDROID_SERIAL names {wanted}, which isn't a running emulator (adb devices: {listed})")
    if not emulators:
        raise SystemExit(f"no emulator is running (adb devices: {listed})")
    return wanted or emulators[0]


@functools.cache
def serial() -> str:
    """The emulator every adb call is pinned to."""
    devices = subprocess.run(["adb", "devices"], check=True, capture_output=True, text=True).stdout
    return emulator_of(devices, os.environ.get("ANDROID_SERIAL"))


def adb(*args: str, binary: bool = False) -> bytes | str:
    """Runs `adb` on the emulator with `args` (no shell) and returns its output; a failure stops the check with adb's
    own words."""
    done = subprocess.run(["adb", "-s", serial(), *args], check=False, capture_output=True)
    if done.returncode != 0:
        raise SystemExit(f"adb {' '.join(args)} failed: {done.stderr.decode(errors='replace').strip()}")
    return done.stdout if binary else done.stdout.decode(errors="replace")


def wait_for_boot() -> None:
    adb("wait-for-device")
    deadline = time.monotonic() + 300
    while time.monotonic() < deadline:
        if adb("shell", "getprop", "sys.boot_completed").strip() == "1":
            return
        time.sleep(2)
    raise SystemExit("the emulator didn't finish booting")


def install(apk: Path) -> None:
    output = adb("install", "-r", str(apk))
    if "Success" not in output:
        raise SystemExit(f"the APK wasn't installed: {output.strip()}")
    _log.info("installed %s", apk.name)


def focused_on_app() -> bool:
    """Whether the window in focus belongs to the app (the launch may still be in another window)."""
    windows = adb("shell", "dumpsys", "window")  # all of it: `window windows` has no mCurrentFocus since Android 10
    return any("mCurrentFocus" in line and PACKAGE in line for line in windows.splitlines())


def screen() -> Image.Image:
    return Image.open(io.BytesIO(adb("exec-out", "screencap", "-p", binary=True)))


def first_screen_drawn() -> bool:
    """Starts the app, waits until it says it is ready and its start screen is gone, then polls the screen until it
    shows a drawn page with the app in focus, or the time is up."""
    adb("logcat", "-c")
    adb("shell", "monkey", "-p", PACKAGE, "-c", "android.intent.category.LAUNCHER", "1")
    deadline = time.monotonic() + FIRST_FRAME_TIMEOUT
    while READY not in adb("logcat", "-d"):
        if time.monotonic() > deadline:
            _log.error("the app never said it was ready")
            return False
        time.sleep(1)
    time.sleep(START_SCREEN_GONE)
    while time.monotonic() < deadline:
        if is_drawn(screen()) and focused_on_app():
            return True
        time.sleep(POLL)
    return False


def main(argv: list[str]) -> int:
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(message)s")
    if len(argv) != 1:
        _log.error("usage: first_frame.py <apk>")
        return 2
    wait_for_boot()
    install(Path(argv[0]))
    if first_screen_drawn():
        _log.info("the first screen is drawn")
        return 0
    _log.error("the app's first screen stayed the window's background for %d s", FIRST_FRAME_TIMEOUT)
    return 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
