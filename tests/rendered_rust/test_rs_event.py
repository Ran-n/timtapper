#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.888813
Revised: 2026/12/26 02:25:16.361859

The event screen, tapped and typed as a person does (posted input), checked on screen and in the database: the
cases of the Python app's tests/rendered/test_rendered_event.py and tests/ui/test_event_view.py. The demo's newest
event is "Store championship": five Swiss best of 1 rounds, the fifth with nothing noted.
"""

import pytest
from playwright.sync_api import expect

from rs_checks import choose

pytestmark = pytest.mark.regression


def round_box(app, n):
    return app.page.locator(f"[data-testid=round-{n}]")


def open_round(app, n):
    # on the round's number: the middle of the head can be a badge, which a tap cycles instead
    round_box(app, n).locator("[data-testid=round-head]").click(position={"x": 14, "y": 14})
    app.page.wait_for_selector(f"[data-testid=round-{n}].open")


def field(app, testid):
    return app.page.locator(f"[data-testid={testid}] input, [data-testid={testid}] textarea").first


def type_into(app, testid, text):
    """Replaces the field's text and leaves it (a change is saved when the field loses focus)."""
    box = field(app, testid)
    box.fill(text)
    box.blur()  # not Tab: in a date field that goes from the day to the month, still inside the field
    app.settle()


def notice(app):
    return app.wait_state(lambda s: s["notice"])["notice"]


def segment(app, n, group, *, value_label):
    """Taps a segment: a radio in a choice group (type, best-of), a button in a toggle group (result, turn)."""
    group_box = round_box(app, n).locator(f"[data-testid={group}]")
    group_box.locator("[role=radio], [role=button]", has_text=value_label).click()
    app.settle()


def test_tapping_turn_and_result_cycles_them_on_screen_and_in_the_database(shown):
    newest = shown.show("/event/{newest}")
    before = shown.event(newest)["rounds"][0]["games"][0]
    badges = [round_box(shown, 1).locator(f"[data-testid={name}-cycle]") for name in ("result", "turn", "die")]
    looked = [badge.inner_html() for badge in badges]
    round_box(shown, 1).locator("[data-testid=result-cycle]").click()
    round_box(shown, 1).locator("[data-testid=turn-cycle]").click()
    round_box(shown, 1).locator("[data-testid=die-cycle]").click()
    shown.settle()
    after = shown.event(newest)["rounds"][0]["games"][0]
    assert (after["result"], after["went_first"], after["chose_turn"]) != (
        before["result"],
        before["went_first"],
        before["chose_turn"],
    )
    assert after["result"] != before["result"] and after["went_first"] != before["went_first"]
    for badge, was in zip(badges, looked, strict=True):
        assert badge.inner_html() != was, "each tap shows on its badge"


def test_tapping_a_round_opens_its_editors(shown):
    shown.show("/event/{newest}")
    open_round(shown, 1)
    for group in ["kind", "best-of", "die", "turn", "result", "round-notes", "round-actions"]:
        assert round_box(shown, 1).locator(f"[data-testid={group}]").is_visible(), group


def test_segments_switch_and_round_notes_save(shown):
    newest = shown.show("/event/{newest}")
    open_round(shown, 1)
    segment(shown, 1, "result", value_label="Loss")
    type_into(shown, "round-notes", "Mulligan into nothing")
    stored = shown.event(newest)["rounds"][0]
    assert stored["games"][0]["result"] == "L" and stored["notes"] == "Mulligan into nothing"
    assert round_box(shown, 1).locator("[data-testid=row-notes]").inner_text() == "Mulligan into nothing"


def test_making_a_played_round_a_bye_asks_before_dropping_its_games(shown):
    newest = shown.show("/event/{newest}")
    open_round(shown, 1)
    segment(shown, 1, "kind", value_label="Bye")
    assert shown.call("dialogs")["confirm"], "it asks first"
    shown.tap("confirm-cancel")
    assert shown.event(newest)["rounds"][0]["kind"] == "swiss"
    segment(shown, 1, "kind", value_label="Bye")
    shown.tap("confirm-yes")
    assert shown.event(newest)["rounds"][0]["kind"] == "bye"


def test_delete_round_asks_first_and_renumbers(shown):
    newest = shown.show("/event/{newest}")
    third = shown.event(newest)["rounds"][2]["opponent"]
    open_round(shown, 2)
    shown.tap("delete-round")
    shown.tap("confirm-yes")
    rounds = shown.event(newest)["rounds"]
    assert [r["round"] for r in rounds] == [1, 2, 3, 4] and rounds[1]["opponent"] == third


def pick(app, search):
    app.page.wait_for_selector("[data-testid=leader-picker]")
    app.page.locator("[data-testid=leader-search] input, input[data-testid=leader-search]").first.fill(search)
    app.settle()
    choice = app.page.locator("[data-testid^=pick-]").first
    code = choice.get_attribute("data-testid").removeprefix("pick-")
    choice.click()
    app.settle()
    return code


def test_change_opponent_through_the_picker(shown):
    newest = shown.show("/event/{newest}")
    open_round(shown, 1)
    shown.tap("change-opponent")
    code = pick(shown, "Nami")
    assert shown.event(newest)["rounds"][0]["opponent"] == code


def test_add_round_through_the_picker(shown):
    newest = shown.show("/event/{newest}")
    shown.tap("add-round")
    code = pick(shown, "Zoro")
    rounds = shown.event(newest)["rounds"]
    assert len(rounds) == 6 and rounds[-1]["opponent"] == code


def test_tapping_the_playing_card_picks_your_leader(shown):
    newest = shown.show("/event/{newest}")
    shown.tap("own-leader")
    code = pick(shown, "Nami")
    assert shown.event(newest)["leader"] == code


def test_typing_a_new_name_saves_it(shown):
    newest = shown.show("/event/{newest}")
    type_into(shown, "name", "Store champs")
    assert shown.event(newest)["name"] == "Store champs"


def test_a_blank_name_is_refused_on_screen_and_the_field_goes_back(shown):
    newest = shown.show("/event/{newest}")
    type_into(shown, "name", "")
    assert notice(shown)
    assert shown.event(newest)["name"] == "Store championship"
    assert field(shown, "name").input_value() == "Store championship"


def test_a_placement_past_the_field_is_refused_in_the_users_language(shown):
    newest = shown.show("/event/{newest}", lang="es")
    type_into(shown, "placement", "99")
    text = notice(shown)
    assert "32" in text and "players" not in text, text  # Spanish, naming the field size
    assert shown.event(newest)["placement"] == 3
    assert field(shown, "placement").input_value() == "3"


def test_a_number_too_big_for_a_field_is_refused_not_cleared(shown):
    newest = shown.show("/event/{newest}")
    type_into(shown, "players", "99999999999")
    assert notice(shown)
    assert shown.event(newest)["players"] == 32
    assert field(shown, "players").input_value() == "32"


def test_a_count_that_isnt_a_whole_number_is_refused_not_cleared(shown):
    """A browser reports a number input holding "3e" as empty, which cleared the stored placement."""
    newest = shown.show("/event/{newest}")
    type_into(shown, "placement", "3e")
    assert notice(shown)
    assert shown.event(newest)["placement"] == 3


def test_placement_and_players_are_typed_in_place(shown):
    newest = shown.show("/event/{newest}")
    type_into(shown, "players", "40")
    type_into(shown, "placement", "2")
    stored = shown.event(newest)
    assert (stored["placement"], stored["players"]) == (2, 40)


def test_the_tops_follow_each_result_while_the_event_is_played(shown):
    # Store championship, 32 players: W W L W and a fifth round with nothing noted; no placement yet
    shown.show("/event/{newest}")
    type_into(shown, "placement", "")
    ends = shown.page.locator("[data-testid=tops-ends]")
    assert ends.inner_text() == "You will finish between #2 and #16 of 32", "3-1 after four of five rounds"
    round_box(shown, 5).locator("[data-testid=result-cycle]").click()
    shown.settle()
    assert ends.inner_text() == "You will finish between #2 and #6 of 32", "4-1 after the fifth round's win"
    assert "Guaranteed" in shown.page.locator("[data-testid=top-8]").inner_text()
    type_into(shown, "placement", "4")
    assert shown.page.locator("[data-testid=tops-section]").count() == 0, "the placement replaces them"


def test_changing_the_type_from_its_dropdown(shown):
    newest = shown.show("/event/{newest}")
    choose(shown, "type", "locals")
    shown.settle()
    assert shown.event(newest)["type"] == "locals"


def test_a_date_picked_in_the_calendar_is_saved_without_leaving_the_field(shown):
    """Android's date dialog leaves the focus in the field: a date saved only on leaving it was lost when the app was
    closed right after the pick. A calendar's pick reaches the page as one change, no key pressed, as `fill` does."""
    newest = shown.show("/event/{newest}")
    field(shown, "date").fill("2026-10-01")
    shown.settle()
    assert shown.event(newest)["date"] == "2026-10-01"


def test_a_date_picked_after_a_key_in_the_field_is_saved_at_once_too(shown):
    """A key pressed in the field (Tab from the day to the month) left the next pick waiting as a typed date does."""
    newest = shown.show("/event/{newest}")
    field(shown, "date").focus()
    shown.page.keyboard.press("ArrowRight")
    field(shown, "date").dispatch_event("pointerdown")
    field(shown, "date").fill("2026-10-01")
    shown.settle()
    assert shown.event(newest)["date"] == "2026-10-01"


def test_a_date_typed_with_keys_waits_until_the_field_is_left(shown):
    if shown.name == "android":
        pytest.skip("Android's date field opens a dialog: nobody types in it")
    newest = shown.show("/event/{newest}")
    before = shown.event(newest)["date"]
    field(shown, "date").focus()
    shown.page.keyboard.type("0")
    shown.page.keyboard.type("1")
    shown.settle()
    assert shown.event(newest)["date"] == before, "not saved part-way"
    field(shown, "date").blur()
    shown.settle()
    assert shown.event(newest)["date"] != before


def test_a_store_treasure_cup_is_a_type_apart_from_the_treasure_cup(shown):
    newest = shown.show("/event/{newest}")
    choose(shown, "type", "store_treasure_cup")
    shown.settle()
    assert shown.event(newest)["type"] == "store_treasure_cup"
    shown.go("/events")
    pills = shown.page.locator("[data-testid=event-type]").all_inner_texts()
    assert sum("Store Treasure Cup" in pill for pill in pills) == 1, pills


def test_a_cleared_date_is_refused_and_the_stored_one_comes_back(shown):
    """The date is required: clearing it used to leave a blank field while the store kept the old date."""
    newest = shown.show("/event/{newest}")
    before = shown.event(newest)["date"]
    type_into(shown, "date", "")
    assert notice(shown)
    assert shown.event(newest)["date"] == before
    assert field(shown, "date").input_value() == before


def test_a_new_date_is_saved(shown):
    newest = shown.show("/event/{newest}")
    type_into(shown, "date", "2026-10-01")
    assert shown.event(newest)["date"] == "2026-10-01"


def test_delete_event_from_the_menu_after_confirming(shown):
    newest = shown.show("/event/{newest}")
    shown.tap("event-menu")
    shown.tap("delete-event")
    shown.tap("confirm-yes")
    # the list is read again a redraw after the screen changes
    shown.wait_state(lambda s: s["screen"] == "/events" and newest not in [e["id"] for e in s["events"]])
    assert notice(shown) == "Event deleted"


def test_cancelling_the_delete_keeps_the_event(shown):
    newest = shown.show("/event/{newest}")
    shown.tap("event-menu")
    shown.tap("delete-event")
    shown.tap("confirm-cancel")
    assert shown.state()["screen"] == f"/event/{newest}" and shown.event(newest)["name"]


def test_share_result_hands_over_the_event_card(shown):
    shown.show("/event/{newest}")
    before = len(shown.call("shared"))
    shown.tap("share")
    shared = shown.call("shared")
    for _ in range(100):  # the card is drawn off the UI's turn
        if len(shared) > before:
            break
        shown.page.wait_for_timeout(100)
        shared = shown.call("shared")
    assert shared[-1]["name"] == "timtapper-store-championship.png" and shared[-1]["size"] > 10_000


def test_a_testing_session_has_no_standing_fields(shown):
    testing = shown.show("/event/{newest}") - 2
    shown.go(f"/event/{testing}")
    assert shown.page.locator("[data-testid=standing]").count() == 0


def test_back_arrow_returns_to_the_list(shown):
    newest = shown.show("/events")
    shown.tap(f"event-{newest}")
    shown.wait_state(lambda s: s["screen"] == f"/event/{newest}")
    shown.tap("back")
    shown.wait_state(lambda s: s["screen"] == "/events")


def test_a_best_of_3_keeps_its_number_and_shows_each_game_under_it(shown):
    thursday = shown.show("/events") - 1
    shown.go(f"/event/{thursday}")
    top_cut = round_box(shown, 5)
    assert top_cut.locator("[data-testid=top-cut-tag]").is_visible()
    assert top_cut.locator("[data-testid^=game-]").count() == 3


def test_tapping_a_games_result_changes_the_match(shown):
    thursday = shown.show("/events") - 1
    shown.go(f"/event/{thursday}")
    before = shown.event(thursday)["rounds"][4]["games"][1]["result"]
    round_box(shown, 5).locator("[data-testid=game-2] [data-testid$=result-cycle]").click()
    shown.settle()
    assert shown.event(thursday)["rounds"][4]["games"][1]["result"] != before


def test_the_best_of_switch_makes_a_round_a_best_of_3(shown):
    newest = shown.show("/event/{newest}")
    open_round(shown, 1)
    segment(shown, 1, "best-of", value_label="Best of 3")
    assert shown.event(newest)["rounds"][0]["best_of"] == 3
    assert round_box(shown, 1).locator("[data-testid^=game-]").count() == 3


def test_add_a_bye_logs_an_automatic_win_with_the_jester(shown):
    newest = shown.show("/event/{newest}")
    shown.tap("add-bye")
    rounds = shown.event(newest)["rounds"]
    assert rounds[-1]["kind"] == "bye"
    assert round_box(shown, len(rounds)).locator("[data-testid=bye-portrait]").is_visible()


def test_opening_another_event_keeps_every_badge_coloured(shown):
    """Dioxus 0.7 dropped a `background: var(...)` from a changed `style` string: a loss read as a bare letter."""
    thursday = shown.show("/event/{newest}") - 1
    shown.go(f"/event/{thursday}")
    fills = shown.page.evaluate(
        "[...document.querySelectorAll('[data-testid=result-badge]')].map(e => getComputedStyle(e).backgroundColor)"
    )
    assert fills and "rgba(0, 0, 0, 0)" not in fills, fills


def test_each_badge_steps_through_every_value_and_back(shown):
    newest = shown.show("/event/{newest}")
    seen = []
    for _ in range(3):
        round_box(shown, 1).locator("[data-testid=result-cycle]").click()
        shown.settle()
        seen.append(shown.event(newest)["rounds"][0]["games"][0]["result"])
    # a win steps to a loss, then to nothing noted, then back to a win
    assert seen == ["L", None, "W"], seen


def test_cycling_a_badge_keeps_an_open_round_open(shown):
    shown.show("/event/{newest}")
    open_round(shown, 1)
    round_box(shown, 1).locator("[data-testid=turn-cycle]").click()
    shown.settle()
    assert "open" in round_box(shown, 1).get_attribute("class")


def test_an_open_round_is_still_open_when_the_event_is_shown_again(shown):
    newest = shown.state()["events"][0]["id"]
    shown.show("/event/{newest}")
    open_round(shown, 1)
    shown.go("/events")
    shown.go(f"/event/{newest}")
    shown.page.wait_for_selector("[data-testid=round-1].open")


def test_another_event_opened_straight_from_one_starts_with_its_own_rounds(shown):
    newest, other = (e["id"] for e in shown.state()["events"][:2])
    shown.show("/event/{newest}")
    open_round(shown, 1)
    shown.go(f"/event/{other}")  # as the back and forward buttons do, without the list in between
    shown.settle()
    assert shown.page.locator(".round.open, [data-testid^=round-].open").count() == 0, "another event's rounds opened"
    shown.go(f"/event/{newest}")
    shown.page.wait_for_selector("[data-testid=round-1].open")


def test_the_die_face_follows_each_tap(shown):
    shown.show("/event/{newest}")

    def face():
        return round_box(shown, 1).locator("[data-testid^=die-face-]").first.get_attribute("data-testid")

    before = face()
    round_box(shown, 1).locator("[data-testid=die-cycle]").click()
    shown.settle()
    assert face() != before


def test_badges_explain_themselves_and_are_big_enough_to_tap(shown):
    shown.show("/event/{newest}")
    for cycler in round_box(shown, 1).locator(".cycler").all():
        assert cycler.get_attribute("title"), "a tooltip"
        box = cycler.bounding_box()
        assert box["width"] >= 36 and box["height"] >= 36, box


def test_tapping_the_picked_segment_clears_it_and_the_round_stays_open(shown):
    newest = shown.show("/event/{newest}")
    open_round(shown, 1)
    segment(shown, 1, "result", value_label="Win")  # round 1 was won: the picked one
    assert shown.event(newest)["rounds"][0]["games"][0]["result"] is None
    assert "open" in round_box(shown, 1).get_attribute("class")


def test_the_kind_and_best_of_switches_ignore_a_tap_on_the_picked_one(shown):
    newest = shown.show("/event/{newest}")
    open_round(shown, 1)
    segment(shown, 1, "kind", value_label="Swiss")
    segment(shown, 1, "best-of", value_label="Best of 1")
    stored = shown.event(newest)["rounds"][0]
    assert (stored["kind"], stored["best_of"]) == ("swiss", 1)
    picked = round_box(shown, 1).locator("[data-testid=kind] [aria-checked=true]").inner_text()
    assert picked.strip() == "Swiss", "the stored value shows again"


def test_a_bye_whose_picker_is_dismissed_stays_a_bye(shown):
    treasure = shown.show("/events") - 3
    shown.go(f"/event/{treasure}")
    open_round(shown, 1)
    segment(shown, 1, "kind", value_label="Swiss")
    assert shown.call("dialogs")["picker"], "the opponent is asked for"
    shown.call("close")
    shown.settle()
    assert shown.event(treasure)["rounds"][0]["kind"] == "bye"
    assert round_box(shown, 1).locator("[data-testid=bye-portrait]").is_visible()


def test_switching_to_testing_hides_the_standing(shown):
    shown.show("/event/{newest}")
    assert shown.page.locator("[data-testid=standing]").count() == 1
    choose(shown, "type", "testing")
    shown.settle()
    assert shown.page.locator("[data-testid=standing]").count() == 0


def test_later_games_show_the_chooser_the_rules_give(shown):
    """Game 1 was lost, so you chose for game 2; game 2 was won, so they chose for game 3."""
    thursday = shown.show("/events") - 1
    shown.go(f"/event/{thursday}")
    choosers = [
        round_box(shown, 5).locator(f"[data-testid=game-{n}] [data-testid=chooser-badge]").inner_text().strip()
        for n in (2, 3)
    ]
    assert choosers == ["You", "Opp"], choosers


@pytest.mark.parametrize("testid", ["name", "notes", "placement", "players"])
def test_leaving_an_unchanged_field_saves_nothing(shown, testid):
    shown.show("/event/{newest}")
    writes = shown.state()["writes"]
    box = field(shown, testid)
    box.focus()
    box.press("Tab")
    shown.settle()
    assert shown.state()["writes"] == writes


def test_leaving_unchanged_round_notes_saves_nothing(shown):
    shown.show("/event/{newest}")
    open_round(shown, 1)
    writes = shown.state()["writes"]
    box = field(shown, "round-notes")
    box.focus()
    box.type("x")
    box.press("Backspace")
    box.press("Tab")
    shown.settle()
    assert shown.state()["writes"] == writes


def test_the_set_shows_its_stage_after_a_structure_deck(shown):
    # OP18's structure decks (ST37 and ST38) are out on 2026-12-18: the set reads OP18.1 from that day on
    newest = shown.show("/event/{newest}")
    type_into(shown, "date", "2026-12-18")
    choose(shown, "set", "OP18")
    shown.settle()
    assert shown.event(newest)["set"] == "OP18"
    assert "OP18.1" in shown.page.locator("[data-testid=set]").inner_text()


def test_a_deleted_events_swiss_rounds_never_reach_the_next_event(shown):
    """The database gives a deleted event's id out again, and its Swiss rounds were kept under that id."""
    newest = shown.show("/event/{newest}")
    type_into(shown, "placement", "")
    rounds = shown.page.locator("[data-testid=swiss-rounds-value]")
    shown.tap("swiss-rounds-more")
    expect(rounds).to_have_text("6")
    shown.tap("event-menu")
    shown.tap("delete-event")
    shown.tap("confirm-yes")
    shown.wait_state(lambda s: s["screen"] == "/events")
    shown.tap("new-event")
    shown.wait_state(lambda s: s["screen"] == f"/event/{newest}")  # the same id, or this proves nothing
    type_into(shown, "players", "32")
    expect(rounds).to_have_text("5")
