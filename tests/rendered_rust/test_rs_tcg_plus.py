#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 17:10:00.000000
Revised: 2026/12/27 06:08:13.425784

Bandai TCG+ as rendered (TODO 46), against a local fake of TCG+ (fake_tcg_plus.py), never the real site: the From
TCG+ list (imported or not, the kept list offline), one event imported with its TCG+ tags, rounds and standings, a run
stopped by a block and resumed, and a user's edit that drops its tag and survives the event's next reading. The account
and the sign-out are in test_rs_tcg_plus_account.py; the live notices in test_rs_tcg_plus_live.py.
"""

import pytest
from fake_tcg_plus_answers import default_answer
from playwright.sync_api import expect
from tcg_plus_support import (
    BLOCKED,
    PLAYED,
    RESULTS,
    TITLES,
    check,
    check_on_a_fixed_day,
    import_row,
    open_event,
    open_list,
    reopen,
    row_for,
    sign_in,
    stored_id,
    wait_for_count,
)

pytestmark = pytest.mark.snapshot


def test_from_tcg_plus_lists_the_events_and_marks_the_imported_one(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    rows = open_list(tcg)
    rows.first.wait_for(state="visible")
    assert rows.count() == 3, rows.count()
    assert rows.locator("[data-testid=tcg-plus-state]").all_text_contents() == ["Not imported"] * 3
    check(tcg, "tcg-plus-list-not-imported-dark", tmp_path)
    import_row(tcg, PLAYED)
    assert row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-state]").inner_text() == "Imported"
    check(tcg, "tcg-plus-list-imported-dark", tmp_path)


def test_importing_one_event_gives_its_rounds_tags_and_standings(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))
    event = tcg.event(stored_id(tcg))
    assert event["name"] == TITLES[PLAYED], event
    assert tcg.page.locator("[data-testid=tcg-tag]").count() > 0
    assert tcg.page.locator("[data-testid=leader-to-fill]").count() > 0
    tcg.page.locator("[data-testid=standings-toggle]").click()
    tcg.page.wait_for_selector("[data-testid=standings-table]")
    tcg.tap("standings-all")
    check(tcg, "tcg-plus-event-standings-dark", tmp_path)


def test_a_tap_on_a_round_shows_its_standings_at_once(tcg, fake):
    # imported with the table after round 3, then refreshed with the one after the last round: two tables are kept
    path = f"/api/user/event/{PLAYED}/standing"
    earlier = default_answer(path, {})
    earlier["success"]["event"]["round_no"] = 3
    fake.answer_with(path, earlier)
    fake.start_on(PLAYED, f"{tcg.today()} 10:00:00")
    fake.hold(RESULTS.format(PLAYED))  # still running: it is read again every few minutes, and when it is opened
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    del fake.overrides[path]
    read = fake.calls.count(path)
    open_event(tcg)
    wait_for_count(lambda: fake.calls.count(path), read + 1, timeout=20)
    open_list(tcg)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))
    tcg.page.locator("[data-testid=standings-toggle]").click()
    table = tcg.page.locator("[data-testid=standings-table]")
    third = tcg.page.locator("[data-testid=standings-round-3]")
    expect(third).to_have_attribute("aria-current", "false")
    expect(table).not_to_have_attribute("data-round", "3")
    third.click()
    expect(table).to_have_attribute("data-round", "3")
    expect(third).to_have_attribute("aria-current", "true")


def test_a_past_event_imported_with_no_names_gets_them_by_itself(tcg, fake):
    """What an import before 2.7.0 left: every row of the standings nameless. Nothing is tapped: the next start reads
    the event again."""
    path = f"/api/user/event/{PLAYED}/standing"
    nameless = default_answer(path, {})
    for row in nameless["success"]["event"]["rankings"]:
        row["display_name"] = ""
        row["users"] = [{"player_name": None, "membership_number": None}]
    fake.answer_with(path, nameless)
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))
    tcg.page.locator("[data-testid=standings-toggle]").click()
    table = tcg.page.locator("[data-testid=standings-table]")
    expect(table).to_contain_text("Hidden player")
    assert not tcg.page.locator("[data-testid=tcg-plus-refresh]").count()
    del fake.overrides[path]
    event_id = stored_id(tcg)
    tcg.call("forget_reading_since")
    tcg.restart()
    tcg.go(f"/event/{event_id}")
    table = tcg.page.locator("[data-testid=standings-table]")  # the restart gave the app a new page
    if not table.count():
        tcg.page.locator("[data-testid=standings-toggle]").click()
    expect(table).to_contain_text("Player A", timeout=30_000)


def test_a_single_import_keeps_the_list_and_makes_no_second_listing(tcg, fake, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    listings_before = sum("my/event" in call for call in fake.calls)
    import_row(tcg, PLAYED)
    # the row turned in place: the list is still all three rows, and reading it again was not needed
    assert tcg.page.locator("[data-testid=tcg-plus-row]").count() == 3
    assert sum("my/event" in call for call in fake.calls) == listings_before, fake.calls
    check(tcg, "tcg-plus-single-import-dark", tmp_path)


def test_import_all_stops_at_a_block_and_resume_finishes(tcg, fake, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    # the block goes on once the listing is read: its own reads of the event must not take the block
    tcg.page.wait_for_function("() => document.querySelectorAll('[data-testid=tcg-plus-row]').length === 3")
    tcg.page.wait_for_function("() => !/Updating…|Loading your events/.test(document.body.innerText)")
    fake.block(f"/api/user/event/{BLOCKED}", times=1)
    tcg.tap("tcg-plus-import-all")
    tcg.page.wait_for_selector("[data-testid=tcg-plus-resume]")
    check(tcg, "tcg-plus-stopped-dark", tmp_path)
    tcg.tap("tcg-plus-resume")
    # the run is over when all three rows read Imported (an empty listing would pass `every` on its own)
    tcg.page.wait_for_function(
        "() => document.querySelectorAll('[data-testid=tcg-plus-row]').length === 3 && "
        "[...document.querySelectorAll('[data-testid=tcg-plus-state]')].every(s => s.textContent === 'Imported') && "
        "!document.querySelector('[data-testid=tcg-plus-cancel]')"
    )
    assert not tcg.page.locator("[data-testid=tcg-plus-resume]").count()
    assert fake.calls.count(f"/api/user/event/{BLOCKED}") >= 2, fake.calls
    # the list is read again at the end of the run; its line goes once it has been
    tcg.page.wait_for_function("() => !document.body.innerText.includes('Updating…')")
    check(tcg, "tcg-plus-finished-dark", tmp_path)


def test_a_users_edit_drops_its_tag_and_survives_the_next_reading(tcg, fake, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    fake.start_on(PLAYED, f"{tcg.today()} 10:00:00")
    fake.hold(RESULTS.format(PLAYED))
    open_list(tcg)
    import_row(tcg, PLAYED)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))
    event_id = stored_id(tcg)
    tags = tcg.page.locator("[data-testid=tcg-tag]").count()
    field = tcg.page.locator("[data-testid=name] input").first
    field.fill("Store champs")
    field.blur()
    tcg.settle()
    # the edit is stored and drawn a moment later (the platform answers it on its own schedule)
    expect(tcg.page.locator("[data-testid=tcg-tag]")).to_have_count(tags - 1)
    read = fake.calls.count(f"/api/user/event/{PLAYED}")
    reopen(tcg, event_id)
    wait_for_count(lambda: fake.calls.count(f"/api/user/event/{PLAYED}"), read + 1, timeout=20)
    open_list(tcg)
    tcg.page.wait_for_function("() => document.querySelectorAll('[data-testid=tcg-plus-row]').length === 3")
    tcg.page.wait_for_function("() => !document.body.innerText.includes('Loading your events')")
    tcg.settle()
    assert tcg.event(event_id)["name"] == "Store champs"
    check_on_a_fixed_day(tcg, "tcg-plus-edited-dark", tmp_path)


@pytest.mark.parametrize("mode", ["dark", "light"])
def test_the_standings_table_shows_the_players_names(tcg, mode, tmp_path):
    tcg.show("/settings", mode=mode)
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))
    tcg.page.locator("[data-testid=standings-toggle]").click()
    tcg.page.wait_for_selector("[data-testid=standings-table]")
    names = tcg.page.locator(".standings-name").all_text_contents()
    # one-player rows arrive with an empty team name: each row must still say who it is (or that it is hidden)
    assert names and all(name.strip() for name in names), names
    assert "Player A" in names, names
    check(tcg, f"tcg-plus-standings-names-{mode}", tmp_path)


def test_the_kept_list_shows_offline_with_its_time_and_a_refused_refresh_keeps_it(tcg, fake, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    rows = open_list(tcg)
    rows.first.wait_for(state="visible")
    # the list is kept by this visit; TCG+ now refuses both tabs (the firewall page), so the next open is offline
    fake.block("/api/user/my/event", times=2)
    tcg.go("/settings")
    open_list(tcg)
    # the kept rows are on screen at once; the refresh is refused and says why, without clearing them
    tcg.page.wait_for_selector("[data-testid=tcg-plus-error]")
    assert tcg.page.locator("[data-testid=tcg-plus-row]").count() == 3
    assert tcg.page.locator("[data-testid=tcg-plus-updated]").count() == 1
    check(tcg, "tcg-plus-kept-offline-dark", tmp_path)
