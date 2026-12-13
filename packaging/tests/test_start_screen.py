#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 09:14:25.322416
Revised: 2026/12/13 14:22:31.171853

The Windows window is never on screen before the page has painted: it is cloaked when it is built and uncloaked
once the page has painted (crates/app/timtapper/src/start_window.rs). 2.0.0 showed it white, then empty, before the
app's first frame.

The plain app (plain_app.py), minimised and never activated as every plain-app test starts it: its window state is
read with IsWindowVisible and DWM's cloaked flag, and its page over WebView2's debugging port, nothing taken from
the person at the machine.
"""

import ctypes
import time

import pytest

pytestmark = [pytest.mark.rust_windows, pytest.mark.regression]

DWMWA_CLOAKED = 14
PAINTED = "() => document.querySelector('main') !== null"  # the start line or the workspace: the app's own frame


def test_the_window_is_on_screen_only_once_the_page_has_painted(program, scratch):
    from playwright.sync_api import sync_playwright

    from plain_app import running
    from test_start_time import first_page

    with running(program, scratch) as app, sync_playwright() as pw:
        browser = pw.chromium.connect_over_cdp(f"http://127.0.0.1:{app.port}")
        try:
            page = first_page(browser)
            wait_on_screen(app.proc.pid)
            # read after the window was seen on screen: an empty page here was seen
            assert page.evaluate(PAINTED), "the window was on screen before the page painted"
        finally:
            browser.close()


def wait_on_screen(pid: int) -> None:
    """Returns as soon as process `pid`'s `timtapper` window is on screen: shown and not cloaked (polled every 5 ms)."""
    from plain_app import windows_of

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    dwmapi = ctypes.WinDLL("dwmapi")
    deadline = time.monotonic() + 30
    while not any(
        title == "timtapper" and user32.IsWindowVisible(hwnd) and not cloaked(dwmapi, hwnd)
        for hwnd, title in windows_of(pid)
    ):
        assert time.monotonic() < deadline, "the window never came on screen"
        time.sleep(0.005)


def cloaked(dwmapi, hwnd: int) -> bool:
    """Whether DWM keeps window `hwnd` off the screen (DWMWA_CLOAKED)."""
    value = ctypes.c_int()
    dwmapi.DwmGetWindowAttribute(ctypes.c_void_p(hwnd), DWMWA_CLOAKED, ctypes.byref(value), ctypes.sizeof(value))
    return value.value != 0
