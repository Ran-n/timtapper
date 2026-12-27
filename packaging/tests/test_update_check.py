#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/27 11:45:47.055071
Revised: 2026/12/27 14:04:12.931040

The update check nobody asks for, in the plain Windows app (no test driver, which never checks by itself) as a release
build that asks a local release server: every start looks for a new version within seconds, whatever the last check
said, and a copy that can't open its data still finds the update from the screen that says so.
"""

import sqlite3
import time
from contextlib import contextmanager
from pathlib import Path

import pytest

import plain_app
from self_update_release import ReleaseServer

pytestmark = [pytest.mark.rust_windows, pytest.mark.regression]

NEW = "99.0.0"
FILE = f"timtapper-{NEW}-windows-x86_64-portable.exe"
OFFER = f"Timtapper {NEW} "  # then "is available." in the language of this computer


@pytest.fixture
def server(tmp_path):
    """A release newer than any, whose files are only names: nothing here downloads them."""
    folder = tmp_path / "release"
    folder.mkdir()
    for name in [FILE, f"{FILE}.b3", f"{FILE}.minisig"]:
        (folder / name).write_text("x")
    release = ReleaseServer(folder, NEW)
    yield release
    release.close()


@pytest.fixture
def playwright():
    from playwright.sync_api import sync_playwright

    with sync_playwright() as pw:
        yield pw


@contextmanager
def opened(playwright, program: Path, scratch: Path, server: ReleaseServer):
    """The app's page, the app started as a release build that asks `server`."""
    extra = {
        "TIMTAPPER_RELEASE_TARGET": "windows-x86_64",
        "TIMTAPPER_UPDATE_SOURCES": server.sources,
        "TIMTAPPER_UPDATE_DIR": str(scratch / "updates"),
        "NO_PROXY": "127.0.0.1",  # the server; everything else still goes to the closed proxy
    }
    with plain_app.running(program, scratch, extra=extra) as app:
        browser = playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{app.port}")
        try:
            yield browser.contexts[0].pages[0]
        finally:
            browser.close()


def data_file(scratch: Path, name: str) -> Path:
    (found,) = [path for path in scratch.rglob(name) if path.is_file()]
    return found


def test_every_start_tells_of_a_new_version_within_seconds(playwright, program, scratch, server):
    for start in [1, 2]:  # the second start comes right after a check that was answered and remembered
        with opened(playwright, program, scratch, server) as page:
            page.locator("[data-testid=nav-events]").wait_for(timeout=30_000)
            shown = time.monotonic()
            page.locator("[data-testid=update-banner]", has_text=OFFER).wait_for(timeout=10_000)
            assert time.monotonic() - shown < 6, "2 s after the start, and the answer is local"
        assert server.requests["/github"] == start


@pytest.mark.parametrize("revision", ["9999", "0001"], ids=["newer", "too-old"])
def test_a_copy_that_cannot_open_its_data_still_finds_the_update(playwright, program, scratch, server, revision):
    with opened(playwright, program, scratch, server) as page:
        page.locator("[data-testid=update-skip]").click()  # the banner of the check at the start
        page.locator("[data-testid=nav-settings]").click()
        page.locator("[data-testid=update-automatic] .switch-track").click()
    database = data_file(scratch, "timtapper.db")
    connection = sqlite3.connect(database)
    with connection:
        connection.execute("UPDATE alembic_version SET version_num = ?", [revision])
    connection.close()
    server.requests.clear()
    with opened(playwright, program, scratch, server) as page:
        page.locator("[data-testid=start-line]").wait_for(timeout=30_000)
        banner = page.locator("[data-testid=update-banner]", has_text=OFFER)
        banner.wait_for(timeout=10_000)  # with the automatic check off and the version skipped
        page.locator("[data-testid=update-hide]").click()
        page.locator("[data-testid=update-check-start]").click()
        deadline = time.monotonic() + 10
        while server.requests.get("/github", 0) < 2:
            assert time.monotonic() < deadline, server.requests
            time.sleep(0.1)
        banner.wait_for(timeout=10_000)  # hidden before, but asked for again
