#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/10/13 23:47:06.054826
Revised: 2026/12/27 06:08:13.012220

Drive an Android phone, normally the test emulator, through adb (the Android SDK's platform-tools): boot it when none is
running, install and start apps, and put back what the run changed. The screen (what apps draw, the system bars and the
display's size: android_screen.py) and the touches and keys (android_touch.py) are mixed into Phone. Used by the Android
rendered tests (tests/rendered_rust/) and the Android packaging tests (packaging/tests/). The Android SDK is
packaging/android/signing.py's (ANDROID_HOME, else ~/Android/sdk). The emulator image is the generic
`generic_phone_api34` AVD unless TIMTAPPER_AVD names another. Only a running emulator is used, never a phone plugged in
for its log: ANDROID_SERIAL names any other device."""

import logging
import os
import re
import shlex
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "packaging" / "android"))

from android_screen import ScreenMixin
from android_touch import TouchMixin

from android_display import PhoneError  # re-exported: callers take it from here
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


def sdk_tool(relative: str) -> Path:
    """A tool of the Android SDK, e.g. "platform-tools/adb" or "emulator/emulator" (.exe on Windows)."""
    tool = sdk() / (f"{relative}.exe" if os.name == "nt" else relative)
    if not tool.is_file():
        raise FileNotFoundError(f"no {tool} (set ANDROID_HOME to the Android SDK)")
    return tool


class Phone(ScreenMixin, TouchMixin):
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
        else:
            self._wait_booted()  # an emulator still booting has no settings service yet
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

    def wake(self) -> None:
        """Turns the screen on and opens the lock it left when it went off (`unlock` is for the one after a boot, which
        reads as open from then on). One that stayed locked left the next test waiting for a page that draws nothing."""
        for _ in range(4):
            self.shell("input", "keyevent", "KEYCODE_WAKEUP")
            self.shell("wm", "dismiss-keyguard")
            time.sleep(1)  # the PIN pad comes up
            if "deviceLocked=1" not in self.shell("dumpsys", "trust"):
                return
            self.shell("input", "text", PIN)
            self.shell("input", "keyevent", "KEYCODE_ENTER")
            time.sleep(3)
        raise PhoneError("the screen stayed locked after entering the PIN (TIMTAPPER_PHONE_PIN)")

    def _wait_booted(self) -> None:
        """Waits until a running emulator has finished booting (`sys.boot_completed`), up to BOOT_TIMEOUT. An emulator
        started just before the tests attached to it was still starting: its `settings` service did not exist yet and
        the first call failed ("Can't find service: settings")."""
        deadline = time.monotonic() + BOOT_TIMEOUT
        while self.shell("getprop", "sys.boot_completed").strip() != "1":
            if time.monotonic() > deadline:
                raise PhoneError(f"the running emulator {self.serial} did not finish booting within {BOOT_TIMEOUT}s")
            time.sleep(2)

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

    def require_emulator(self) -> None:
        """Refuses a real phone, before a test that installs, clears or removes the real app's own package: a phone
        may hold that app with a person's data. The driven tests need no such check, their package is their own."""
        if not self.serial.startswith("emulator-"):
            self.close()
            raise PhoneError(f"{self.serial} is a real phone: this test replaces the real app, so it needs an emulator")

    def uninstall(self, package: str) -> None:
        self.run("uninstall", package, check=False)

    def keyboard_up(self) -> bool:
        """Whether Android has the keyboard up for the focused field (true too when it draws none)."""
        return "mInputShown=true" in self.shell("dumpsys", "input_method")

    def top_activity(self) -> str:
        """The activity on screen now, e.g. "android/com.android.internal.app.ChooserActivity"."""
        activities = self.shell("dumpsys", "activity", "activities")
        found = re.search(r"topResumedActivity=ActivityRecord\{\S+ \S+ (\S+)", activities)
        return found.group(1) if found else ""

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
