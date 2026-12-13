#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 09:14:25.322416
Revised: 2026/12/13 09:18:18.758598

The Windows window is never shown before the page has painted: it opens hidden and the page shows it
(crates/app/timtapper/src/launch.rs, `use_show_when_painted`). 2.0.0 showed it at once, white for half a second
and then empty before the app's first frame.

The plain app (plain_app.py), minimised and never activated as every plain-app test starts it: its window state is
read with IsWindowVisible and its page over WebView2's debugging port, nothing taken from the person at the machine.
"""

import ctypes
import time

import pytest

pytestmark = [pytest.mark.rust_windows, pytest.mark.regression]

PAINTED = "() => document.querySelector('main') !== null"  # the start line or the workspace: the app's own frame


def test_the_window_is_shown_only_once_the_page_has_painted(program, scratch):
    from playwright.sync_api import sync_playwright

    from plain_app import running
    from test_start_time import first_page

    with running(program, scratch) as app, sync_playwright() as pw:
        browser = pw.chromium.connect_over_cdp(f"http://127.0.0.1:{app.port}")
        try:
            page = first_page(browser)
            wait_shown(app.proc.pid)
            # read after the window was seen shown: an empty page here was on screen
            assert page.evaluate(PAINTED), "the window was shown before the page painted"
        finally:
            browser.close()


def wait_shown(pid: int) -> None:
    """Returns as soon as process `pid`'s `timtapper` window is shown (polled every 5 ms)."""
    from plain_app import windows_of

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    deadline = time.monotonic() + 30
    while not any(title == "timtapper" and user32.IsWindowVisible(hwnd) for hwnd, title in windows_of(pid)):
        assert time.monotonic() < deadline, "the window was never shown"
        time.sleep(0.005)
