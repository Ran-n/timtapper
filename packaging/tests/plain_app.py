#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 14:59:22.084222
Revised: 2026/12/27 14:04:09.847178

The plain debug app (no test driver) on Windows, for the tests that need what the driven build changes: the real data
folder (`test_data_folder_move.py`) and a real quit (`test_shutdown.py`). Built into `target/e2e` by the `program`
fixture (`conftest.py`), started with APPDATA and LOCALAPPDATA in a scratch folder under %PUBLIC%, minimised and never
activated, its page read over WebView2's debugging port.

The start-up leader check goes to a proxy nobody answers, so nothing is fetched (a source build never checks for
updates): a closed port by default, or the test's own listener. http://, since ureq without its socks feature ignores a
socks5h:// proxy and connects directly.
"""

import ctypes
import logging
import os
import shutil
import subprocess
import sys
import time
import urllib.request
from collections.abc import Generator
from contextlib import contextmanager
from ctypes import wintypes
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
TH32CS_SNAPPROCESS = 0x0002
PROCESS_TERMINATE = 0x0001
ERROR_INVALID_PARAMETER = 87


class _ProcessEntry(ctypes.Structure):
    """PROCESSENTRY32W, as Toolhelp32 fills it for each process."""

    _fields_ = [
        ("dwSize", wintypes.DWORD),
        ("cntUsage", wintypes.DWORD),
        ("th32ProcessID", wintypes.DWORD),
        ("th32DefaultHeapID", ctypes.c_size_t),
        ("th32ModuleID", wintypes.DWORD),
        ("cntThreads", wintypes.DWORD),
        ("th32ParentProcessID", wintypes.DWORD),
        ("pcPriClassBase", wintypes.LONG),
        ("dwFlags", wintypes.DWORD),
        ("szExeFile", wintypes.WCHAR * 260),
    ]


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
def running(
    program: Path, scratch: Path, proxy_port: int | None = None, *, extra: dict[str, str] | None = None
) -> Generator[PlainApp]:
    """The app started on `scratch` with its debugging port open, and `extra` in its environment; killed after, if it
    hasn't quit."""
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
        **(extra or {}),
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
    the app would be left running), ends the app and the processes it started itself, so no run leaves one behind."""
    tree = subprocess.run(["taskkill", "/PID", str(proc.pid), "/T", "/F"], capture_output=True, text=True, check=False)
    try:
        proc.wait(15)
    except subprocess.TimeoutExpired:
        _log.warning(
            "taskkill left the app running (%s): ending its processes directly", tree.stderr.strip() or tree.returncode
        )
        # the app still runs, so its children still name it as their parent: they are listed before it is ended
        children = descendants(proc.pid, process_table())
        for pid in [proc.pid, *children]:
            terminate(pid)
        proc.wait(15)


def process_table() -> list[tuple[int, int]]:
    """(process id, parent's process id) of every running process, from a Toolhelp32 snapshot."""
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    snapshot = kernel32.CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
    if snapshot == ctypes.c_void_p(-1).value:
        raise OSError(ctypes.get_last_error(), "CreateToolhelp32Snapshot failed")
    try:
        entry = _ProcessEntry(dwSize=ctypes.sizeof(_ProcessEntry))
        rows = []
        more = kernel32.Process32FirstW(snapshot, ctypes.byref(entry))
        while more:
            rows.append((entry.th32ProcessID, entry.th32ParentProcessID))
            more = kernel32.Process32NextW(snapshot, ctypes.byref(entry))
        return rows
    finally:
        kernel32.CloseHandle(snapshot)


def descendants(pid: int, table: list[tuple[int, int]]) -> list[int]:
    """The processes below `pid` in the process table (its children, their children, ...), not `pid` itself."""
    children: dict[int, list[int]] = {}
    for child, parent in table:
        children.setdefault(parent, []).append(child)
    found: list[int] = []
    todo = [pid]
    while todo:
        for child in children.get(todo.pop(), []):
            if child != pid and child not in found:
                found.append(child)
                todo.append(child)
    return found


def terminate(pid: int) -> None:
    """Ends one process. One that has already ended is no error (its children may have ended with the app)."""
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.OpenProcess.restype = wintypes.HANDLE
    handle = kernel32.OpenProcess(PROCESS_TERMINATE, False, pid)
    if not handle:
        if ctypes.get_last_error() == ERROR_INVALID_PARAMETER:
            return
        raise OSError(ctypes.get_last_error(), f"OpenProcess failed for {pid}")
    try:
        if not kernel32.TerminateProcess(handle, 1):
            raise OSError(ctypes.get_last_error(), f"TerminateProcess failed for {pid}")
    finally:
        kernel32.CloseHandle(handle)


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
