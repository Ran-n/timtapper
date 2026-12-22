#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/10/13 23:47:06.054826
Revised: 2026/12/22 09:31:20.095343

Drive an Android phone, normally the test emulator, through adb (the Android SDK's platform-tools): boot it when none is
running, install and start apps, capture the screen between the system bars, and send real touches, keys and drags. Used
by the Android rendered tests (tests/rendered_rust/) and the Android packaging tests (packaging/tests/). The Android SDK
is packaging/android/signing.py's (ANDROID_HOME, else ~/Android/sdk). The emulator image is the generic
`generic_phone_api34` AVD unless TIMTAPPER_AVD names another. Only a running emulator is used, never a phone plugged in
for its log: ANDROID_SERIAL names any other device."""

import io
import logging
import os
import re
import shlex
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "packaging" / "android"))

from android_display import PhoneError, bars_at, cutout_top  # PhoneError is re-exported: callers take it from here
from signing import sdk

_log = logging.getLogger("tests.android_phone")

BOOT_TIMEOUT = 180  # seconds for a cold emulator boot
DEFAULT_AVD = "generic_phone_api34"  # Pixel 7 shape (1080 x 2400, 420 dpi), API 34, x86_64
SOFT_KEYBOARD_SETTING = "show_ime_with_hard_keyboard"
NIGHT_MODE = re.compile(r"Night mode: (\w+)")
# a system dialog for another app that stopped answering or crashed ("Application Not Responding: <package>"); a
# freshly booted emulator's launcher often shows one, and it takes the keys and touches meant for the app
ERROR_DIALOG = re.compile(r"mCurrentFocus=Window\{\S+ \S+ (Application Not Responding|Application Error): ([\w.]+)\}")
OWN_PACKAGES = "com.breren.timtapper"  # the apps under test, whose error dialog is a failure, never dismissed
# the shared test phone's screen lock: other apps' security tests need one, so it stays (TIMTAPPER_PHONE_PIN for another
# phone's). Until it is entered after a boot the phone's user stays locked and no ordinary app can start
PIN = os.environ.get("TIMTAPPER_PHONE_PIN", "1111")
STAY_ON = "stay_on_while_plugged_in"  # global setting: 7 keeps the screen on (and the lock away) on any power
# the phone's radios, by their global setting and the `svc` command that switches them
RADIOS = {"wifi_on": "wifi", "mobile_data": "data"}
KEYCODES = {"enter": 66, "tab": 61, "escape": 111, "backspace": 67, "back": 4, "end": 123, "ctrl": 113, "a": 29}


def sdk_tool(relative: str) -> Path:
    """A tool of the Android SDK, e.g. "platform-tools/adb" or "emulator/emulator" (.exe on Windows)."""
    tool = sdk() / (f"{relative}.exe" if os.name == "nt" else relative)
    if not tool.is_file():
        raise FileNotFoundError(f"no {tool} (set ANDROID_HOME to the Android SDK)")
    return tool


class Phone:
    """An Android phone (an emulator) through adb. Uses the one already running, else boots the AVD `avd` headless
    and shuts it down again in close(); close() also puts back the display size, keyboard setting and dark mode this
    changed.
    `avd` defaults to TIMTAPPER_AVD, else the generic test AVD."""

    def __init__(self, log_path: Path, avd: str | None = None) -> None:
        avd = avd or os.environ.get("TIMTAPPER_AVD", DEFAULT_AVD)
        self.adb = str(sdk_tool("platform-tools/adb"))
        self.log_path = log_path
        self.emulator: subprocess.Popen | None = None
        self._emulator_log = None
        # what this run changed on the phone, with the value it had before; None until it is changed (close() skips it)
        self._stay_on: str | None = None
        self._ime_setting: str | None = None
        self._night_mode: str | None = None
        self._resized = False
        self._sizes: dict[tuple[int, int], tuple[str, tuple[int, int]]] = {}  # app area -> display size, bars
        self._radios: dict[str, str] = {}  # what go_offline() switched off, with its earlier setting
        self.serial = self._running_device()
        if self.serial is None:
            self.serial = self._boot(sdk_tool("emulator/emulator"), avd)
        try:
            self._prepare()
        except (
            BaseException
        ):  # the phone is put back and an emulator this run booted is stopped, then the error goes on
            self.close()
            raise

    def _prepare(self) -> None:
        """The phone as the tests need it, each change recorded so close() can put it back."""
        # a screen that sleeps locks again, and the lock screen takes the touches: kept on until close()
        self._stay_on = self.shell("settings", "get", "global", STAY_ON).strip()
        self.shell("settings", "put", "global", STAY_ON, "7")
        if self.emulator is not None:  # a size left by a run that was killed survives the boot
            self.shell("wm", "size", "reset")
        self.unlock()
        self.density = int(re.search(r"(\d+)", self.shell("wm", "density")).group(1))
        self.insets = self._settled_bars()  # a size reset by an earlier session may still be taking effect
        # typing goes through the (emulated) hardware keyboard: keep the on-screen one from covering the app
        self._ime_setting = self.shell("settings", "get", "secure", SOFT_KEYBOARD_SETTING).strip()
        self.shell("settings", "put", "secure", SOFT_KEYBOARD_SETTING, "0")
        # light mode, which the tests' colours are read in: an emulator left in dark mode drew every screen dark
        self._night_mode = self.night_mode()
        self.shell("cmd", "uimode", "night", "no")

    def go_offline(self) -> None:
        """Wi-Fi and mobile data off until close(): an app under test that goes online (an old release's leader
        check) reaches no third-party site from this machine."""
        for setting, radio in RADIOS.items():
            self._radios[setting] = self.shell("settings", "get", "global", setting).strip()
            self.shell("svc", radio, "disable")

    # ---- adb ---------------------------------------------------------------------------
    def night_mode(self) -> str:
        """The phone's dark-mode setting: "no", "yes" or "auto"."""
        found = NIGHT_MODE.search(self.shell("cmd", "uimode", "night"))
        if found is None:
            raise PhoneError("`cmd uimode night` didn't say the night mode")
        return found[1]

    def run(self, *args: str, binary: bool = False, check: bool = True, timeout: float = 120):
        command = [self.adb, *(["-s", self.serial] if self.serial else []), *args]
        result = subprocess.run(command, capture_output=True, check=False, timeout=timeout)
        if check and result.returncode:
            raise PhoneError(f"adb {' '.join(args[:2])} failed: {result.stderr.decode(errors='replace').strip()}")
        return result.stdout if binary else result.stdout.decode(errors="replace")

    def shell(self, *args: str, check: bool = True) -> str:
        return self.run("shell", " ".join(shlex.quote(a) for a in args), check=check)

    def clear_way(self) -> None:
        """Closes another app's error dialog, which would take the keys and touches meant for the app under test;
        one of the app's own is a failure."""
        focus = self.run("shell", "dumpsys window | grep mCurrentFocus")
        found = ERROR_DIALOG.search(focus)
        if found is None:
            return
        kind, package = found.groups()
        if package.startswith(OWN_PACKAGES):
            raise PhoneError(f"{package}: {kind}")
        _log.warning("closing %s's '%s' dialog", package, kind)
        self.shell("am", "broadcast", "-a", "android.intent.action.CLOSE_SYSTEM_DIALOGS")

    def unlock(self) -> None:
        """Enters the screen lock's PIN until the phone's user is unlocked; a phone without a lock is unlocked at
        boot. Before that no ordinary app can start ("activity does not exist")."""
        deadline = time.monotonic() + BOOT_TIMEOUT
        while "State: RUNNING_UNLOCKED" not in self.shell("dumpsys", "user"):
            if time.monotonic() > deadline:
                raise PhoneError("the phone's user stayed locked after entering the PIN (TIMTAPPER_PHONE_PIN)")
            self.shell("input", "keyevent", "KEYCODE_WAKEUP")
            self.shell("wm", "dismiss-keyguard")
            time.sleep(1)  # the PIN pad comes up
            self.shell("input", "text", PIN)
            self.shell("input", "keyevent", "KEYCODE_ENTER")
            time.sleep(3)
        _log.info("phone unlocked")

    def _running_device(self) -> str | None:
        out = subprocess.run([self.adb, "devices"], capture_output=True, text=True, check=True).stdout
        online = [line.split()[0] for line in out.splitlines()[1:] if line.endswith("\tdevice")]
        wanted = os.environ.get("ANDROID_SERIAL")
        if wanted:
            if wanted not in online:  # booting the shared emulator would never bring a named device up
                raise RuntimeError(f"ANDROID_SERIAL names {wanted}, which isn't online (adb devices: {online})")
            return wanted
        # only an emulator unless named: the tests uninstall the app and change settings, and a person's own phone
        # plugged in for its log must never get that
        emulators = [serial for serial in online if serial.startswith("emulator-")]
        return emulators[0] if emulators else None

    def _boot(self, emulator: Path, avd: str) -> str:
        _log.info("booting emulator %s", avd)
        self._emulator_log = self.log_path.open("w", encoding="utf-8")
        self.emulator = subprocess.Popen(
            [
                str(emulator),
                "-avd",
                avd,
                "-no-window",
                "-no-audio",
                "-no-boot-anim",
                "-no-snapshot-save",
                "-gpu",
                "swiftshader_indirect",
            ],
            stdout=self._emulator_log,
            stderr=subprocess.STDOUT,
        )
        deadline = time.monotonic() + BOOT_TIMEOUT
        while time.monotonic() < deadline:
            if self.emulator.poll() is not None:
                self._emulator_log.close()
                raise PhoneError(f"emulator {avd} exited (code {self.emulator.returncode}); log: {self.log_path}")
            serial = self._running_device()
            if serial:
                booted = subprocess.run(
                    [self.adb, "-s", serial, "shell", "getprop", "sys.boot_completed"], capture_output=True, text=True
                )
                if booted.stdout.strip() == "1":
                    return serial
            time.sleep(2)
        self._shut_down_emulator()
        raise PhoneError(f"emulator {avd} did not boot within {BOOT_TIMEOUT}s; log: {self.log_path}")

    # ---- apps ----------------------------------------------------------------------------
    def install(self, apk: Path) -> None:
        self.run("install", "-r", "-t", str(apk))

    def launch(self, package: str) -> None:
        self.shell("monkey", "-p", package, "-c", "android.intent.category.LAUNCHER", "1")

    def stop(self, package: str) -> None:
        self.shell("am", "force-stop", package)

    def clear(self, package: str) -> None:
        """The app's data deleted, as a fresh install has it."""
        self.shell("pm", "clear", package)

    def uninstall(self, package: str) -> None:
        self.run("uninstall", package, check=False)

    def top_activity(self) -> str:
        """The activity on screen now, e.g. "android/com.android.internal.app.ChooserActivity"."""
        activities = self.shell("dumpsys", "activity", "activities")
        found = re.search(r"topResumedActivity=ActivityRecord\{\S+ \S+ (\S+)", activities)
        return found.group(1) if found else ""

    def find_on_screen(self, label: str, exact: bool = False) -> tuple[int, int] | None:
        """The centre (physical pixels, whole screen) of the first on-screen element whose text or description is
        `label` (else, unless `exact`, contains it), from the accessibility tree: system screens and Flutter's
        semantics alike."""
        self.clear_way()
        dump = self.run("exec-out", "uiautomator", "dump", "/dev/tty")
        nodes = [dict(re.findall(r'(\w[\w-]*)="([^"]*)"', n)) for n in re.findall(r"<node [^>]*>", dump)]
        labels = [(n, n.get("text", ""), n.get("content-desc", "")) for n in nodes]
        # an exact label first: "Preview the file x.json" (an icon beside the file) also contains "x.json"
        matches = [n for n, text, desc in labels if label in (text, desc)]
        if not exact:
            matches = matches or [n for n, text, desc in labels if label in text or label in desc]
        if not matches:
            return None
        x0, y0, x1, y1 = map(int, re.findall(r"\d+", matches[0].get("bounds", "")))
        return (x0 + x1) // 2, (y0 + y1) // 2

    def wait_on_screen(self, label: str, timeout: float = 20, exact: bool = False) -> tuple[int, int] | None:
        """Where an element labelled `label` (see find_on_screen) is, once it shows; None if it doesn't in time."""
        deadline = time.monotonic() + timeout
        while (found := self.find_on_screen(label, exact)) is None:
            if time.monotonic() > deadline:
                return None
            time.sleep(0.5)
        return found

    def tap_on_screen(self, label: str, timeout: float = 20, exact: bool = False) -> None:
        """Wait for an element labelled `label` (see find_on_screen) to show and stay put, then touch it: a dialog
        is listed while it still animates in, and Flutter ignores touches until it has."""
        deadline = time.monotonic() + timeout
        found = self.wait_on_screen(label, timeout, exact)
        while found is not None:
            time.sleep(0.5)
            again = self.find_on_screen(label, exact)
            if again == found:
                self.wait_still()
                self.shell("input", "tap", str(found[0]), str(found[1]))
                return
            if time.monotonic() > deadline:
                break
            found = again
        raise PhoneError(f"nothing labelled {label!r} stayed on screen within {timeout:.0f}s")

    # ---- the screen ------------------------------------------------------------------------
    @property
    def scale(self) -> float:
        """Physical pixels per dp."""
        return self.density / 160

    def bars(self) -> tuple[int, int]:
        """The status bar's and navigation bar's heights in pixels, at the display's current width."""
        return bars_at(self.display_dump(), self.display_width())

    def display_dump(self) -> str:
        """`dumpsys window displays`: the default display's bars and cutout, a third of `dumpsys window`'s text."""
        return self.shell("dumpsys", "window", "displays")

    def display_width(self) -> int:
        """The display's width in pixels: `wm size`'s override when one is set, else the physical one."""
        sizes = dict(re.findall(r"(Physical|Override) size: (\d+)x\d+", self.shell("wm", "size")))
        width = sizes.get("Override") or sizes.get("Physical")
        if width is None:
            raise PhoneError("could not read the display size from `wm size`")
        return int(width)

    def size_app(self, width_dp: int, height_dp: int) -> None:
        """Size the display so apps get `width_dp` x `height_dp` between the status and navigation bars. The bars'
        heights change with the display size (the status bar follows the camera cutout, which is scaled), so the size
        is set again from the bars it produced until the space between them is right."""
        width, height = round(width_dp * self.scale), round(height_dp * self.scale)
        if (width, height) in self._sizes:  # found before: one resize, so the app sees a single change
            display, bars = self._sizes.pop((width, height))
            self.shell("wm", "size", display)
            self._resized = True
            if self._settled_bars() == bars:
                self._sizes[(width, height)] = (display, bars)
                self.insets = bars
                time.sleep(1)
                return
            _log.warning("the system bars at %s changed since last time; measuring again", display)
        top, bottom = self._settled_bars()
        for _ in range(3):
            self.shell("wm", "size", f"{width}x{height + top + bottom}")
            self._resized = True
            new = self._settled_bars()
            if new == (top, bottom):
                break
            top, bottom = new
        else:
            raise PhoneError(f"the system bars kept changing while sizing the display: {top}, {bottom}")
        self.insets = (top, bottom)
        self._sizes[(width, height)] = (f"{width}x{height + top + bottom}", self.insets)
        time.sleep(1)  # apps lay themselves out again

    def _settled_bars(self, timeout: float = 60) -> tuple[int, int]:
        """The bars once a new display size has taken. On the emulator the status bar's height follows the camera
        cutout's (the cutout's inset in `dumpsys window` changes at once after `wm size`), but the status bar's own
        frame is animated to the new height over one to six seconds (it passes through other heights meanwhile): it
        still reads the old height at first, and two readings half a second apart that agreed on it sized the display
        from the wrong status bar (17 px off here, the two widths' difference). So the bars count as settled when the
        status bar's frame has reached the cutout's inset. A display
        without a cutout has no such signal: its bars must then read the same a second apart."""
        deadline = time.monotonic() + timeout
        previous = None
        while True:
            windows = self.display_dump()
            bars = bars_at(windows, self.display_width())
            cutout = cutout_top(windows)
            if cutout and bars[0] == cutout:
                return bars
            if not cutout and bars == previous:
                return bars
            if time.monotonic() > deadline:
                raise PhoneError(f"the system bars never settled after resizing: {bars} (cutout {cutout})")
            previous = bars
            time.sleep(0.5 if cutout else 1.0)

    def wait_still(self, settle: float = 0.4, timeout: float = 8) -> None:
        """Wait until nothing moves between the system bars: two screenshots `settle` seconds apart that match (the
        status bar is left out: the emulator's network icons come and go)."""
        deadline = time.monotonic() + timeout
        last = self.screenshot().tobytes()
        while True:
            time.sleep(settle)
            now = self.screenshot().tobytes()
            if now == last:
                return
            if time.monotonic() > deadline:
                raise PhoneError(f"the screen never stood still within {timeout:.0f}s")
            last = now

    def screenshot(self) -> Image.Image:
        """What apps draw between the status bar and the navigation bar, in physical pixels. The bars are read again
        for every screenshot: after a resize (or a cold boot) they can still change after two readings agreed, and a
        crop from the old ones shifted the whole capture by a few pixels against its baseline. A capture taken while
        they move differs from the next one, so a settled capture is cropped as the app is laid out."""
        shot = Image.open(io.BytesIO(self.run("exec-out", "screencap", "-p", binary=True))).convert("RGB")
        self.insets = top, bottom = self.bars()  # taps (tap, drag) then follow this capture's crop
        return shot.crop((0, top, shot.width, shot.height - bottom))

    def tap(self, x: float, y: float) -> None:
        """A touch at pixel (x, y) of a screenshot()."""
        self.clear_way()
        self.shell("input", "tap", str(round(x)), str(round(y + self.insets[0])))

    def text(self, text: str) -> None:
        """Type ASCII `text` into the focused field (adb's key events can't carry anything else)."""
        if not text.isascii():
            raise PhoneError(f"adb types ASCII only, not {text!r}")
        self.shell("input", "text", text.replace(" ", "%s"))

    def keys(self, *names: str) -> None:
        """Press keys one after another (KEYCODES names), in one adb call."""
        self.clear_way()
        self.shell("input", "keyevent", *(str(KEYCODES[k]) for k in names))

    def combination(self, *names: str) -> None:
        """Press keys together (KEYCODES names), e.g. ctrl+a."""
        self.clear_way()
        self.shell("input", "keycombination", *(str(KEYCODES[k]) for k in names))

    def drag(self, x: float, y: float, dy: float) -> None:
        """A finger drag from pixel (x, y) of a screenshot() by `dy` (negative: up) that stops before it lifts, so a
        list doesn't fling on past where the finger left it."""
        x, y0 = round(x), round(y + self.insets[0])
        y1 = round(y0 + dy)
        moves = "; ".join(f"input motionevent MOVE {x} {round(y0 + (y1 - y0) * i / 8)}" for i in range(1, 9))
        self.run("shell", f"input motionevent DOWN {x} {y0}; {moves}; sleep 0.3; input motionevent UP {x} {y1}")
        time.sleep(0.2)

    # ---- the end ---------------------------------------------------------------------------
    def close(self) -> None:
        """Puts back what this Phone changed, then stops the emulator if this Phone booted it."""
        try:
            self._restore()
        finally:
            self._shut_down_emulator()

    def _restore(self) -> None:
        if self._resized:
            self.shell("wm", "size", "reset", check=False)
        if self._ime_setting is not None:
            self._put_back("secure", SOFT_KEYBOARD_SETTING, self._ime_setting)
        if self._night_mode not in (None, "no"):
            self.shell("cmd", "uimode", "night", self._night_mode, check=False)
        if self._stay_on is not None:
            self._put_back("global", STAY_ON, self._stay_on)
        for setting, was in self._radios.items():
            if was == "1":
                self.shell("svc", RADIOS[setting], "enable", check=False)

    def _put_back(self, namespace: str, name: str, was: str) -> None:
        """The setting at its value before this run; an unset one ("", "null") is deleted again."""
        if was not in ("", "null"):
            self.shell("settings", "put", namespace, name, was, check=False)
        else:
            self.shell("settings", "delete", namespace, name, check=False)

    def _shut_down_emulator(self) -> None:
        """Only an emulator this Phone booted: one that was already running isn't ours to stop."""
        if self.emulator is None:
            return
        self.run("emu", "kill", check=False)
        try:
            self.emulator.wait(timeout=60)
        except subprocess.TimeoutExpired:
            _log.warning("emulator did not exit after `adb emu kill`; killing it")
            self.emulator.kill()
        self.emulator = None
        self._emulator_log.close()
        _log.info("emulator shut down")
