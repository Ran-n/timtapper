#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:12:03.681427
Revised: 2026/12/22 19:20:11.140169

The leader picker, tapped and typed as a person does: its colour dots, set and search narrow the list together and
stay as they were left (saved settings, so across restarts too). The cases of the Python app's
tests/ui/test_leader_picker.py.
"""

import re

import pytest
from playwright.sync_api import expect

pytestmark = pytest.mark.regression


@pytest.fixture
def picker(shown):
    shown.show("/event/{newest}")
    shown.tap("add-round")
    shown.page.wait_for_selector("[data-testid^=pick-]")
    return shown


def matches(app) -> int:
    """How many leaders the list holds: those shown, or the total the "more" line names."""
    app.settle()
    more = app.page.locator("[data-testid=more-leaders]")
    if more.count():
        return int(re.findall(r"\d+", more.inner_text())[1])
    return app.page.locator("[data-testid^=pick-]").count()


def dot(app, colour):
    return app.page.locator(f"[data-testid=color-{colour}]")


def search(app, text):
    app.page.locator("input[data-testid=leader-search]").fill(text)
    app.settle()


def test_a_colour_dot_narrows_the_list_and_shows_its_ring_and_check(picker):
    everyone = matches(picker)
    dot(picker, "Red").click()
    assert 0 < matches(picker) < everyone
    expect(dot(picker, "Red")).to_have_attribute("aria-pressed", "true")
    assert dot(picker, "Red").locator(".icon").count() == 1, "the check mark"
    assert dot(picker, "Green").locator(".icon").count() == 0


def test_two_colours_need_both(picker):
    dot(picker, "Red").click()
    red = matches(picker)
    dot(picker, "Red").click()
    dot(picker, "Green").click()
    green = matches(picker)
    dot(picker, "Red").click()
    assert matches(picker) <= min(red, green)


def test_unselecting_a_dot_restores_the_list_and_leaves_the_others(picker):
    everyone = matches(picker)
    dot(picker, "Red").click()
    dot(picker, "Green").click()
    dot(picker, "Red").click()
    expect(dot(picker, "Green")).to_have_attribute("aria-pressed", "true")  # waits for the re-render
    expect(dot(picker, "Red")).to_have_attribute("aria-pressed", "false")
    dot(picker, "Green").click()
    assert matches(picker) == everyone


def test_the_set_dropdown_narrows_the_list(picker):
    everyone = matches(picker)
    select = picker.page.locator("[data-testid=set-filter] select")
    first_set = select.locator("option").nth(1).get_attribute("value")
    select.select_option(first_set)
    assert 0 < matches(picker) < everyone


def test_filters_and_text_combine(picker):
    search(picker, "Luffy")
    luffys = matches(picker)
    dot(picker, "Red").click()
    assert 0 < matches(picker) <= luffys
    assert all("Luffy" in t for t in picker.page.locator("[data-testid^=pick-]").all_inner_texts())


def test_no_match_shows_a_message(picker):
    search(picker, "zzzz-no-such-leader")
    text = picker.page.locator("[data-testid=leader-results]").inner_text()
    assert text.strip().startswith("No leader matches"), text


def test_the_stand_in_is_picked_when_nothing_matches_and_changed_to_the_real_leader_later(picker):
    newest = picker.state()["events"][0]["id"]
    search(picker, "zzzz-no-such-leader")
    stand_in = picker.page.locator("[data-testid=stand-in-leader]")
    expect(stand_in).to_have_text("Other leader")
    face = stand_in.locator("img")
    expect(face).to_have_count(1)
    assert face.evaluate("img => img.decode().then(() => img.naturalWidth)") == 160, "its own picture"
    stand_in.click()
    picker.settle()
    added = picker.event(newest)["rounds"][-1]
    assert added["opponent"] == "OTHER-0"
    box = picker.page.locator(f"[data-testid=round-{added['round']}]")
    expect(box).to_contain_text("Other leader")
    if not box.locator("[data-testid=change-opponent]").count():
        box.locator("[data-testid=round-head]").click(position={"x": 14, "y": 14})
    box.locator("[data-testid=change-opponent]").click()
    picker.page.wait_for_selector("[data-testid=leader-picker]")
    search(picker, "ST38")
    picker.page.locator("[data-testid=pick-ST38-001]").click()
    picker.settle()
    assert picker.event(newest)["rounds"][-1]["opponent"] == "ST38-001"


def test_dots_and_search_reset_independently(picker):
    dot(picker, "Red").click()
    search(picker, "Luffy")
    search(picker, "")
    expect(dot(picker, "Red")).to_have_attribute("aria-pressed", "true")


def test_the_next_opening_keeps_the_filters_until_they_are_cleared(picker):
    everyone = matches(picker)
    dot(picker, "Red").click()
    search(picker, "Luffy")
    narrowed = matches(picker)
    picker.call("close")
    picker.tap("add-round")
    picker.page.wait_for_selector("[data-testid^=pick-]")
    assert picker.page.locator("input[data-testid=leader-search]").input_value() == "Luffy"
    expect(dot(picker, "Red")).to_have_attribute("aria-pressed", "true")
    assert matches(picker) == narrowed
    dot(picker, "Red").click()
    search(picker, "")
    assert matches(picker) == everyone


def test_a_pick_adds_the_round_and_closes_the_sheet(picker):
    newest = picker.state()["events"][0]["id"]
    before = len(picker.event(newest)["rounds"])
    picker.page.locator("[data-testid^=pick-]").first.click()
    picker.settle()
    assert picker.call("dialogs")["picker"] is None
    assert len(picker.event(newest)["rounds"]) == before + 1


def test_every_dot_is_named_in_the_readers_language(shown):
    shown.show("/event/{newest}", lang="es")
    shown.tap("add-round")
    shown.page.wait_for_selector("[data-testid=color-filters]")
    names = [dot(shown, c).get_attribute("title") for c in ["Red", "Green", "Blue", "Purple", "Black", "Yellow"]]
    assert names == ["Rojo", "Verde", "Azul", "Morado", "Negro", "Amarillo"], names


def test_a_pick_empties_the_search_for_the_next_opening(picker):
    everyone = matches(picker)
    dot(picker, "Red").click()
    search(picker, "Luffy")
    picker.page.locator("[data-testid^=pick-]").first.click()
    picker.settle()
    picker.tap("add-round")
    picker.page.wait_for_selector("[data-testid^=pick-]")
    assert picker.page.locator("input[data-testid=leader-search]").input_value() == "", "the search is cleared"
    expect(dot(picker, "Red")).to_have_attribute("aria-pressed", "true")
    dot(picker, "Red").click()
    assert matches(picker) == everyone
