#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 19:22:52.718576
Revised: 2026/12/23 15:00:29.406197

The Stats tab's Opponents section as rendered (TODO 46): the people of one imported TCG+ event (the fake's names only),
one row opened in place to its rounds, and a tap on a round opening its event. Light and dark, at 360 px and wide, on
every target.
"""

import pytest
from tcg_plus_support import PLAYED, check, import_row, open_list, sign_in

pytestmark = pytest.mark.snapshot

LOOKS = [("light", 0), ("dark", 0), ("light", 360), ("dark", 360)]


def imported_then_stats(app, mode: str, width: int) -> None:
    """The fake's event imported, then the Stats tab, its Opponents section in view."""
    app.show("/settings", mode=mode, width=width)
    sign_in(app)
    open_list(app)
    import_row(app, PLAYED)
    app.go("/stats")
    section = app.page.locator("[data-testid=opponent]").first
    section.wait_for(state="visible")
    app.settle()  # the tab puts its own scroll back once it is drawn, which undid a scroll made before that
    section.scroll_into_view_if_needed()  # the section, not the page's top, is what the capture shows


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
