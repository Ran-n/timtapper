#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.969564
Revised: 2026/12/20 12:27:09.282671

The shell and the tabs, tapped as a person does: the navigation, Settings' look (theme swatches, mode, language),
the events list's search, filters and new event, the leader picker's colour dots, and the Stats tab. The cases of
the Python app's tests/rendered/test_rendered.py and tests/ui/test_shell.py, test_events_list.py.
"""

import re

import pytest
from playwright.sync_api import expect

from rs_checks import css_var

pytestmark = pytest.mark.regression

# any web address the app's log names (the quote, bracket and comma ends of a logged URL are not part of it)
LOGGED_URL = re.compile(r"https?://[^\s\"'<>),\]]+")
LOCAL_SOURCE = "http://127.0.0.1:1"  # the closed address a driven build's leader and update sources point at


def tiles(app, expected):
    """Waits for the list to show `expected` events (a search redraws it off the input's turn)."""
    expect(app.page.locator(".event-tile")).to_have_count(expected)
    return expected


def test_the_navigation_bar_switches_tabs(shown):
    shown.show("/events")
    for tab in ["stats", "simulator", "settings", "events"]:
        shown.tap(f"nav-{tab}")
        shown.wait_state(lambda s, tab=tab: s["screen"] == f"/{tab}")


def scroll_by(app, pixels: int) -> int:
    """Wheels the page down by `pixels` and waits for it to come to rest: a smooth scroll still running when the screen
    changes carries on into the next one. Returns where it stopped."""
    app.page.mouse.wheel(0, pixels)
    app.page.wait_for_function("window.scrollY > 0")
    at = None
    for _ in range(50):
        app.page.wait_for_timeout(100)
        now = app.page.evaluate("window.scrollY")
        if now == at:
            return now
        at = now
    raise AssertionError(f"the page never came to rest (last at {at})")


@pytest.mark.regression
def test_an_event_opens_at_its_top_and_the_list_comes_back_where_it_was(shown):
    """The desktop and Android web views kept one scroll position as the router swapped screens: an event opened from
    far down the list showed its page scrolled as far, and going back put the list wherever the event had been."""
    shown.show("/events", width=360)
    scroll_by(shown, 2000)
    tile = shown.page.locator(".event-tile").last
    tile.hover()  # moves the page when a bar covers the tile's middle, as the click would
    left_at = shown.page.evaluate("window.scrollY")
    assert left_at > 0
    tile.click()
    shown.wait_state(lambda s: s["screen"].startswith("/event/"))
    shown.page.wait_for_function("window.scrollY === 0")
    scroll_by(shown, 300)
    shown.tap("back")
    shown.wait_state(lambda s: s["screen"] == "/events")
    shown.page.wait_for_function(f"Math.abs(window.scrollY - {left_at}) <= 1")
    shown.go("/stats")
    shown.page.wait_for_function("window.scrollY === 0")


SCREEN_STYLESHEETS = ["shared", "events", "event", "stats", "simulator", "settings"]


def stylesheets(app):
    """The stylesheet links on the page, by file name without its content hash (`stats-dxh1a2b.css` is `stats`)."""
    hrefs = app.page.evaluate("[...document.querySelectorAll('link[rel=stylesheet]')].map(l => l.href)")
    return sorted(href.rsplit("/", 1)[-1].split("-dxh")[0].removesuffix(".css") for href in hrefs)


def test_every_screens_stylesheet_is_there_from_the_start_and_stays(shown):
    newest = shown.show("/events")
    expected = sorted(SCREEN_STYLESHEETS)
    assert stylesheets(shown) == expected, "a tab opened for the first time would be drawn unstyled"
    for route in ["/stats", "/simulator", "/settings", f"/event/{newest}", "/events", "/stats"]:
        shown.go(route)
        assert stylesheets(shown) == expected, f"after {route}: a screen left took a stylesheet away, or added one"


def test_tapping_a_swatch_switches_the_whole_app_to_that_theme(shown):
    shown.show("/settings")
    before = css_var(shown, "bg")
    shown.tap("theme-nord")
    assert shown.wait_state(lambda s: s["theme"] == "nord")
    assert css_var(shown, "bg") != before, "the page restyled"


def test_the_mode_segments_switch_light_and_dark(shown):
    shown.show("/settings", mode="dark")
    dark = css_var(shown, "bg")
    shown.tap("mode-light")
    shown.wait_state(lambda s: s["mode"] == "light")
    assert css_var(shown, "bg") != dark
    shown.tap("mode-dark")
    assert css_var(shown, "bg") == dark


def test_every_theme_swatch_previews_its_own_colours_in_a_two_column_grid(shown):
    shown.show("/settings", width=360)
    swatches = shown.page.locator("[data-testid^=theme-]:not([data-testid=theme-style])")
    assert swatches.count() == 8
    lefts = {round(swatches.nth(i).bounding_box()["x"]) for i in range(swatches.count())}
    assert len(lefts) == 2, lefts


def test_choosing_a_language_translates_the_app(shown):
    shown.show("/settings")
    shown.page.locator("[data-testid=language] select").select_option("es")
    shown.wait_state(lambda s: s["lang"] == "es")
    assert shown.page.locator("[data-testid=nav-settings]").inner_text().strip().endswith("Ajustes")


def test_tapping_the_filter_button_opens_the_dropdowns_in_place(shown):
    shown.show("/events")
    assert shown.page.locator("[data-testid=filter-dropdowns]").count() == 0
    shown.tap("event-filter-toggle")
    assert shown.page.locator("[data-testid=filter-dropdowns]").is_visible()
    shown.page.locator("[data-testid=filter-type] select").select_option("regional")
    shown.settle()
    tiles(shown, 1)


def test_search_narrows_the_list(shown):
    shown.show("/events")
    shown.page.locator("[data-testid=event-search] input, input[data-testid=event-search]").first.fill("locals")
    shown.settle()
    tiles(shown, 2)


def test_a_new_event_left_untouched_is_dropped(shown):
    shown.show("/events")
    shown.tap("new-event")
    state = shown.wait_state(lambda s: s["screen"].startswith("/event/"))
    assert len(state["events"]) == 6
    shown.tap("back")
    shown.wait_state(lambda s: s["screen"] == "/events" and len(s["events"]) == 5)


def test_colour_dots_fit_one_row_at_the_narrowest_width(shown):
    shown.show("/event/{newest}", width=360)
    shown.tap("add-round")
    shown.page.wait_for_selector("[data-testid=color-filters]")
    dots = shown.page.locator("[data-testid=color-filters] [data-testid^=color-]")
    tops = {round(dots.nth(i).bounding_box()["y"]) for i in range(dots.count())}
    assert dots.count() == 6 and len(tops) == 1, tops
    # the events list's search grows to fill its row; the picker's must not fill the sheet
    search = shown.page.locator("[data-testid=leader-picker] .field.search").bounding_box()
    assert search["height"] <= 56, search


def test_tapping_dots_selects_and_filters(shown):
    shown.show("/event/{newest}")
    shown.tap("add-round")
    shown.page.wait_for_selector("[data-testid^=pick-]")

    def leaders_in_list() -> int:
        """The leaders the list holds: the total the "more" line names when it cuts the list short (its count of
        rows is capped), else the rows shown."""
        shown.settle()
        more = shown.page.locator("[data-testid=more-leaders]")
        if more.count():
            return int(re.findall(r"\d+", more.inner_text())[1])
        return shown.page.locator("[data-testid^=pick-]").count()

    everyone = leaders_in_list()
    shown.page.locator("[data-testid=color-filters] [data-testid^=color-]").first.click()
    shown.settle()
    assert 0 < leaders_in_list() < everyone


def test_stats_follow_their_filters_and_share(shown):
    shown.show("/stats")
    record = shown.page.locator(".stat-tile").first.inner_text()
    shown.page.locator("[data-testid=filter-type] select").select_option("regional")
    shown.settle()
    assert shown.page.locator(".stat-tile").first.inner_text() != record
    before = len(shown.call("shared"))
    shown.tap("share-summary")
    for _ in range(100):
        if len(shown.call("shared")) > before:
            break
        shown.page.wait_for_timeout(100)
    assert shown.call("shared")[-1]["name"].endswith(".png")


def back(app):
    """What Android's back button does: the activity asks the page (packaging/android/MainActivity.kt)."""
    return app.page.evaluate("() => window.timtapperBack()")


def test_back_on_an_event_returns_to_the_screen_before(shown):
    newest = shown.show("/events")
    shown.tap(f"event-{newest}")
    shown.wait_state(lambda s: s["screen"] == f"/event/{newest}")
    assert back(shown) == "handled"
    shown.wait_state(lambda s: s["screen"] == "/events")


def test_back_on_a_tab_asks_once_then_leaves(shown):
    shown.show("/stats")
    assert back(shown) == "handled"
    shown.wait_state(lambda s: s["notice"] == "Press back again to exit")  # not a notice an earlier case left
    assert back(shown) == "exit"
    assert shown.state()["screen"] == "/stats", "the app itself stays as it was"


def test_a_driven_build_never_goes_online(shown):
    """The driven app's leader update fails as an offline one does, and its log shows that it asked only this machine's
    closed port: the rendered tests never reach a third-party site (a failed fetch alone proves nothing)."""
    shown.show("/settings")
    shown.tap("update-leaders")
    notice = shown.wait_state(lambda s: s["notice"], timeout=20)["notice"]
    assert notice.startswith("Could not"), notice
    log = shown.log_text()
    assert LOCAL_SOURCE in log, "the app never named its local leader source in its log"
    outside = [url for url in LOGGED_URL.findall(log) if not url.startswith(LOCAL_SOURCE)]
    assert not outside, f"the driven app logged other addresses: {outside[:5]}"
