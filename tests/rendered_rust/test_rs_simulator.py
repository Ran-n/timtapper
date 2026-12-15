#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 19:49:13.817160
Revised: 2026/12/15 18:44:42.560919

The Simulator tab, tapped and typed as a person does (posted input): the field size, the record's steppers and their
bounds, a tapped row becoming the record, and both remembered after leaving the tab.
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


def test_typing_the_field_and_stepping_the_record_shows_its_top(shown):
    shown.show("/simulator")
    assert shown.page.locator("[data-testid=sim-prompt]").count() == 1, "no field size yet: it asks for one"
    type_players(shown, "32")
    assert (text_of(shown, "sim-top"), text_of(shown, "sim-ranks")) == ("Top 8", "about #3–#10 of 32"), "3-1 by default"
    shown.tap("sim-wins-more")
    shown.settle()
    assert text_of(shown, "sim-wins-value") == "4"
    assert (text_of(shown, "sim-top"), text_of(shown, "sim-ranks")) == ("Top 4", "about #2–#6 of 32")
    rows = shown.page.locator("[data-testid=sim-table] .sim-row")
    assert rows.count() == 6, "every record of five rounds"


def test_a_tapped_row_becomes_the_record(shown):
    shown.show("/simulator")
    type_players(shown, "64")
    shown.tap("sim-row-2-2")
    shown.settle()
    assert (text_of(shown, "sim-wins-value"), text_of(shown, "sim-losses-value")) == ("2", "2")
    assert shown.page.locator("[data-testid=sim-row-2-2]").get_attribute("aria-current") == "true"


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
