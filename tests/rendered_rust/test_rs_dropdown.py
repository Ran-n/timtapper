#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 19:49:22.909416
Revised: 2026/12/25 00:04:32.226860

The app's own dropdowns (dropdown.rs), tapped and typed as a person does: the list opens in the app, a pick or
an outside tap closes it, the keys move and pick, and no screen draws a native select. The leader filter opens the
leader picker with only the leaders the person has played.
"""

import pytest
from playwright.sync_api import expect

from rs_checks import matches_baseline

pytestmark = pytest.mark.regression


def open_filters(app):
    app.show("/events")
    app.tap("event-filter-toggle")
    app.page.wait_for_selector("[data-testid=filter-dropdowns]")


def field(app, testid):
    return app.page.locator(f"[data-testid={testid}]")


def test_a_tap_opens_the_app_list_and_a_pick_closes_it(shown):
    open_filters(shown)
    field(shown, "filter-type").click()
    expect(field(shown, "filter-type")).to_have_attribute("aria-expanded", "true")
    assert shown.page.locator("select").count() == 0, "no native select"
    field(shown, "filter-type-option-regional").click()
    shown.settle()
    expect(field(shown, "filter-type")).to_have_attribute("aria-expanded", "false")
    assert field(shown, "filter-type").inner_text().strip().endswith("Regional")


def test_the_keys_open_move_and_pick(shown):
    open_filters(shown)
    field(shown, "filter-type").focus()
    shown.page.keyboard.press("Alt+ArrowDown")
    expect(field(shown, "filter-type")).to_have_attribute("aria-expanded", "true")
    shown.page.keyboard.press("End")
    shown.page.keyboard.press("Enter")
    shown.settle()
    expect(field(shown, "filter-type")).to_have_attribute("aria-expanded", "false")
    expect(field(shown, "filter-type")).to_be_focused()


def test_escape_and_an_outside_tap_close_without_a_change(shown):
    open_filters(shown)
    before = field(shown, "filter-type").inner_text()
    field(shown, "filter-type").click()
    shown.page.keyboard.press("ArrowDown")
    shown.page.keyboard.press("Escape")
    expect(field(shown, "filter-type")).to_have_attribute("aria-expanded", "false")
    field(shown, "filter-type").click()
    # the outside tap goes to the page's left margin, level with the middle: the scrim covers it (the header and the
    # tab bar sit above the scrim, and the champion's tap is his own, so those are not outside)
    shown.page.mouse.click(2, shown.page.evaluate("window.innerHeight") // 2)  # a phone sets no viewport size
    expect(field(shown, "filter-type")).to_have_attribute("aria-expanded", "false")
    assert field(shown, "filter-type").inner_text() == before


def test_escape_in_a_list_of_the_leader_picker_closes_the_list_alone(shown):
    open_filters(shown)
    field(shown, "filter-leader").click()
    picker = shown.page.locator("[data-testid=leader-picker]")
    inner = picker.locator("[data-testid=set-filter]")
    inner.click()
    expect(inner).to_have_attribute("aria-expanded", "true")
    shown.page.keyboard.press("Escape")
    expect(inner).to_have_attribute("aria-expanded", "false")
    expect(picker).to_be_visible()
    shown.page.keyboard.press("Escape")
    expect(picker).to_have_count(0)


def test_tab_closes_the_list_and_moves_on(shown):
    open_filters(shown)
    before = field(shown, "filter-type").inner_text()
    field(shown, "filter-type").click()
    shown.page.keyboard.press("Tab")
    expect(field(shown, "filter-type")).to_have_attribute("aria-expanded", "false")
    expect(field(shown, "filter-type")).not_to_be_focused()
    assert field(shown, "filter-type").inner_text() == before


def test_a_shortcut_changes_no_choice(shown):
    open_filters(shown)
    before = field(shown, "filter-type").inner_text()
    field(shown, "filter-type").focus()
    shown.page.keyboard.press("Control+l")
    shown.settle()
    assert field(shown, "filter-type").inner_text() == before


def test_typing_a_letter_jumps_to_the_option_that_starts_with_it(shown):
    open_filters(shown)
    field(shown, "filter-type").focus()
    shown.page.keyboard.type("l")
    shown.settle()
    # the field's text is its label, then the value: the typed letter picks the option, so the value ends the text
    assert field(shown, "filter-type").inner_text().strip().endswith("Locals")


@pytest.mark.parametrize("mode", ["light", "dark"])
def test_an_open_list_matches_the_app(shown, mode, tmp_path):
    shown.show("/events", mode=mode)
    shown.tap("event-filter-toggle")
    field(shown, "filter-type").click()
    # the list is named by its id (dropdown.rs: `{testid}-list`), it carries no data-testid
    shown.page.wait_for_selector("#filter-type-list:not([hidden])")
    matches_baseline(shown.name, f"dropdown-open-{mode}", shown.capture(), out=tmp_path)


def test_the_leader_filter_opens_the_picker_with_your_leaders_and_all_leaders(shown):
    open_filters(shown)
    field(shown, "filter-leader").click()
    shown.page.wait_for_selector("[data-testid=leader-picker]")
    assert shown.page.locator("[data-testid=all-leaders]").count() == 1
    shown.page.locator("[data-testid=all-leaders]").click()
    shown.settle()
    assert shown.page.locator("[data-testid=leader-picker]").count() == 0


def test_the_set_filter_lists_each_set_and_its_stages(shown):
    # the demo's events are OP16, whose first structure deck (ST31 to ST36, 2026-07-31) makes OP16.1
    open_filters(shown)
    field(shown, "filter-set").click()
    expect(shown.page.locator('[data-testid="filter-set-option-OP16"]')).to_have_count(1)
    expect(shown.page.locator('[data-testid="filter-set-option-OP16.1"]')).to_have_count(1)
