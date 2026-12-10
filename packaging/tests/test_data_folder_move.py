#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 00:03:18.016781
Revised: 2026/12/10 21:15:21.047166

The Windows data folder's one-time move, in the real app: a Python-era folder (`%APPDATA%\\Your Company\\Timtapper\\
data` with a Python app's database) moves to `%APPDATA%\\Breren\\timtapper\\data` on the first start, and the app
lists its events; WebView2 keeps its own folder in `%LOCALAPPDATA%\\Breren\\timtapper`.

The driven build can't show this (it insists on TIMTAPPER_DATA_DIR, and nothing moves then), so this starts the plain
debug app (`plain_app.py`) and reads its page over WebView2's debugging port.

Marker `rust_windows` (never in a default run). The first run builds for a few minutes.
"""

import re
import shutil
import sqlite3
from contextlib import closing
from pathlib import Path

import pytest

from plain_app import ROOT, running

pytestmark = pytest.mark.rust_windows

FIXTURE = ROOT / "crates" / "platform" / "storage" / "tests" / "fixtures" / "python-0006.db"


def python_era_folder(roaming: Path) -> Path:
    data = roaming / "Your Company" / "Timtapper" / "data"
    data.mkdir(parents=True)
    shutil.copy2(FIXTURE, data / "timtapper.db")
    return data


def event_names(db: Path) -> list[str]:
    """The events in `db`; the connection is closed after (`with` on a connection only commits), so the app can move
    the file."""
    with closing(sqlite3.connect(db)) as connection:
        return sorted(name for (name,) in connection.execute("select name from event"))


def test_a_python_era_folder_moves_on_first_start_and_its_events_are_listed(program, scratch):
    from playwright.sync_api import sync_playwright

    old = python_era_folder(scratch / "Roaming")
    expected = event_names(old / "timtapper.db")
    with running(program, scratch) as app, sync_playwright() as pw:
        browser = pw.chromium.connect_over_cdp(f"http://127.0.0.1:{app.port}")
        page = browser.contexts[0].pages[0]
        page.wait_for_function(f"document.querySelectorAll('.event-tile').length === {len(expected)}")
        shown = sorted(page.locator(".event-tile [data-testid=event-name]").all_inner_texts())
        browser.close()
        log = app.log()
    assert shown == expected
    new = scratch / "Roaming" / "Breren" / "timtapper" / "data"
    assert (new / "timtapper.db").is_file()
    assert not old.exists() and not (scratch / "Roaming" / "Your Company").exists()
    assert (scratch / "Local" / "Breren" / "timtapper" / "EBWebView").is_dir(), "WebView2's folder is Breren's"
    assert not (scratch / "Local" / "timtapper").exists(), "nothing in Dioxus's default folder"
    assert "data folder moved" in log, log[-2000:]
    assert re.search(r"^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d \[INFO    \] timtapper\.", log, re.MULTILINE), log[-2000:]
    assert "[DEBUG   ]" in log, "LOG_LEVEL=debug shows debug lines"
    assert "Error reading the log directory" not in log, "the logs folder is made before the appender looks in it"
    (log_file,) = (new / "logs").glob("timtapper.*.log")
    assert "data folder moved" in log_file.read_text(encoding="utf-8"), "the lines before the file opened went in"


def held_exclusively(path: Path):
    """`path` opened with no sharing at all, as another program holding it would: neither a rename of its folder nor
    a copy of it can happen while the handle is open. Returns a function that lets go."""
    import ctypes
    from ctypes import wintypes

    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.CreateFileW.restype = wintypes.HANDLE
    kernel32.CreateFileW.argtypes = [
        wintypes.LPCWSTR,
        wintypes.DWORD,
        wintypes.DWORD,
        ctypes.c_void_p,
        wintypes.DWORD,
        wintypes.DWORD,
        wintypes.HANDLE,
    ]
    generic_read, no_sharing, open_existing = 0x80000000, 0, 3
    handle = kernel32.CreateFileW(str(path), generic_read, no_sharing, None, open_existing, 0, None)
    if handle == wintypes.HANDLE(-1).value:
        raise OSError(ctypes.get_last_error(), f"couldn't hold {path}")
    return lambda: kernel32.CloseHandle(handle)


def test_a_move_that_fails_leaves_the_old_folder_in_use_and_says_so(program, scratch):
    from playwright.sync_api import sync_playwright

    old = python_era_folder(scratch / "Roaming")
    expected = event_names(old / "timtapper.db")
    (old / "held.bin").write_bytes(b"open in another program")
    release = held_exclusively(old / "held.bin")
    try:
        with running(program, scratch) as app, sync_playwright() as pw:
            browser = pw.chromium.connect_over_cdp(f"http://127.0.0.1:{app.port}")
            page = browser.contexts[0].pages[0]
            notice = page.locator("[data-testid=notice-error]")
            notice.wait_for(timeout=30_000)
            said = notice.inner_text()
            page.wait_for_function(f"document.querySelectorAll('.event-tile').length === {len(expected)}")
            browser.close()
            log = app.log()
    finally:
        release()
    # in the system's language: what it names is the same in every one
    new = scratch / "Roaming" / "Breren" / "timtapper" / "data"
    assert str(new) in said and str(old) in said and "held.bin" in said, said
    assert (old / "timtapper.db").is_file(), "the old folder is whole"
    assert not (scratch / "Roaming" / "Breren").exists(), "no partial new folder, nor its new parents"
    assert "data folder not moved" in log, log[-2000:]
