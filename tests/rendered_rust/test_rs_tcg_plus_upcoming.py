#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 06:00:00.000000
Revised: 2026/12/23 15:00:30.195662
The Upcoming tab of From TCG+ (item 55), rendered against the local fake of TCG+ (fake_tcg_plus.py), never the real
site: the tab opens with the events the public search lists (no sign-in for the search), the radius buttons save their
choice, and the tab opened last is the tab shown again.
"""

import pytest
from playwright.sync_api import expect
from tcg_plus_support import PLAYED, check, import_row, open_list, sign_in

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
def test_upcoming_lists_the_events_near_the_store(tcg, mode, width, lang, label, tmp_path):
    tcg.show("/settings", mode=mode, width=width, lang=lang)
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)  # the store's place is kept from the import
    tcg.page.locator("[data-testid=tcg-plus-tab-upcoming]").click()
    rows = tcg.page.locator("[data-testid=tcg-plus-upcoming-row]")
    expect(rows.first).to_be_visible()
    # the fixture's eight events without the online one and the one that can't be entered, and the one entered
    assert rows.count() == 7, rows.count()
    check(tcg, f"tcg-plus-upcoming-{label}", tmp_path)


def test_the_radius_choice_is_shown_and_kept(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    tcg.page.locator("[data-testid=tcg-plus-tab-upcoming]").click()
    button = tcg.page.locator("[data-testid=tcg-plus-upcoming-km-10]")
    button.click()
    expect(button).to_have_attribute("aria-pressed", "true")
    tcg.page.locator("[data-testid=tcg-plus-tab-mine]").click()
    tcg.page.locator("[data-testid=tcg-plus-tab-upcoming]").click()
    expect(tcg.page.locator("[data-testid=tcg-plus-upcoming-km-10]")).to_have_attribute("aria-pressed", "true")


def test_the_upcoming_tab_opened_last_is_shown_again(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    tcg.page.locator("[data-testid=tcg-plus-tab-upcoming]").click()
    tcg.show("/settings")
    tcg.go("/tcg-plus")  # not open_list, which picks the other tab
    expect(tcg.page.locator("[data-testid=tcg-plus-tab-upcoming]")).to_have_attribute("aria-selected", "true")
