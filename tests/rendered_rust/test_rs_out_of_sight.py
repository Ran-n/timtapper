#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/27 01:46:20.917132
Revised: 2026/12/27 06:50:20.251698

An import and a live event go on while the app is out of sight (Android): the person opens other apps, or turns the
screen off, and the app stays in Recents. Regression: Android freezes an app some seconds after others took its place,
so an import stopped until the app was opened again. What the app does is read from the fake TCG+'s calls and the
system's own lists, never through the page.
"""

import time

import pytest
from tcg_plus_support import (
    PAIRED,
    PLAYED,
    RESULTS,
    import_running_event,
    only_android,
    open_event,
    open_list,
    sign_in,
    wait_for_count,
    wait_for_system_notification,
)

from rs_android import PACKAGE

pytestmark = pytest.mark.snapshot


@pytest.fixture(autouse=True)
def android(shown) -> None:
    """Before `tcg`: a test skipped once that had started left its clean-up with no TCG+ call to check."""
    only_android(shown)


def leave(app) -> None:
    """Home, then two other apps: the app stays in Recents, behind them, where Android freezes it after ten seconds.
    The developer tools let go of the page first, as on a person's phone; `reopen` attaches them again."""
    app.detach()
    app.phone.shell("input", "keyevent", "KEYCODE_HOME")
    for other in ("android.settings.SETTINGS", "android.intent.action.DIAL"):
        time.sleep(1.5)
        app.phone.shell("am", "start", "-a", other)
    time.sleep(1.5)
    assert PACKAGE not in app.phone.top_activity()


def service_running(app) -> bool:
    return "KeepRunning" in app.phone.shell("dumpsys", "activity", "services", PACKAGE)


def wait_for_service(app, running: bool) -> None:
    wait_for_count(lambda: int(service_running(app) == running), 1, timeout=25)


def test_import_all_goes_on_after_the_person_leaves(tcg, fake):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    tcg.page.wait_for_function("() => document.querySelectorAll('[data-testid=tcg-plus-row]').length === 3")
    fake.answer_events_in(15)  # the third event is asked for half a minute in, long after the freeze
    tcg.tap("tcg-plus-import-all")
    wait_for_count(lambda: len(fake.asked), 1)
    wait_for_service(tcg, running=True)
    leave(tcg)
    try:
        wait_for_count(lambda: len(fake.asked), 3, timeout=45)
        wait_for_service(tcg, running=False)
        assert PACKAGE not in tcg.phone.top_activity()
    finally:
        fake.answer_events_in(0)
        tcg.reopen()
    open_list(tcg)
    tcg.page.wait_for_function("() => document.querySelectorAll('[data-testid=tcg-plus-open]').length === 3")


def test_a_round_is_told_while_the_screen_is_off(tcg, fake):
    """The app's own cadence, three minutes, without the driver's `front` switch: the app knows it is out of sight,
    so the round is told by the system."""
    import_running_event(tcg, fake)
    tcg.set_notification_permission(True)
    tcg.call("notice_real", on=True)
    try:
        open_event(tcg)
        wait_for_service(tcg, running=True)
        time.sleep(8)  # the check its opening brought forward is over
        leave(tcg)
        tcg.phone.shell("input", "keyevent", "KEYCODE_SLEEP")
        fake.set_pairing(PLAYED, 6, opponent="Player C", table=3)
        wait_for_system_notification(tcg, PAIRED.format(6), timeout=220)
        fake.release(RESULTS.format(PLAYED))
        wait_for_system_notification(tcg, "you finished #", timeout=220)
        wait_for_count(lambda: int(not service_running(tcg)), 1, timeout=220)
    finally:
        tcg.phone.wake()
        tcg.reopen()
        tcg.call("notice_real", on=False)
