#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 19:22:52.718576
Revised: 2026/12/25 18:00:04.662395

The Stats tab's Opponents section as rendered (TODO 46): the people of one imported TCG+ event (the fake's names only),
one row opened in place to its rounds, and a tap on a round opening its event. Light and dark, at 360 px and wide, on
every target.
"""

import pytest
from tcg_plus_support import PLAYED, check, import_row, open_list, sign_in

pytestmark = pytest.mark.snapshot

LOOKS = [("light", 0), ("dark", 0), ("light", 360), ("dark", 360)]


def imported_then_stats(app, mode: str, width: int) -> None:
    """The fake's event imported, then the Stats tab on its Opponents view."""
    app.show("/settings", mode=mode, width=width)
    sign_in(app)
    open_list(app)
    import_row(app, PLAYED)
    app.go("/stats")
    app.tap("stats-view-opponents")
    section = app.page.locator("[data-testid=opponent]").first
    section.wait_for(state="visible")
    app.settle()


@pytest.mark.parametrize(("mode", "width"), LOOKS)
def test_the_people_you_played_in_rows(tcg, mode, width, tmp_path):
    imported_then_stats(tcg, mode, width)
    rows = tcg.page.locator("[data-testid=opponent]")
    assert rows.count() > 0
    assert tcg.page.locator("[data-testid=opponent-round]").count() == 0, "rounds stay shut until a row opens"
    check(tcg, f"stats-opponents-{mode}{'-narrow' if width else ''}", tmp_path)


@pytest.mark.parametrize(("mode", "width"), LOOKS)
def test_a_row_opens_its_rounds_and_a_round_opens_its_event(tcg, mode, width, tmp_path):
    imported_then_stats(tcg, mode, width)
    tcg.page.locator("[data-testid=opponent-toggle]").first.click()
    rounds = tcg.page.locator("[data-testid=opponent-round]")
    rounds.first.wait_for(state="visible")
    tcg.settle()
    check(tcg, f"stats-opponents-open-{mode}{'-narrow' if width else ''}", tmp_path)
    rounds.first.click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))


def names(app) -> list[str]:
    return [row.strip() for row in app.page.locator(".opponent-name").all_inner_texts()]


def test_the_people_are_searched_sorted_and_narrowed(tcg):
    """A search finds one person, the worst win rate can come first, and a minimum nobody meets can be cleared."""
    imported_then_stats(tcg, "light", 0)
    everyone = names(tcg)
    tcg.page.locator("[data-testid=list-search]").fill(everyone[-1].upper())
    tcg.settle()
    assert names(tcg) == [everyone[-1]]
    tcg.page.locator("[data-testid=list-search]").fill("")
    tcg.tap("list-order")
    tcg.tap("list-order-option-worst")
    tcg.settle()
    rates = [int(r.strip().rstrip("%")) for r in tcg.page.locator("[data-testid=rate-badge]").all_inner_texts()]
    assert rates == sorted(rates) and len(rates) == len(everyone), rates
    tcg.tap("list-minimum")
    tcg.tap("list-minimum-option-10")
    tcg.settle()
    assert names(tcg) == []
    tcg.tap("list-clear")
    tcg.settle()
    assert len(names(tcg)) == len(everyone)
    tcg.go("/events")
    tcg.go("/stats")
    assert "Worst win rate" in tcg.page.locator("[data-testid=list-order]").inner_text(), "the order is remembered"
