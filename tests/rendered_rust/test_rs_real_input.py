#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.916247
Revised: 2026/12/25 00:04:32.276561

The opt-in `desktop_real` group: what only real input proves, on Windows. The app's window is shown
(TIMTAPPER_SHOW_TEST_WINDOW=1) and the system's own mouse and keyboard (SendInput) click and type into it, so
these take over the pointer and keyboard while they run: never part of a default run.
"""

import ctypes
import sys
import time
from ctypes import wintypes

import pytest

from rs_win_dialog import close_dialog, skip_if_dialogs_are_replaced

pytestmark = [pytest.mark.desktop_real]

if sys.platform == "win32":  # collected (and deselected) on the Linux CI too
    user32 = ctypes.WinDLL("user32", use_last_error=True)
INPUT_MOUSE, INPUT_KEYBOARD = 0, 1
MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP = 0x0002, 0x0004
KEYEVENTF_UNICODE, KEYEVENTF_KEYUP = 0x0004, 0x0002


class MOUSEINPUT(ctypes.Structure):
    _fields_ = [
        ("dx", wintypes.LONG),
        ("dy", wintypes.LONG),
        ("mouseData", wintypes.DWORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", ctypes.c_size_t),
    ]


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [
        ("wVk", wintypes.WORD),
        ("wScan", wintypes.WORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", ctypes.c_size_t),
    ]


class INPUT(ctypes.Structure):
    class _U(ctypes.Union):
        _fields_ = [("mi", MOUSEINPUT), ("ki", KEYBDINPUT), ("pad", ctypes.c_byte * 32)]

    _anonymous_ = ("u",)
    _fields_ = [("type", wintypes.DWORD), ("u", _U)]


def send(*inputs: INPUT) -> None:
    array = (INPUT * len(inputs))(*inputs)
    if user32.SendInput(len(inputs), array, ctypes.sizeof(INPUT)) != len(inputs):
        raise ctypes.WinError(ctypes.get_last_error())


def window_of(pid: int) -> int:
    found = []
    proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def visit(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        title = ctypes.create_unicode_buffer(64)
        user32.GetWindowTextW(hwnd, title, len(title))
        # the app's own window: tao's untitled event window is visible too, and since the app window shows only once
        # the page has painted, it can come first in the z-order
        if owner.value == pid and user32.IsWindowVisible(hwnd) and title.value == "timtapper":
            found.append(hwnd)
        return True

    user32.EnumWindows(proc(visit), 0)
    if not found:
        raise AssertionError("the app shows no window")
    return found[0]


def real_click(app, hwnd: int, testid: str) -> None:
    box = app.page.locator(f"[data-testid='{testid}']").first.bounding_box()
    ratio = app.page.evaluate("devicePixelRatio")
    point = wintypes.POINT(int((box["x"] + box["width"] / 2) * ratio), int((box["y"] + box["height"] / 2) * ratio))
    user32.ClientToScreen(hwnd, ctypes.byref(point))
    user32.SetForegroundWindow(hwnd)
    user32.SetCursorPos(point.x, point.y)
    down, up = INPUT(type=INPUT_MOUSE), INPUT(type=INPUT_MOUSE)
    down.mi.dwFlags, up.mi.dwFlags = MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP
    send(down, up)
    time.sleep(0.3)


def real_type(text: str) -> None:
    for char in text:
        down, up = INPUT(type=INPUT_KEYBOARD), INPUT(type=INPUT_KEYBOARD)
        down.ki.wScan = up.ki.wScan = ord(char)
        down.ki.dwFlags, up.ki.dwFlags = KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
        send(down, up)
    time.sleep(0.3)


@pytest.fixture(scope="module")
def visible_app(driver_playwright, tmp_path_factory):
    from rs_windows import WindowsTarget

    app = WindowsTarget(driver_playwright, tmp_path_factory.mktemp("real"), shown=True)
    yield app
    app.quit()


def test_a_real_click_switches_the_tab(visible_app):
    visible_app.call("appearance", lang="en", mode="dark", theme="gruvbox")
    visible_app.call("reset")
    hwnd = window_of(visible_app.proc.pid)
    real_click(visible_app, hwnd, "nav-stats")
    visible_app.wait_state(lambda s: s["screen"] == "/stats")


def test_real_typing_reaches_the_search(visible_app):
    visible_app.call("reset")
    visible_app.wait_state(lambda s: s["screen"] == "/events")
    hwnd = window_of(visible_app.proc.pid)
    real_click(visible_app, hwnd, "event-search")
    real_type("Thursday")
    assert (
        visible_app.page.locator(
            "[data-testid=event-search] input, input[data-testid=event-search]"
        ).first.input_value()
        == "Thursday"
    )


def test_share_opens_the_save_dialog(visible_app):
    skip_if_dialogs_are_replaced()
    visible_app.call("reset")
    newest = visible_app.wait_state(lambda s: s["screen"] == "/events")["events"][0]["id"]
    visible_app.go(f"/event/{newest}")
    visible_app.call("real_share", on=True)
    try:
        visible_app.tap("share")
        close_dialog(visible_app.proc.pid)  # cancelled: nothing saved, nothing said
    finally:
        visible_app.call("real_share", on=False)
