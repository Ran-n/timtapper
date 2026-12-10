#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 14:59:22.084222
Revised: 2026/12/11 00:13:35.229261

The plain debug app (no test driver) on Windows, for the tests that need what the driven build changes: the real data
folder (`test_data_folder_move.py`) and a real quit (`test_shutdown.py`). Built into `target/e2e` by the `program`
fixture (`conftest.py`), started with APPDATA and LOCALAPPDATA in a scratch folder under %PUBLIC%, minimised and never
activated, its page read over WebView2's debugging port.

The start-up leader check goes to a proxy nobody answers, so nothing is fetched (a source build never checks for
updates): a closed port by default, or the test's own listener. http://, since ureq without its socks feature ignores a
socks5h:// proxy and connects directly.
"""

import logging
import os
import shutil
import subprocess
import sys
import time
import urllib.request
from collections.abc import Generator
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests" / "rendered_rust"))

from rs_targets import BOOT_TIMEOUT, free_port  # noqa: E402
from rs_windows import remove_folder  # noqa: E402, F401 - conftest.py's scratch folder uses it

_log = logging.getLogger("packaging.tests.plain_app")

E2E = ROOT / "target" / "e2e"
SW_SHOWMINNOACTIVE = 7
PROXY_VARIABLES = ("ALL_PROXY", "HTTPS_PROXY", "HTTP_PROXY")
WM_CLOSE = 0x0010
WM_QUERYENDSESSION = 0x0011
WM_ENDSESSION = 0x0016


def build() -> Path:
    """Builds the plain debug app; the folder holding it and its assets."""
    env = dict(os.environ, CARGO_TARGET_DIR=str(E2E))
    subprocess.run(
        ["dx", "build", "--platform", "desktop"], cwd=ROOT / "crates" / "app" / "timtapper", env=env, check=True
    )
    return E2E / "dx" / "timtapper" / "debug" / "windows" / "app"


def copy_of(built: Path, into: Path) -> Path:
    shutil.copytree(built, into)
    return into / "timtapper.exe"


@dataclass
class PlainApp:
    proc: subprocess.Popen
    port: int
    log_path: Path
    started: float  # time.perf_counter() just before the process was started

    def log(self) -> str:
        return self.log_path.read_text(encoding="utf-8", errors="replace")


@contextmanager
def running(program: Path, scratch: Path, proxy_port: int | None = None) -> Generator[PlainApp]:
    """The app started on `scratch` with its debugging port open; killed after, if it hasn't quit."""
    port = free_port()
    env = {
        k: v
        for k, v in os.environ.items()
        if not k.startswith(("WEBVIEW2_", "TIMTAPPER_"))
        and k.upper() not in {*PROXY_VARIABLES, "NO_PROXY", "LOG_LEVEL"}
    }
    env.update(
        APPDATA=str(scratch / "Roaming"),
        LOCALAPPDATA=str(scratch / "Local"),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f"--remote-debugging-port={port}",
        LOG_LEVEL="debug",
        **dict.fromkeys(PROXY_VARIABLES, f"http://127.0.0.1:{proxy_port or free_port()}"),
    )
    shown = subprocess.STARTUPINFO(dwFlags=subprocess.STARTF_USESHOWWINDOW, wShowWindow=SW_SHOWMINNOACTIVE)
    log_path = scratch / "app.log"
    with log_path.open("w", encoding="utf-8") as log:
        started = time.perf_counter()
        proc = subprocess.Popen([program], env=env, stdout=log, stderr=subprocess.STDOUT, startupinfo=shown)
        try:
            wait_port(proc, port)
            yield PlainApp(proc, port, log_path, started)
        finally:
            stop(proc)


def stop(proc: subprocess.Popen) -> None:
    """Ends the app and its WebView2 processes; when `taskkill` can't (it fails on a machine short of resources, and
    the app would be left running), ends the app itself, so no run leaves one behind."""
    tree = subprocess.run(["taskkill", "/PID", str(proc.pid), "/T", "/F"], capture_output=True, text=True, check=False)
    try:
        proc.wait(15)
    except subprocess.TimeoutExpired:
        _log.warning("taskkill left the app running (%s): ending it directly", tree.stderr.strip() or tree.returncode)
        proc.kill()
        proc.wait(15)


def wait_port(proc: subprocess.Popen, port: int) -> None:
    deadline = time.monotonic() + BOOT_TIMEOUT
    while True:
        assert proc.poll() is None, f"the app exited with {proc.returncode}"
        try:
            urllib.request.urlopen(f"http://127.0.0.1:{port}/json/version", timeout=1).close()
            return
        except OSError:
            assert time.monotonic() < deadline, "WebView2's debugging port never opened"
            time.sleep(0.2)


def windows_of(pid: int) -> list[tuple[int, str]]:
    """The top-level windows process `pid` owns, with their titles: the app's `timtapper`, and tao's untitled event
    window, which takes the session's messages."""
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    found: list[tuple[int, str]] = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid:
            title = ctypes.create_unicode_buffer(64)
            user32.GetWindowTextW(hwnd, title, len(title))
            found.append((hwnd, title.value))
        return True

    user32.EnumWindows(visit, 0)
    return found


def post(pid: int, message: int, wparam: int = 0) -> None:
    """Posts `message` to the app's window, as Windows posts WM_CLOSE: no input is taken from the person at the
    machine."""
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    user32.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    (hwnd,) = [hwnd for hwnd, title in windows_of(pid) if title == "timtapper"]
    if not user32.PostMessageW(hwnd, message, wparam, 0):
        raise OSError(ctypes.get_last_error(), "PostMessageW failed")


def end_session(pid: int) -> None:
    """What Windows does to the app when the session ends: WM_QUERYENDSESSION, then WM_ENDSESSION saying it ends, sent
    to each of its top-level windows in turn (tao answers on its untitled event window)."""
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    user32.SendMessageTimeoutW.argtypes = [
        wintypes.HWND,
        wintypes.UINT,
        wintypes.WPARAM,
        wintypes.LPARAM,
        wintypes.UINT,
        wintypes.UINT,
        ctypes.POINTER(ctypes.c_size_t),
    ]
    smto_abortifhung, wait_ms = 0x0002, 5000
    result = ctypes.c_size_t()
    windows = [hwnd for hwnd, _ in windows_of(pid)]
    for message, wparam in ((WM_QUERYENDSESSION, 0), (WM_ENDSESSION, 1)):
        for hwnd in windows:
            user32.SendMessageTimeoutW(hwnd, message, wparam, 0, smto_abortifhung, wait_ms, ctypes.byref(result))
