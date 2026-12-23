#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 09:20:00.000000
Revised: 2026/12/23 17:14:37.913845

The opponent's name by hand (TODO 47, 57) as rendered on the driven builds: a name typed into an open round is kept
when the field is left, and the next round's field suggests it, folded so that "alvarez" finds "Álvarez". The
suggestions are the page's own datalist: a browser's popup filter is its own, so only the list's options are checked.
"""

import pytest
from tcg_plus_support import check

pytestmark = pytest.mark.regression

# a fake name with an accent, typed back without it
STORED = "Test Álvarez"


def open_round(app, round_no: int) -> None:
    app.page.locator(f"[data-testid=round-{round_no}] [data-testid=round-head]").click(position={"x": 14, "y": 14})
    app.page.wait_for_selector(f"[data-testid=round-{round_no}].open")


def suggestions(app, round_no: int) -> list[str]:
    return app.page.eval_on_selector_all(
        f"#opponent-suggestions-{round_no} option", "options => options.map(option => option.value)"
    )


def test_a_name_typed_in_a_round_is_suggested_in_the_next_one_without_accents(shown, tmp_path):
    shown.show("/event/{newest}")
    open_round(shown, 1)
    field = shown.page.locator("[data-testid=round-1] [data-testid=opponent-name-input]")
    field.fill(STORED)
    field.press("Tab")  # a real leave: the field saves on its change event
    shown.settle()
    open_round(shown, 2)
    typed = shown.page.locator("[data-testid=round-2] [data-testid=opponent-name-input]")
    typed.fill("alvarez")
    shown.settle()
    assert STORED in suggestions(shown, 2), suggestions(shown, 2)
    # the name is kept as typed: the first round's field still holds it after the other round was opened
    assert field.input_value() == STORED
    shown.leave_field(typed)
    check(shown, "opponent-name-field-dark", tmp_path)
