#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 19:49:13.817160
Revised: 2026/12/25 18:00:04.597496

The Simulator tab, tapped and typed as a person does (posted input): the field size and what every record finishes as,
the rounds, the record so far with its steppers' bounds and its tops, and all remembered after leaving the tab.
"""

import pytest

pytestmark = pytest.mark.regression


def type_players(app, text):
    box = app.page.locator("[data-testid=sim-players] input")
    box.fill(text)
    box.press("Tab")
    app.settle()


def text_of(app, testid):
    return app.page.locator(f"[data-testid={testid}]").inner_text().strip()


def test_typing_the_field_shows_where_every_record_finishes(shown):
    shown.show("/simulator")
    assert shown.page.locator("[data-testid=sim-prompt]").count() == 1, "no field size yet: it asks for one"
    type_players(shown, "32")
    assert shown.page.locator("[data-testid=sim-table] .sim-row").count() == 6, "every record of five rounds"
    row = shown.page.locator("[data-testid=sim-row-4-1]").inner_text().split()
    assert " ".join(row) == "4-1 Top 8 top 19 % #2–#6"


def test_a_new_field_size_goes_back_to_the_rules_rounds(shown):
    shown.show("/simulator")
    type_players(shown, "32")
    box = shown.page.locator("[data-testid=sim-rounds] input")
    box.fill("4")
    box.press("Tab")
    shown.settle()
    assert shown.page.locator("[data-testid=sim-row-4-0]").count() == 1
    type_players(shown, "64")
    assert box.input_value() == ""
    assert shown.page.locator("[data-testid=sim-row-6-0]").count() == 1


def test_stepping_the_record_changes_the_tops_it_can_reach(shown):
    shown.show("/simulator")
    type_players(shown, "32")
    status = shown.page.locator("[data-testid=top-8] [data-testid=top-status]")
    assert status.inner_text().startswith("about "), "3-1 with a round to play: an estimate"
    shown.tap("sim-wins-more")
    shown.settle()
    assert text_of(shown, "sim-wins-value") == "4"
    assert status.inner_text() == "Guaranteed", "4-1 ends sixth at worst"
    assert at_limit(shown, "sim-wins-more") and at_limit(shown, "sim-losses-more"), "the five rounds are played"


def at_limit(app, testid):
    """A stepper at its limit stays focusable and says so with aria-disabled (it isn't `disabled`)."""
    return app.page.locator(f"[data-testid={testid}]").get_attribute("aria-disabled") == "true"


def test_the_record_never_goes_below_one_round(shown):
    shown.show("/simulator")
    type_players(shown, "8")
    for _ in range(3):
        if not at_limit(shown, "sim-losses-fewer"):
            shown.tap("sim-losses-fewer")
            shown.settle()
    for _ in range(5):
        if not at_limit(shown, "sim-wins-fewer"):
            shown.tap("sim-wins-fewer")
            shown.settle()
    assert (text_of(shown, "sim-wins-value"), text_of(shown, "sim-losses-value")) == ("1", "0")
    assert at_limit(shown, "sim-wins-fewer")


def test_the_field_and_record_are_remembered_after_leaving_the_tab(shown):
    shown.show("/simulator")
    type_players(shown, "128")
    shown.tap("sim-losses-more")
    shown.settle()
    shown.tap("nav-events")
    shown.wait_state(lambda s: s["screen"] == "/events")
    shown.tap("nav-simulator")
    shown.wait_state(lambda s: s["screen"] == "/simulator")
    assert shown.page.locator("[data-testid=sim-players] input").input_value() == "128"
    assert (text_of(shown, "sim-wins-value"), text_of(shown, "sim-losses-value")) == ("3", "2")
