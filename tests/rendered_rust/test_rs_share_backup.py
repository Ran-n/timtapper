#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:17:38.893920
Revised: 2026/12/25 18:00:04.533511

Sharing, backups and coming back: every share card is drawn and handed over, a backup goes out and comes back in,
and the app reopens as it was left. The cases of the Python app's tests/ui/test_stats_settings.py and
tests/rendered/test_rendered_event.py's share case, on every target.
"""

import base64
import re

import pytest

from rs_checks import choose

pytestmark = pytest.mark.regression


def shared_after(app, testid):
    """Taps `testid` and returns the file it shared (drawn off the UI's turn, so waited for)."""
    before = len(app.call("shared"))
    app.tap(testid)
    for _ in range(100):
        shared = app.call("shared")
        if len(shared) > before:
            return shared[-1], len(shared) - 1
        app.page.wait_for_timeout(100)
    raise AssertionError(f"{testid} shared nothing")


@pytest.mark.parametrize(
    ("route", "button", "name"),
    [
        ("/event/{newest}", "share", "timtapper-store-championship.png"),
        ("/stats", "share-summary", r"timtapper-.*\.png"),
        ("/stats", "share-matchups", r"timtapper-.*\.png"),
    ],
)
def test_every_card_is_drawn_and_shared(shown, route, button, name):
    shown.show(route)
    if button == "share-matchups":
        shown.tap("stats-view-matchups")
    shared, index = shared_after(shown, button)
    assert re.fullmatch(name, shared["name"]) and shared["size"] > 10_000, shared
    png = base64.b64decode(shown.call("shared_file", index=index))
    assert png.startswith(b"\x89PNG\r\n\x1a\n")


def test_the_card_reaches_the_platforms_own_share(shown):
    """The web downloads it; Android opens its share sheet. (Windows' save dialog shows on screen: desktop_real.)"""
    if shown.name == "windows":
        pytest.skip("the save dialog would show on screen: tests/rendered_rust/test_rs_real_input.py")
    shown.show("/event/{newest}")
    shown.call("real_share", on=True)
    try:
        if shown.name == "web":
            with shown.page.expect_download() as download:
                shown.tap("share")
            assert download.value.suggested_filename == "timtapper-store-championship.png"
        else:
            share_through_androids_sheet(shown)
    finally:
        shown.call("real_share", on=False)


def share_through_androids_sheet(shown) -> None:
    """Share opens Android's share sheet (its chooser), which the back key then closes, not the app."""
    shown.tap("share")
    for _ in range(50):
        if "ChooserActivity" in shown.phone.top_activity():
            break
        shown.page.wait_for_timeout(200)
    assert "ChooserActivity" in shown.phone.top_activity()
    shown.phone.keys("back")


def test_a_backup_goes_out_and_comes_back_in(shown):
    shown.show("/settings")
    backup, index = shared_after(shown, "export")
    assert backup["name"].endswith(".json"), backup
    data = base64.b64decode(shown.call("shared_file", index=index))
    shown.call("clear")
    shown.wait_state(lambda s: not s["events"])
    shown.pick_file("import", backup["name"], data)
    # the confirmation, or the alert of an import that failed: the test then says what the app said
    shown.page.wait_for_selector("[data-testid=confirm], [role=alert]")
    alerts = shown.page.locator("[role=alert]").all_inner_texts()
    assert shown.page.locator("[data-testid=confirm]").count() == 1, f"no confirmation; the app said {alerts}"
    shown.tap("confirm-yes")
    state = shown.wait_state(lambda s: len(s["events"]) == 5)
    assert [e["name"] for e in state["events"]][0] == "Store championship"


def test_the_app_reopens_as_it_was_left(shown):
    shown.show("/settings")
    choose(shown, "language", "gl")
    shown.tap("theme-nord")
    shown.tap("mode-dark")
    shown.tap("nav-stats")
    shown.wait_state(lambda s: s["screen"] == "/stats" and s["lang"] == "gl")
    shown.restart()
    state = shown.wait_state(lambda s: s["screen"] == "/stats")
    assert (state["lang"], state["theme"], state["mode"]) == ("gl", "nord", "dark"), state
