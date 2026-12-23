#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 17:10:00.000000
Revised: 2026/12/23 06:23:01.526413

Bandai TCG+ as rendered (TODO 46), against a local fake of TCG+ (fake_tcg_plus.py), never the real site: Settings
signed out and in, From TCG+ (imported or not), one event imported with its TCG+ tags, rounds and standings, a run
stopped by a block and resumed, a user's edit that drops its tag and survives a refresh, and a sign-out that keeps the
events. The web build has no TCG+ at all. The live notices are in test_rs_tcg_plus_live.py.
"""

import pytest
from playwright.sync_api import expect
from tcg_plus_support import (
    BLOCKED,
    PLAYED,
    check,
    import_row,
    open_list,
    row_for,
    sign_in,
    stored_id,
    wait_for_count,
)

pytestmark = pytest.mark.snapshot


@pytest.mark.parametrize(
    ("mode", "width", "lang", "label"),
    [
        ("dark", 0, "en", "dark"),
        ("light", 0, "en", "light"),
        ("dark", 360, "es", "dark-narrow-es"),
        ("light", 360, "es", "light-narrow-es"),
    ],
)
def test_settings_section_signed_out_and_signed_in(tcg, mode, width, lang, label, tmp_path):
    tcg.show("/settings", mode=mode, width=width, lang=lang)
    sign_in_button = tcg.page.locator("[data-testid=tcg-plus-sign-in]")
    sign_in_button.wait_for(state="visible")
    sign_in_button.scroll_into_view_if_needed()  # the section, not the page's top, is what the capture shows
    check(tcg, f"tcg-plus-settings-out-{label}", tmp_path)
    sign_in(tcg)
    check(tcg, f"tcg-plus-settings-in-{label}", tmp_path)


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
    assert event["name"] == "Store A", event  # the short name (item 53)
    assert tcg.page.locator("[data-testid=tcg-tag]").count() > 0
    assert tcg.page.locator("[data-testid=leader-to-fill]").count() > 0
    tcg.page.locator("[data-testid=standings-toggle]").click()
    tcg.page.wait_for_selector("[data-testid=standings-table]")
    tcg.tap("standings-all")
    check(tcg, "tcg-plus-event-standings-dark", tmp_path)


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
    check(tcg, "tcg-plus-finished-dark", tmp_path)


def test_a_users_edit_drops_its_tag_and_survives_a_refresh(tcg, fake, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    # Refresh is offered on an event that starts today only
    fake.start_on(PLAYED, f"{tcg.today()} 10:00:00")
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
    open_list(tcg)
    listed = fake.calls.count("/api/user/my/event")
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-refresh]").click()
    # the refresh reads the list again: the picture is taken once it has, with its three rows
    wait_for_count(lambda: fake.calls.count("/api/user/my/event"), listed + 1)
    tcg.page.wait_for_function("() => document.querySelectorAll('[data-testid=tcg-plus-row]').length === 3")
    tcg.page.wait_for_function("() => !document.body.innerText.includes('Loading your events')")
    # today's date is shown as a fixed one in the picture, so the baseline holds on every day
    tcg.page.evaluate(
        "() => document.querySelectorAll('[data-testid=tcg-plus-row]').forEach(row => {"
        " if (row.querySelector('.tag')) row.querySelector('.date').textContent = '2026-12-21'; })"
    )
    tcg.settle()
    assert tcg.event(event_id)["name"] == "Store champs"
    check(tcg, "tcg-plus-edited-dark", tmp_path)


def test_sign_out_keeps_the_imported_events(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))
    event_id = stored_id(tcg)
    tcg.go("/settings")
    tcg.tap("tcg-plus-sign-out")  # asks inline first; the confirmation keeps the imported events
    tcg.page.wait_for_selector("[data-testid=tcg-plus-sign-out-confirm]")
    tcg.tap("tcg-plus-sign-out-confirm")
    tcg.page.wait_for_selector("[data-testid=tcg-plus-sign-in]")
    assert tcg.event(event_id)["name"]
    check(tcg, "tcg-plus-signed-out-kept-dark", tmp_path)


def test_the_web_build_has_no_tcg_plus(shown):
    if shown.name != "web":
        pytest.skip("only the web build hides TCG+")
    shown.show("/settings")
    assert shown.page.locator("[data-testid=tcg-plus-sign-in]").count() == 0
    assert shown.page.locator("[data-testid=tcg-plus-privacy]").count() == 0
    shown.show("/events")
    assert shown.page.locator("[data-testid=tcg-plus-entry]").count() == 0


def test_the_standings_table_shows_the_players_names(tcg, tmp_path):
    tcg.show("/settings")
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
    check(tcg, "tcg-plus-standings-names-dark", tmp_path)


def test_the_remember_switch_is_off_until_turned_on(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    switch = tcg.page.locator("[data-testid=tcg-plus-remember-email] input")
    expect(switch).not_to_be_checked()
    check(tcg, "tcg-plus-remember-off-dark", tmp_path)
    tcg.tap("tcg-plus-remember-email")
    expect(switch).to_be_checked()
    check(tcg, "tcg-plus-remember-on-dark", tmp_path)


def test_the_events_top_bar_shows_the_initial_button_and_the_name_on_the_list(tcg, tmp_path):
    tcg.show("/events")
    entry = tcg.page.locator("[data-testid=tcg-plus-entry]")
    assert entry.count() == 0, "signed out: no entry in the top bar"
    tcg.go("/settings")
    sign_in(tcg)
    tcg.go("/events")
    entry.wait_for(state="visible")
    assert entry.get_attribute("aria-label") == "From TCG+ · Player A", entry.get_attribute("aria-label")
    check(tcg, "tcg-plus-entry-initial-dark", tmp_path)
    entry.click()
    tcg.wait_state(lambda s: s["screen"].startswith("/tcg-plus"))
    assert tcg.page.locator("[data-testid=tcg-plus-who-bar]").inner_text() == "Player A"
    check(tcg, "tcg-plus-screen-name-dark", tmp_path)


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
