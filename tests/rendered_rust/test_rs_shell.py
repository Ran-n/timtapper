#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.969564
Revised: 2026/12/27 14:04:10.357702

The shell and the tabs, tapped as a person does: the navigation, Settings' look (theme swatches, mode, language),
the events list's search, filters and new event, the logo's cheer and About's logo full screen, the leader picker's
colour dots, and the Stats tab. The cases of the Python app's tests/rendered/test_rendered.py and
tests/ui/test_shell.py, test_events_list.py.
"""

import re
from urllib.parse import urlsplit

import pytest
from playwright.sync_api import expect

from rs_checks import choose, css_var, low_contrast, matches_app_baseline

pytestmark = pytest.mark.regression

# any web address the app's log names (the quote, bracket and comma ends of a logged URL are not part of it)
LOGGED_URL = re.compile(r"https?://[^\s\"'<>),\]]+")
LOCAL_HOSTS = ("127.0.0.1", "localhost")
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


SCREEN_STYLESHEETS = [
    "shared",
    "events",
    "event",
    "stats",
    "simulator",
    "settings",
    "tcg_plus",
]  # every build links all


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
    choose(shown, "language", "es")
    shown.wait_state(lambda s: s["lang"] == "es")
    assert shown.page.locator("[data-testid=nav-settings]").inner_text().strip().endswith("Ajustes")


OWN_NAMES = {"en": "English", "es": "Español", "gl": "Galego"}


def open_languages(app):
    app.page.locator("[data-testid=language]").click()
    app.page.wait_for_selector("#language-list:not([hidden])")


def test_each_language_is_listed_with_its_flag_and_its_own_name(shown):
    shown.show("/settings", lang="gl")
    open_languages(shown)
    for code, name in OWN_NAMES.items():
        option = shown.page.locator(f"[data-testid=language-option-{code}]")
        assert option.inner_text().strip() == name
        box = option.locator("img.flag").bounding_box()
        assert abs(box["width"] / box["height"] - 1.5) < 0.05, box
        assert option.locator("img.flag").evaluate("(flag) => flag.complete && flag.naturalWidth > 0"), code
    expect(shown.page.locator("[data-testid=language-option-gl]")).to_have_attribute("aria-selected", "true")
    expect(shown.page.locator("[data-testid=language]")).to_have_attribute("aria-label", "Idioma: Galego")


def test_back_closes_the_list_of_languages_without_a_change(shown):
    shown.show("/settings")
    open_languages(shown)
    assert back(shown) == "handled"
    expect(shown.page.locator("[data-testid=language]")).to_have_attribute("aria-expanded", "false")
    assert shown.state()["screen"] == "/settings" and shown.state()["lang"] == "en"


@pytest.mark.snapshot
@pytest.mark.parametrize("mode", ["light", "dark"])
def test_the_list_of_languages_matches_the_app(shown, mode, tmp_path):
    shown.show("/settings", mode=mode)
    open_languages(shown)
    matches_app_baseline(shown, f"languages-open-{mode}", tmp_path)


@pytest.mark.parametrize("mode", ["light", "dark"])
@pytest.mark.parametrize("lang", list(OWN_NAMES))
def test_the_list_of_languages_reads_clearly_in_every_theme(shown, lang, mode):
    shown.show("/settings", mode=mode, lang=lang)
    themes = shown.page.locator("[data-testid^=theme-]:not([data-testid=theme-style])")
    names = [themes.nth(i).get_attribute("data-testid").removeprefix("theme-") for i in range(themes.count())]
    assert len(names) == 8
    for theme in names:
        shown.call("appearance", theme=theme)
        shown.wait_state(lambda s, theme=theme: s["theme"] == theme)
        open_languages(shown)
        assert not low_contrast(shown.page), theme
        shown.page.keyboard.press("Escape")
        expect(shown.page.locator("[data-testid=language]")).to_have_attribute("aria-expanded", "false")


def test_tapping_the_filter_button_opens_the_dropdowns_in_place(shown):
    shown.show("/events")
    assert shown.page.locator("[data-testid=filter-dropdowns]").count() == 0
    shown.tap("event-filter-toggle")
    assert shown.page.locator("[data-testid=filter-dropdowns]").is_visible()
    choose(shown, "filter-type", "regional")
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
    choose(shown, "filter-type", "regional")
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


ABOUT_LOGO = "[data-testid=about] [data-testid=logo]"


def cheers(app, logo):
    """How many times `logo` was tapped, as the logo counts them."""
    return int(app.page.locator(logo).get_attribute("data-cheers"))


def test_a_tap_on_the_logo_makes_the_champion_cheer_where_he_stands(shown):
    shown.show("/events")
    top = ".top-bar [data-testid=logo]"
    shown.page.locator(top).click()
    champion = shown.page.locator(f"{top} .champion")
    expect(champion).to_have_class("champion cheer-a")
    running = shown.page.evaluate(
        "[...document.querySelectorAll('.top-bar .champion *')].flatMap(e => e.getAnimations())"
        ".map(a => a.animationName)"
    )
    assert {"cheer-jump-a", "cheer-wave-l-a", "cheer-wave-r-a", "cheer-kick-l-a", "cheer-crown-a"} <= set(running), (
        running
    )
    shown.page.locator(top).click()
    expect(champion).to_have_class("champion cheer-b")  # a second tap starts him again
    assert shown.state()["screen"] == "/events" and shown.call("dialogs")["showcase"] is False, (
        "only the About logo opens"
    )


CHEER_ENDS = """() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(
    [...document.querySelectorAll('.top-bar .champion *')].flatMap(e => e.getAnimations())
        .map(a => a.effect.getComputedTiming().endTime)))))"""


def test_the_cheer_ends_and_he_stands_as_drawn(shown):
    """The cheer's animations are read two frames after the class is set: they end and leave the list on their own
    (no fill), so a read straight after the click raced the cheer's start and its end on a slow phone."""
    shown.show("/events")
    shown.page.locator(".top-bar [data-testid=logo]").click()
    expect(shown.page.locator(".top-bar [data-testid=logo] .champion")).to_have_class(re.compile("cheer-"))
    ends = shown.page.evaluate(CHEER_ENDS)
    assert ends and all(end < 2000 for end in ends), f"every part stops within 2 s: {ends}"
    shown.page.evaluate("document.getAnimations().forEach(a => a.finish())")
    left = shown.page.evaluate(
        "[...document.querySelectorAll('.top-bar .champion *')].flatMap(e => e.getAnimations()).length"
    )
    assert left == 0, "nothing holds him once the cheer has played"


def open_the_logo(app):
    """Settings › About's logo double tapped: the logo full screen."""
    app.show("/settings")
    logo = app.page.locator(ABOUT_LOGO)
    logo.scroll_into_view_if_needed()
    logo.dblclick()
    app.page.locator("#showcase").wait_for(state="visible")
    app.settle()
    assert app.call("dialogs")["showcase"] is True


def test_a_double_tap_on_the_about_logo_opens_it_full_screen_where_he_cheers(shown):
    open_the_logo(shown)
    big = shown.page.locator("#showcase [data-testid=logo] .champion")
    expect(big).to_have_class("champion cheer-a")
    shown.page.locator("#showcase [data-testid=logo]").click()
    expect(big).to_have_class("champion cheer-b")
    assert shown.call("dialogs")["showcase"] is True, "a tap on him cheers again rather than closing"


def test_a_tap_beside_him_or_the_close_button_closes_the_logo(shown):
    for way_out in ["showcase-name", "showcase-close"]:
        open_the_logo(shown)
        assert shown.page.evaluate("document.activeElement.dataset.testid") == "showcase-close", "focus moves in"
        shown.page.locator(f".{way_out}" if way_out == "showcase-name" else f"[data-testid={way_out}]").click()
        shown.page.locator("#showcase").wait_for(state="detached")
        assert shown.call("dialogs")["showcase"] is False, way_out


def test_escape_closes_the_logo_and_gives_the_focus_back_to_it(shown):
    open_the_logo(shown)
    shown.page.keyboard.press("Escape")
    shown.page.locator("#showcase").wait_for(state="detached")
    expect(shown.page.locator(ABOUT_LOGO)).to_be_focused()


def test_the_page_under_the_logo_holds_still_and_scrolls_again_once_it_closes(shown):
    open_the_logo(shown)
    assert shown.page.evaluate("getComputedStyle(document.documentElement).overflow") == "hidden"
    shown.tap("showcase-close")
    shown.page.locator("#showcase").wait_for(state="detached")
    assert shown.page.evaluate("document.documentElement.style.overflow") == ""


def test_back_closes_the_logo_and_stays_on_settings(shown):
    open_the_logo(shown)
    assert back(shown) == "handled"
    shown.page.locator("#showcase").wait_for(state="detached")
    assert shown.state()["screen"] == "/settings", "back closed the logo, not the app"


def test_a_driven_build_never_goes_online(shown):
    """The driven app's leader update fails as an offline one does, and its log shows that it asked only this machine's
    closed port: the rendered tests never reach a third-party site (a failed fetch alone proves nothing)."""
    shown.show("/settings")
    shown.tap("update-leaders")
    notice = shown.wait_state(lambda s: s["notice"], timeout=20)["notice"]
    assert notice.startswith("Could not"), notice
    log = shown.log_text()
    assert LOCAL_SOURCE in log, "the app never named its local leader source in its log"
    outside = [url for url in LOGGED_URL.findall(log) if not is_this_machine(url)]
    assert not outside, f"the driven app logged other addresses: {outside[:5]}"


def is_this_machine(url: str) -> bool:
    """Whether a logged address names this machine: its loopback, by host (not by a prefix of the port)."""
    return urlsplit(url).hostname in LOCAL_HOSTS
