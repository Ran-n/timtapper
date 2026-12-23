#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 09:00:00.000000
Revised: 2026/12/23 15:22:18.438207

The duplicate-event flows of Bandai TCG+ as rendered (TODO 48, 49, 57): an import that matches an event the person
added by hand asks first (the question, the preview, Merge, Keep both, Cancel); a merge from an event's menu; the
"Possible duplicate" tag; "Import all" sets a candidate aside under "Check these". The hand-made event is made through
the app's own New event button (fake names only: the fake's store and title), so nothing is seeded behind the app.
"""

import pytest
from tcg_plus_support import (
    PLAYED,
    TITLES,
    check_on_a_fixed_day,
    import_row,
    open_event,
    open_list,
    row_for,
    sign_in,
    stored_id,
)

pytestmark = pytest.mark.snapshot

# the name the hand-made event takes: the fake's own title for PLAYED, which TCG+ lists as its short name
HAND_MADE = "Store Tournament"
# the fake's store for PLAYED (fake_tcg_plus_answers.EVENTS: "Store A")
STORE = "Store A"
# the demo events the driven app starts with
DEMO_EVENTS = 5


def setup_today(app, fake) -> None:
    """Signed in, the played event starting today; the list is open."""
    app.show("/settings")
    sign_in(app)
    fake.start_on(PLAYED, f"{app.today()} 10:00:00")
    open_list(app)


def hand_made_today(app) -> int:
    """Makes an event by hand through New event: the played event's name and store, on today's date."""
    app.go("/events")
    app.tap("new-event")
    app.wait_state(lambda s: s["screen"].startswith("/event/"))
    event_id = stored_id(app)
    name = app.page.locator("[data-testid=name] input").first
    name.fill(HAND_MADE)
    name.blur()
    store = app.page.locator("[data-testid=store] input").first
    store.fill(STORE)
    store.blur()
    app.settle()
    app.go("/events")
    return event_id


def events_count(app) -> int:
    return len(app.state()["events"])


def ask_to_merge(app) -> None:
    """Imports the played event: the question whether it is the hand-made one opens under its row."""
    row_for(app, PLAYED).locator("[data-testid=tcg-plus-import]").click()
    app.page.locator("[data-testid=tcg-plus-merge]").wait_for(state="visible")
    assert app.page.locator("[data-testid=tcg-plus-merge-option]").count() == 1


def test_an_import_that_matches_a_hand_made_event_asks_then_merges_and_undo_restores(tcg, fake, tmp_path):
    setup_today(tcg, fake)
    event_id = hand_made_today(tcg)
    before = events_count(tcg)
    open_list(tcg)
    ask_to_merge(tcg)
    check_on_a_fixed_day(tcg, "tcg-plus-merge-question-dark", tmp_path)
    tcg.tap("tcg-plus-merge-go")
    # the row offers Undo until the person leaves the list: it puts the hand-made event back as it was, and the import
    tcg.tap("tcg-plus-undo-merge")
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-import]").wait_for(state="visible")
    assert row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-state]").inner_text() == "Not imported"
    assert events_count(tcg) == before
    tcg.go(f"/event/{event_id}")
    assert tcg.page.locator("[data-testid=tcg-tag]").count() == 0, "the undo removed TCG+'s tags"
    # merged again and kept: one event, with the person's name for it and TCG+'s tags on what came from there
    open_list(tcg)
    ask_to_merge(tcg)
    tcg.tap("tcg-plus-merge-go")
    tcg.page.locator("[data-testid=tcg-plus-undo-merge]").wait_for(state="visible")
    assert events_count(tcg) == before
    assert tcg.event(event_id)["name"] == HAND_MADE
    tcg.go(f"/event/{event_id}")
    tcg.page.locator("[data-testid=tcg-tag]").first.wait_for(state="visible")
    check_on_a_fixed_day(tcg, "tcg-plus-merged-dark", tmp_path)


def test_keep_both_imports_a_second_event_and_both_say_possible_duplicate(tcg, fake, tmp_path):
    setup_today(tcg, fake)
    hand_made_today(tcg)
    before = events_count(tcg)
    open_list(tcg)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-import]").click()
    tcg.page.locator("[data-testid=tcg-plus-merge]").wait_for(state="visible")
    tcg.tap("tcg-plus-keep-both")
    tcg.wait_state(lambda s: len(s["events"]) == before + 1)
    tcg.go("/events")
    tcg.page.wait_for_selector("[data-testid=possible-duplicate]")
    assert tcg.page.locator("[data-testid=possible-duplicate]").count() == 2
    check_on_a_fixed_day(tcg, "events-possible-duplicate-dark", tmp_path)


def test_cancel_leaves_the_row_and_the_hand_made_event_alone(tcg, fake, tmp_path):
    setup_today(tcg, fake)
    hand_made_today(tcg)
    before = events_count(tcg)
    open_list(tcg)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-import]").click()
    tcg.page.locator("[data-testid=tcg-plus-merge]").wait_for(state="visible")
    tcg.tap("tcg-plus-cancel-merge")
    tcg.page.locator("[data-testid=tcg-plus-merge]").wait_for(state="detached")
    assert events_count(tcg) == before
    assert row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-state]").inner_text() == "Not imported"


def test_a_merge_from_the_event_menu_drops_the_tag_and_the_copy(tcg, fake, tmp_path):
    setup_today(tcg, fake)
    # imported first, then merged into a hand-made event of the same day, from the imported event's menu
    import_row(tcg, PLAYED)
    imported = open_event(tcg)
    hand_made_today(tcg)
    tcg.go(f"/event/{imported}")
    tcg.tap("event-menu")
    tcg.tap("event-merge-by-hand")
    tcg.page.locator("[data-testid=merge-copy]").wait_for(state="visible")
    check_on_a_fixed_day(tcg, "event-merge-by-hand-dark", tmp_path)
    tcg.tap("merge-copy-go")
    tcg.wait_state(lambda s: "Merged into" in (s.get("notice") or ""))
    tcg.go("/events")
    assert tcg.page.locator("[data-testid=possible-duplicate]").count() == 0, "a merge is no duplicate"


def test_import_all_sets_a_same_day_match_aside_under_check_these(tcg, fake, tmp_path):
    setup_today(tcg, fake)
    hand_made_today(tcg)
    open_list(tcg)
    tcg.tap("tcg-plus-import-all")
    check_group = tcg.page.locator("[data-testid=tcg-plus-check]")
    check_group.wait_for(state="visible")
    tcg.page.wait_for_selector("[data-testid=tcg-plus-cancel]", state="detached")
    assert TITLES[PLAYED] in check_group.inner_text(), check_group.inner_text()
    # the run's line says how many it set aside, on its final line
    progress = tcg.page.locator("[data-testid=tcg-plus-progress]").inner_text()
    assert progress.rstrip().endswith("1 to check"), progress
    # the candidate is not in the store: the other two events were imported, on top of the demos and the one by hand
    assert events_count(tcg) == DEMO_EVENTS + 1 + 2, events_count(tcg)
    check_on_a_fixed_day(tcg, "tcg-plus-check-these-dark", tmp_path)


def test_a_menu_merge_is_undone_on_its_own_event_screen_until_the_person_leaves_it(tcg, fake, tmp_path):
    setup_today(tcg, fake)
    import_row(tcg, PLAYED)
    imported = open_event(tcg)
    hand_made = hand_made_today(tcg)
    tcg.go(f"/event/{imported}")
    tcg.tap("event-menu")
    tcg.tap("event-merge-by-hand")
    tcg.page.locator("[data-testid=merge-copy]").wait_for(state="visible")
    tcg.tap("merge-copy-go")
    undo = tcg.page.locator("[data-testid=event-undo-merge]")
    undo.wait_for(state="visible")
    check_on_a_fixed_day(tcg, "event-undo-merge-dark", tmp_path)
    tcg.tap("event-undo-merge")
    # the undo puts the copy back and the hand-made event as it was: the screen stays, with no TCG+ tags, and Undo goes
    undo.wait_for(state="detached")
    assert tcg.state()["screen"] == f"/event/{hand_made}", tcg.state()["screen"]
    assert tcg.page.locator("[data-testid=tcg-tag]").count() == 0
    tcg.go("/events")
    tcg.go(f"/event/{hand_made}")
    assert tcg.page.locator("[data-testid=event-undo-merge]").count() == 0, "the Undo is gone once the person left"
