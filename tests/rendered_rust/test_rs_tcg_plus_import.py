#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 09:10:00.000000
Revised: 2026/12/25 00:18:17.470801

Bandai TCG+ imports and the kept list as rendered (TODO 34, 35, 36, 45, 57), against the fake: a listing refused for the
run's own stop points at the run instead of going blank; an imported event keeps its set, which the Events filter
offers; a long opponent name leads its round; the kept list pages older events to its end. The shared fixtures are in
test_rs_tcg_plus.py's neighbours (tcg_plus_support.py, tcg_plus_fixtures.py).
"""

import json

import pytest
from fake_tcg_plus_answers import fixture_json, long_history
from tcg_plus_support import (
    BLOCKED,
    ENTERED,
    PLAYED,
    TITLES,
    check,
    import_row,
    open_event,
    open_list,
    row_for,
    sign_in,
)

pytestmark = pytest.mark.snapshot

# a fake opponent with a name too long for one line of a round's title (the fixture's "Player B" is renamed to it)
LONG_NAME = "Fake Opponent With A Deliberately Long Display Name"
# past events the fake keeps: more than two pages of the kept list (a page is 20)
PAST_EVENTS = 50


def test_a_listing_refused_while_the_run_is_stopped_keeps_the_rows_and_says_why(tcg, fake, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    tcg.page.wait_for_function("() => document.querySelectorAll('[data-testid=tcg-plus-row]').length === 3")
    fake.block(f"/api/user/event/{BLOCKED}", times=1)
    tcg.tap("tcg-plus-import-all")
    tcg.page.wait_for_selector("[data-testid=tcg-plus-resume]")
    # the listing is refused for the same reason the run stopped: the kept rows stay on screen and the line says why
    fake.block("/api/user/my/event", times=1)
    tcg.go("/tcg-plus")
    tcg.page.wait_for_selector("[data-testid=tcg-plus-error]")
    assert tcg.page.locator("[data-testid=tcg-plus-row]").count() == 3, "the kept rows are not blanked"
    assert tcg.page.locator("[data-testid=tcg-plus-resume]").count() == 1, "the run's bar still offers Resume"
    check(tcg, "tcg-plus-refused-while-stopped-dark", tmp_path)


def test_an_imported_event_keeps_its_set_and_the_events_filter_offers_it(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    event_id = open_event(tcg)
    set_code = tcg.event(event_id)["set"]
    assert set_code, "the imported event carries its set"
    tcg.go("/events")
    tcg.tap("event-filter-toggle")
    tcg.page.wait_for_selector("[data-testid=filter-dropdowns]")
    tcg.page.locator("[data-testid=filter-set]").click()
    options = tcg.page.locator("[data-testid^=filter-set-option-]").all()
    values = [option.get_attribute("data-testid") for option in options]
    assert f"filter-set-option-{set_code}" in values, values
    check(tcg, "events-set-filter-dark", tmp_path)


def show_first_round(tcg) -> None:
    """Puts round 1 in the middle of the window, once the page has settled: opening the event or resizing the window
    moves the scroll by itself, and the picture then depended on which came last."""
    tcg.settle()
    tcg.page.locator("[data-testid=round-1]").evaluate("round => round.scrollIntoView({block: 'center'})")
    tcg.settle()


def test_a_long_opponent_name_leads_the_round_and_wraps_whole(tcg, fake, tmp_path):
    body = fixture_json("history_swiss.json")
    body = json.loads(json.dumps(body).replace("Player B", LONG_NAME))
    fake.answer_with(f"/api/user/event/{PLAYED}/history", body)
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    open_event(tcg)
    show_first_round(tcg)
    assert LONG_NAME in tcg.page.locator("[data-testid=round-1] [data-testid=opponent-name]").first.inner_text()
    check(tcg, "tcg-plus-event-long-name-dark", tmp_path)
    tcg.resize(360)
    show_first_round(tcg)
    check(tcg, "tcg-plus-event-long-name-dark-narrow", tmp_path)


def test_the_kept_list_reads_older_events_to_its_end(tcg, fake, tmp_path):
    fake.answer_with("/api/user/my/event", long_history(PAST_EVENTS))
    tcg.show("/settings")
    sign_in(tcg)
    rows = open_list(tcg)
    rows.first.wait_for(state="visible")
    end = tcg.page.locator("[data-testid=tcg-plus-end]")
    # the sentinel below the list loads the next page as it comes into view, until TCG+'s total is reached
    for _ in range(10):
        if end.count():
            break
        tcg.page.locator("[data-testid=tcg-plus-older-sentinel]").scroll_into_view_if_needed()
        tcg.settle()
    end.wait_for(state="visible")
    assert rows.count() >= PAST_EVENTS, rows.count()
    tcg.page.locator("[data-testid=tcg-plus-end]").scroll_into_view_if_needed()
    check(tcg, "tcg-plus-kept-end-dark", tmp_path)


def test_a_long_series_title_is_listed_and_kept_under_its_short_name(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    row = row_for(tcg, ENTERED)
    assert "ONE PIECE" not in row.inner_text(), row.inner_text()
    check(tcg, "tcg-plus-list-short-names-dark", tmp_path)
    import_row(tcg, ENTERED)
    tcg.go("/events")
    names = tcg.page.locator("[data-testid=event-name]").all_text_contents()
    assert TITLES[ENTERED] in names, names
    assert not any("ONE PIECE" in name for name in names), names
    check(tcg, "events-short-names-dark", tmp_path)
