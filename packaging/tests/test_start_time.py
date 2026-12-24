#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/11 00:05:55.453555
Revised: 2026/12/24 18:20:39.152263

Start-up of the release builds, against the Python 1.5.0 app's times in docs/development.md's table: medians of
five, logged for the table (run with `--log-cli-level=INFO` to see them), and each must beat Python's.

- Windows (marker `rust_windows`): dist/'s portable exe on a scratch profile, from launch to the events list (read
  through WebView2's debugging port), after a first start that makes the data folder. The leader and update checks
  go to a proxy nobody answers (plain_app.py), so nothing is fetched.
- Android (marker `rust_android`): dist/'s x86_64 APK on the emulator, offline, from the process start to the app's
  "ready" log line, both on logcat's clock: the first launch after install, then five cold starts.
- The web's first and repeat visits: test_web_release.py.

Build the release files first (packaging/windows/build-installer.py, packaging/android/build.py).
"""

import logging
import re
import statistics
import sys
import time
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests" / "rendered_rust"))  # android_phone.py
PACKAGE = "com.breren.timtapper"
ACTIVITY = f"{PACKAGE}/dev.dioxus.main.MainActivity"
READY = "[data-testid=nav-events]"
RUNS = 5
_log = logging.getLogger("packaging.tests.start_time")
# the Python 1.5.0 app's times (docs/development.md, measured 2026-12-02)
PYTHON_WINDOWS_COLD = 1.33
PYTHON_ANDROID_COLD = 2.95
PYTHON_ANDROID_FIRST = 28.4
PROCESS_START = re.compile(rf"^\s*(\d+\.\d+)\s.*Start proc \d+:{re.escape(PACKAGE)}/", re.MULTILINE)
APP_READY = re.compile(r"^\s*(\d+\.\d+)\s.*timtapper\.app: ready", re.MULTILINE)


def release_file(suffix: str) -> Path:
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    path = ROOT / "dist" / f"timtapper-{version}-{suffix}"
    assert path.is_file(), f"{path} is missing: build the release files first (see this module's docstring)"
    return path


def seconds_to_ready(log: str) -> float:
    """From the app's process start to its "ready" line, in a `logcat -v epoch` dump of one start."""
    started, ready = PROCESS_START.search(log), APP_READY.search(log)
    if started is None or ready is None:
        raise AssertionError("the dump has no process start or no ready line")
    return float(ready[1]) - float(started[1])


def report(what: str, times: list[float]) -> float:
    median = statistics.median(times)
    _log.info("%s: median %.2f s of %s", what, median, [round(t, 2) for t in times])
    return median


def test_the_time_to_ready_is_read_from_logcats_clock():
    log = (
        "1796943891.210  1000  1100 I ActivityManager: Start proc 3139:com.breren.timtapper/u0a190 for top-activity\n"
        "1796943892.075  3139  3181 I RustStdoutStderr: 2026-12-11 00:04:52 [INFO    ] timtapper: starting\n"
        "1796943894.855  3139  3181 I RustStdoutStderr: 2026-12-11 00:04:54 [INFO    ] timtapper.app: ready\n"
    )
    assert seconds_to_ready(log) == pytest.approx(3.645)
    with pytest.raises(AssertionError, match="no process start or no ready line"):
        seconds_to_ready(log.splitlines()[1])


@pytest.mark.rust_windows
def test_windows_starts_faster_than_the_python_app(scratch, tmp_path):
    import shutil

    from playwright.sync_api import sync_playwright

    program = tmp_path / "timtapper.exe"
    shutil.copy(release_file("windows-x86_64-portable.exe"), program)
    with sync_playwright() as pw:
        windows_start(pw, program, scratch)  # the first start makes the data folder: not a cold start
        times = [windows_start(pw, program, scratch) for _ in range(RUNS)]
    assert report("Windows, cold start", times) < PYTHON_WINDOWS_COLD


def windows_start(pw, program: Path, scratch: Path) -> float:
    """One start of `program`, from launch to the events list; the app is ended after."""
    from plain_app import running

    with running(program, scratch) as app:
        browser = pw.chromium.connect_over_cdp(f"http://127.0.0.1:{app.port}")
        try:
            first_page(browser).wait_for_selector(READY, timeout=30_000)
            return time.perf_counter() - app.started
        finally:
            browser.close()


def first_page(browser):
    """The app's page, once WebView2 has made it."""
    deadline = time.monotonic() + 30
    while not (browser.contexts and browser.contexts[0].pages):
        assert time.monotonic() < deadline, "WebView2 made no page"
        time.sleep(0.01)
    return browser.contexts[0].pages[0]


@pytest.mark.rust_android
def test_android_starts_faster_than_the_python_app(tmp_path):
    from android_phone import Phone

    phone = Phone(tmp_path / "emulator.log")
    phone.require_emulator()  # it uninstalls the real app's package
    try:
        phone.go_offline()  # the app's leader check fails as offline: nothing leaves the machine
        phone.uninstall(PACKAGE)
        phone.install(release_file("x86_64.apk"))
        first = timed_start(phone)
        _log.info("Android, first launch after install: %.2f s", first)
        times = [timed_start(phone) for _ in range(RUNS)]
    finally:
        phone.stop(PACKAGE)
        phone.uninstall(PACKAGE)
        phone.close()
    assert first < PYTHON_ANDROID_FIRST
    assert report("Android, cold start", times) < PYTHON_ANDROID_COLD


def timed_start(phone) -> float:
    """One cold start: the app stopped, the log cleared, started as from its icon, until it says it is ready."""
    phone.stop(PACKAGE)
    phone.run("logcat", "-b", "all", "-c")
    phone.shell("am", "start", "-W", "-n", ACTIVITY)
    deadline = time.monotonic() + 60
    while True:
        log = phone.run("logcat", "-d", "-v", "epoch", "-b", "main,system")
        if APP_READY.search(log):
            return seconds_to_ready(log)
        assert time.monotonic() < deadline, "the app never said it was ready"
        time.sleep(0.5)
