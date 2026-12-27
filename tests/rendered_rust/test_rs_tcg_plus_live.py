#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 21:22:18.125703
Revised: 2026/12/27 06:08:13.492645

The live notices of a running Bandai TCG+ event (TODO 46), as rendered on Windows and Android against the fake: a round
paired and the end are told in the app; a system notice goes out only when the app isn't in front, once each (the
driver's recorded notices, or the platform's own on Android with `notice_real`); the first followed running event
asks for the notification permission (Android), refused and allowed through the system's dialog.
"""

import re

import pytest
from tcg_plus_support import (
    PAIRED,
    PLAYED,
    RESULTS,
    answer_permission_dialog,
    import_row,
    import_running_event,
    notice_lines,
    only_android,
    open_event,
    open_list,
    permission_granted,
    reopen,
    sign_in,
    told_in_app,
    wait_for_count,
    wait_for_system_notification,
)

pytestmark = pytest.mark.snapshot


def test_live_notices_in_the_app_always_and_by_the_system_only_out_of_front(tcg, fake):
    tcg.show("/settings")
    sign_in(tcg)
    # today's event, running: its final results are not out, and its round 5 is paired
    fake.start_on(PLAYED, f"{tcg.today()} 10:00:00")
    fake.hold(RESULTS.format(PLAYED))
    open_list(tcg)
    import_row(tcg, PLAYED)
    tcg.call("front", on=True)
    fake.set_pairing(PLAYED, 5, opponent="Player B", table=12)
    event_id = open_event(tcg)
    told_in_app(tcg, PAIRED.format(5))
    assert tcg.call("notices") == [], "the app is in front: the notice is in the app only"
    # out of front: the next round is told in the app and once by the system
    tcg.call("front", on=False)
    fake.set_pairing(PLAYED, 6, opponent="Player C", table=3)
    reopen(tcg, event_id)
    told_in_app(tcg, PAIRED.format(6))
    told = tcg.call("notices")
    assert [notice["channel"] for notice in told] == ["Live events"], told
    assert PAIRED.format(6) in told[0]["body"], told
    # the event is over: its end is told once, in the app and by the system (out of front)
    fake.release(RESULTS.format(PLAYED))
    reopen(tcg, event_id)
    told_in_app(tcg, "you finished #")
    told = tcg.call("notices")
    assert len(told) == 2 and re.search(r"you finished #\d+ of \d+", told[1]["body"]), told


def revoke_and_restart(app) -> None:
    """Takes the permission away; Android stops the app's process then, so the app starts again on its data."""
    app.set_notification_permission(False)
    app.restart()


def wait_for_ask(app) -> None:
    """The live watch asks once it runs. It starts as a task of its own after the event screen has shown, so the ask
    comes a moment after `open_event` returns: waits for that ask (a state), and says what the app logged when none
    came."""
    try:
        wait_for_count(lambda: app.call("permission_asks"), 1, timeout=20)
    except AssertionError as error:
        raise AssertionError(f"{error}; the app's notice log: {notice_lines(app)}") from error


def test_the_first_followed_running_event_asks_for_the_permission(tcg, fake):
    only_android(tcg)
    revoke_and_restart(tcg)
    import_running_event(tcg, fake)
    event_id = open_event(tcg)
    wait_for_ask(tcg)
    assert tcg.call("permission_asks") == 1, "the first running event asks once"
    answer_permission_dialog(tcg, allow=False)  # the system's dialog, refused
    assert not permission_granted(tcg)
    tcg.go("/settings")
    tcg.page.wait_for_selector("[data-testid=tcg-plus-notices-blocked]")
    # asked again the next time a running event is followed, and allowed this time
    revoke_and_restart(tcg)
    reopen(tcg, event_id)
    assert tcg.call("permission_asks") == 1
    answer_permission_dialog(tcg, allow=True)
    assert permission_granted(tcg)
    tcg.go("/settings")
    assert tcg.page.locator("[data-testid=tcg-plus-notices-blocked]").count() == 0


def test_a_live_notice_is_posted_to_the_system_on_android(tcg, fake):
    only_android(tcg)
    import_running_event(tcg, fake)
    tcg.call("front", on=False)
    tcg.call("notice_real", on=True)
    try:
        fake.set_pairing(PLAYED, 6, opponent="Player C", table=3)
        open_event(tcg)  # the only live check: the round is told once, in the app and by the system
        told_in_app(tcg, PAIRED.format(6))
        record = wait_for_system_notification(tcg, PAIRED.format(6))
        assert "Live events" in record, record
    finally:
        tcg.call("notice_real", on=False)


def test_a_round_paired_while_the_stats_tab_is_open_is_told_in_the_app(tcg, fake):
    """Following needs no event screen: the running event is checked every three minutes from the Stats tab too, so
    the round pairs and is told within the first check's wait (the app's own cadence, not a fake clock)."""
    import_running_event(tcg, fake)
    tcg.call("front", on=True)
    tcg.go("/stats")
    fake.set_pairing(PLAYED, 1, opponent="Player B", table=1)
    # room for one lost call: on a busy PC the fake once took over the app's 20 s, and the next check is 3 min later
    tcg.wait_state(lambda s: PAIRED.format(1) in (s.get("notice") or ""), timeout=400)
    assert tcg.call("notices") == [], "the app is in front: the notice is in the app only"
