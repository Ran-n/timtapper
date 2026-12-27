#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 17:10:00.000000
Revised: 2026/12/27 06:50:20.759728

Bandai TCG+ in Settings and the app's top bar as rendered (TODO 33, 46, 57): signed out and in (the compact account
card), the remember-e-mail switch, the sign-out that keeps the imported events, the initial on the Events top bar and
the list's name, and the web build with no TCG+ at all. The fake is fake_tcg_plus.py.
"""

import pytest
from playwright.sync_api import expect
from tcg_plus_support import (
    PLAYED,
    check,
    import_row,
    open_list,
    row_for,
    sign_in,
    stored_id,
)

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
def test_settings_section_signed_out_and_signed_in(tcg, mode, width, lang, label, tmp_path):
    tcg.show("/settings", mode=mode, width=width, lang=lang)
    sign_in_button = tcg.page.locator("[data-testid=tcg-plus-sign-in]")
    sign_in_button.wait_for(state="visible")
    sign_in_button.scroll_into_view_if_needed()  # the section, not the page's top, is what the capture shows
    check(tcg, f"tcg-plus-settings-out-{label}", tmp_path)
    sign_in(tcg)
    check(tcg, f"tcg-plus-settings-in-{label}", tmp_path)


def test_sign_out_keeps_the_imported_events(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    row_for(tcg, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    tcg.wait_state(lambda s: s["screen"].startswith("/event/"))
    event_id = stored_id(tcg)
    tcg.go("/settings")
    tcg.tap("tcg-plus-sign-out")  # asks inline first; the confirmation keeps the imported events
    tcg.page.wait_for_selector("[data-testid=tcg-plus-sign-out-confirm]")
    tcg.tap("tcg-plus-sign-out-confirm")
    tcg.page.wait_for_selector("[data-testid=tcg-plus-sign-in]")
    assert tcg.event(event_id)["name"]
    check(tcg, "tcg-plus-signed-out-kept-dark", tmp_path)


def test_the_web_build_has_no_tcg_plus(shown):
    if shown.name != "web":
        pytest.skip("only the web build hides TCG+")
    shown.show("/settings")
    assert shown.page.locator("[data-testid=tcg-plus-sign-in]").count() == 0
    assert shown.page.locator("[data-testid=tcg-plus-privacy]").count() == 0
    shown.show("/events")
    assert shown.page.locator("[data-testid=tcg-plus-entry]").count() == 0


def test_the_remember_switch_is_off_until_turned_on(tcg, tmp_path):
    tcg.show("/settings")
    sign_in(tcg)
    switch = tcg.page.locator("[data-testid=tcg-plus-remember-email] input")
    expect(switch).not_to_be_checked()
    check(tcg, "tcg-plus-remember-off-dark", tmp_path)
    tcg.tap("tcg-plus-remember-email")
    expect(switch).to_be_checked()
    check(tcg, "tcg-plus-remember-on-dark", tmp_path)


def test_the_events_top_bar_shows_the_initial_button_and_the_name_on_the_list(tcg, tmp_path):
    tcg.show("/events")
    entry = tcg.page.locator("[data-testid=tcg-plus-entry]")
    assert entry.count() == 0, "signed out: no entry in the top bar"
    tcg.go("/settings")
    sign_in(tcg)
    tcg.go("/events")
    entry.wait_for(state="visible")
    assert entry.get_attribute("aria-label") == "From TCG+ · Player A", entry.get_attribute("aria-label")
    check(tcg, "tcg-plus-entry-initial-dark", tmp_path)
    entry.click()
    tcg.wait_state(lambda s: s["screen"].startswith("/tcg-plus"))
    assert tcg.page.locator("[data-testid=tcg-plus-who-bar]").inner_text() == "Player A"
    tcg.page.wait_for_function("() => document.querySelectorAll('[data-testid=tcg-plus-row]').length === 3")
    check(tcg, "tcg-plus-screen-name-dark", tmp_path)
