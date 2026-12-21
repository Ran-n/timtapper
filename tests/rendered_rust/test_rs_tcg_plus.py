#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 17:10:00.000000
Revised: 2026/12/21 17:10:00.000000

Bandai TCG+ as rendered (TODO 46), against a local fake of TCG+ (fake_tcg_plus.py), never the real site: Settings
signed out and in, From TCG+ (imported or not), one event imported with its TCG+ tags, rounds and standings, a run
stopped by a block and resumed, a user's edit that drops its tag and survives a refresh, and a sign-out that keeps the
events. The web build has no TCG+ at all. The TCG+ flows run on the Windows build: its data folder takes the fake's
address and the driven sign-in (`tcg_plus_driven.txt`, `tcg_plus_vault.txt`); Android's data folder is not reachable
from here yet.
"""

from datetime import datetime

import pytest
from fake_tcg_plus import fake_tcg_plus

from rs_checks import low_contrast, matches_baseline

pytestmark = pytest.mark.snapshot

CONFIG = "tcg_plus_driven.txt"
# the fake's events: 2001 entered (a team event, not played), 1001 and 1002 played (past)
ENTERED, PLAYED, BLOCKED = 2001, 1001, 1002


def check(app, name, tmp_path):
    problems = low_contrast(app.page)
    matches_baseline(app.name, name, app.capture(), out=tmp_path)
    assert not problems, f"{name}: text below 4.5:1: {problems}"


def only_windows(app):
    if app.name != "windows":
        pytest.skip("the TCG+ flows run on the Windows build (its data folder takes the fake's address)")


@pytest.fixture
def fake():
    """A fake TCG+ for the test; its problems (a call TCG+ would refuse, a path it doesn't know) fail the test."""
    with fake_tcg_plus() as server:
        yield server
        assert not server.problems, server.problems


@pytest.fixture
def tcg(shown, fake):
    """The Windows app pointed at the fake TCG+ and signed out, on fresh demo data."""
    only_windows(shown)
    (shown.data_folder() / CONFIG).write_text(f"base={fake.base}\n", encoding="utf-8")
    shown.show("/settings")
    if shown.page.locator("[data-testid=tcg-plus-sign-out]").count():
        shown.tap("tcg-plus-sign-out")
    yield shown


def sign_in(app):
    app.tap("tcg-plus-sign-in")
    app.page.wait_for_function(
        "() => document.querySelector('[data-testid=tcg-plus-who]')?.textContent.includes('Player A')"
    )


def open_list(app):
    app.go("/tcg-plus")
    app.page.wait_for_selector("[data-testid=tcg-plus-events]")
    return app.page.locator("[data-testid=tcg-plus-row]")


def row_for(app, tcg_id):
    return app.page.locator("[data-testid=tcg-plus-row]", has_text=str(tcg_id)).first


# a listed row holding the id, whose state reads Imported
IMPORTED_ROW_JS = (
    "id => [...document.querySelectorAll('[data-testid=tcg-plus-row]')].some(r => "
    "r.textContent.includes(id) && r.querySelector('[data-testid=tcg-plus-state]')?.textContent.includes('Imported'))"
)


def import_row(app, tcg_id):
    """Imports the listed event; waits until its row says it is imported."""
    row = row_for(app, tcg_id)
    row.locator("[data-testid=tcg-plus-import]").click()
    app.page.wait_for_function(IMPORTED_ROW_JS, arg=str(tcg_id))
    app.settle()


def stored_id(app):
    """The stored event's id of the event route the app is on."""
    return int(app.state()["screen"].rsplit("/", 1)[1])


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
    tcg.page.wait_for_selector("[data-testid=tcg-plus-sign-in]")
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
    check(tcg, "tcg-plus-list-not-imported-light", tmp_path)
    import_row(tcg, PLAYED)
    assert row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-state]").inner_text() == "Imported"
    check(tcg, "tcg-plus-list-imported-dark-narrow-es", tmp_path)


def test_importing_one_event_gives_its_rounds_tags_and_standings(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))
    event = tcg.event(stored_id(tcg))
    assert event["name"] == "Store Tournament", event
    assert tcg.page.locator("[data-testid=tcg-tag]").count() > 0
    assert tcg.page.locator("[data-testid=leader-to-fill]").count() > 0
    tcg.page.locator("[data-testid=standings-toggle]").click()
    tcg.page.wait_for_selector("[data-testid=standings-table]")
    tcg.tap("standings-all")
    check(tcg, "tcg-plus-event-standings-light", tmp_path)


def test_import_all_stops_at_a_block_and_resume_finishes(tcg, fake, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    fake.block(f"/api/user/event/{BLOCKED}", times=1)
    open_list(tcg)
    tcg.tap("tcg-plus-import-all")
    tcg.page.wait_for_selector("[data-testid=tcg-plus-resume]")
    check(tcg, "tcg-plus-stopped-light", tmp_path)
    tcg.tap("tcg-plus-resume")
    tcg.page.wait_for_function(
        "() => [...document.querySelectorAll('[data-testid=tcg-plus-state]')].every(s => s.textContent === 'Imported')"
    )
    assert not tcg.page.locator("[data-testid=tcg-plus-resume]").count()
    assert fake.calls.count(f"/api/user/event/{BLOCKED}") >= 2, fake.calls
    check(tcg, "tcg-plus-finished-dark", tmp_path)


def test_a_users_edit_drops_its_tag_and_survives_a_refresh(tcg, fake, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    # Refresh is offered on an event that starts today only
    fake.start_on(PLAYED, datetime.now().strftime("%Y-%m-%d 10:00:00"))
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
    assert tcg.page.locator("[data-testid=tcg-tag]").count() == tags - 1
    open_list(tcg)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-refresh]").click()
    tcg.settle()
    assert tcg.event(event_id)["name"] == "Store champs"
    check(tcg, "tcg-plus-edited-light", tmp_path)


def test_sign_out_keeps_the_imported_events(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))
    event_id = stored_id(tcg)
    tcg.go("/settings")
    tcg.tap("tcg-plus-sign-out")
    tcg.page.wait_for_selector("[data-testid=tcg-plus-sign-in]")
    assert tcg.event(event_id)["name"]
    check(tcg, "tcg-plus-signed-out-kept-light", tmp_path)


def test_the_web_build_has_no_tcg_plus(shown):
    if shown.name != "web":
        pytest.skip("only the web build hides TCG+")
    shown.show("/settings")
    assert shown.page.locator("[data-testid=tcg-plus-sign-in]").count() == 0
    assert shown.page.locator("[data-testid=tcg-plus-privacy]").count() == 0
    shown.show("/events")
    assert shown.page.locator("[data-testid=tcg-plus-entry]").count() == 0
