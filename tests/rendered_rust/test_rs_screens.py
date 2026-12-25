#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.942497
Revised: 2026/12/25 18:00:04.469361

Every screen as rendered, against reviewed baselines (rs_checks.py), in light and dark, at the narrowest window and in
the longest locales (Spanish and Galician); and every text on each at a 4.5:1 contrast or better.
"""

import pytest

from rs_checks import low_contrast, matches_app_baseline, workspace_version

pytestmark = pytest.mark.snapshot

# name: (route, mode, window width, language)
STATES = {
    "events-dark": ("/events", "dark", 0, "en"),
    "events-light": ("/events", "light", 0, "en"),
    # the README's light halves (packaging/screenshots.py)
    "event-light": ("/event/{newest}", "light", 0, "en"),
    "stats-light": ("/stats", "light", 0, "en"),
    "settings-light": ("/settings", "light", 0, "en"),
    "events-dark-narrow": ("/events", "dark", 360, "en"),
    "event-dark": ("/event/{newest}", "dark", 0, "en"),
    "event-light-narrow": ("/event/{newest}", "light", 360, "en"),
    "stats-dark": ("/stats", "dark", 0, "en"),
    "stats-light-narrow": ("/stats", "light", 360, "en"),
    "settings-dark": ("/settings", "dark", 0, "en"),
    "settings-light-narrow": ("/settings", "light", 360, "en"),
    "settings-dark-narrow-es": ("/settings", "dark", 360, "es"),
    "settings-light-narrow-gl": ("/settings", "light", 360, "gl"),
    "events-dark-narrow-es": ("/events", "dark", 360, "es"),
    "events-light-narrow-gl": ("/events", "light", 360, "gl"),
    "event-dark-narrow-es": ("/event/{newest}", "dark", 360, "es"),
    "event-light-narrow-gl": ("/event/{newest}", "light", 360, "gl"),
    "stats-dark-narrow-es": ("/stats", "dark", 360, "es"),
    "stats-light-narrow-gl": ("/stats", "light", 360, "gl"),
    "simulator-empty-dark": ("/simulator", "dark", 0, "en"),
}

# the simulator with a field typed in: (mode, window width, language)
SIMULATOR = [("dark", 0, "en"), ("light", 0, "en"), ("light", 360, "en"), ("dark", 360, "es"), ("light", 360, "gl")]

MODES = ["light", "dark"]


def off_the_edge(page) -> list[str]:
    """The controls that reach past the left or right edge of the page (a filter button did on 360 dp phones)."""
    return page.evaluate(
        """() => [...document.querySelectorAll('button, input, select, textarea, a')]
            .map(e => [e, e.getBoundingClientRect()])
            .filter(([, r]) => r.width > 0 && (r.left < -1 || r.right > document.documentElement.clientWidth + 1))
            .map(([e, r]) => `${e.dataset.testid || e.tagName} ${Math.round(r.left)}..${Math.round(r.right)}`)"""
    )


def check(app, name, tmp_path):
    problems = low_contrast(app.page)
    outside = off_the_edge(app.page)
    assert not outside, f"{name}: cut off at the side of the screen: {outside}"
    matches_app_baseline(app, name, tmp_path)
    assert not problems, f"{name}: text below 4.5:1: {problems}"


@pytest.mark.parametrize("name", list(STATES))
def test_screen_matches_baseline_and_reads_clearly(shown, name, tmp_path):
    route, mode, width, lang = STATES[name]
    shown.show(route, mode=mode, width=width, lang=lang)
    check(shown, name, tmp_path)


@pytest.mark.parametrize("mode", MODES)
def test_open_event_filters(shown, mode, tmp_path):
    shown.show("/events", mode=mode)
    shown.tap("event-filter-toggle")
    shown.page.wait_for_selector("[data-testid=filter-dropdowns]")
    check(shown, f"events-filters-{mode}", tmp_path)


@pytest.mark.parametrize("mode", MODES)
def test_the_leader_picker(shown, mode, tmp_path):
    shown.show("/event/{newest}", mode=mode, width=360)
    shown.tap("add-round")
    shown.page.wait_for_selector("[data-testid=leader-picker]")
    check(shown, f"picker-{mode}-narrow", tmp_path)


@pytest.mark.parametrize("mode", MODES)
def test_an_open_round(shown, mode, tmp_path):
    shown.show("/event/{newest}", mode=mode)
    shown.page.locator("[data-testid=round-1] [data-testid=round-head]").click(position={"x": 14, "y": 14})
    shown.page.wait_for_selector("[data-testid=round-1].open")
    shown.page.locator("[data-testid=round-1]").scroll_into_view_if_needed()
    check(shown, f"round-open-{mode}", tmp_path)


@pytest.mark.parametrize("mode", MODES)
def test_the_top_cut_best_of_3_and_the_bye(shown, mode, tmp_path):
    thursday = shown.show("/event/{newest}", mode=mode) - 1
    shown.go(f"/event/{thursday}")
    shown.page.locator("[data-testid=round-5]").scroll_into_view_if_needed()
    check(shown, f"round-top-cut-{mode}", tmp_path)
    shown.go(f"/event/{thursday - 2}")  # Treasure Cup Madrid opens with a bye
    check(shown, f"round-bye-{mode}", tmp_path)


@pytest.mark.parametrize(("mode", "width", "lang"), SIMULATOR)
def test_the_simulator_with_a_field(shown, mode, width, lang, tmp_path):
    shown.show("/simulator", mode=mode, width=width, lang=lang)
    box = shown.page.locator("[data-testid=sim-players] input")
    box.fill("32")
    box.evaluate("el => el.blur()")  # kept on leaving, with no field focused in the picture
    shown.page.wait_for_selector("[data-testid=sim-table]")
    shown.page.wait_for_selector("[data-testid=tops]")  # 3-1 of five rounds so far
    shown.settle()
    narrow = "-narrow" if width else ""
    check(shown, f"simulator-{mode}{narrow}-{lang}", tmp_path)


@pytest.mark.parametrize(("mode", "width", "lang"), SIMULATOR)
def test_the_tops_of_a_record_so_far(shown, mode, width, lang, tmp_path):
    """The lower half of the tab: a big field, its last row and what the answer rests on."""
    shown.show("/simulator", mode=mode, width=width, lang=lang)
    box = shown.page.locator("[data-testid=sim-players] input")
    box.fill("300")
    box.evaluate("el => el.blur()")
    shown.page.wait_for_selector("[data-testid=tops]")
    shown.settle()
    shown.page.locator("[data-testid=tops]").evaluate("el => el.scrollIntoView({block: 'end'})")
    narrow = "-narrow" if width else ""
    check(shown, f"simulator-tops-{mode}{narrow}-{lang}", tmp_path)


STATS_VIEWS = [("light", 0, "en"), ("dark", 0, "en"), ("light", 360, "gl"), ("dark", 360, "es")]


@pytest.mark.parametrize(("mode", "width", "lang"), STATS_VIEWS)
def test_the_matchups_view(shown, mode, width, lang, tmp_path):
    shown.show("/stats", mode=mode, width=width, lang=lang)
    shown.tap("stats-view-matchups")
    shown.settle()
    narrow = "-narrow" if width else ""
    check(shown, f"stats-matchups-{mode}{narrow}-{lang}", tmp_path)


TOPS = [("light", 0, "en"), ("dark", 0, "en"), ("light", 360, "en"), ("dark", 360, "es"), ("light", 360, "gl")]


@pytest.mark.parametrize(("mode", "width", "lang"), TOPS)
def test_the_tops_while_the_event_is_played(shown, mode, width, lang, tmp_path):
    shown.show("/event/{newest}", mode=mode, width=width, lang=lang)
    box = shown.page.locator("[data-testid=placement] input").first
    box.fill("")
    box.evaluate("el => el.blur()")  # saved on leaving, with no other field focused in the picture
    shown.page.wait_for_selector("[data-testid=tops]")
    shown.settle()
    # scrolled to the section, below the top bar that stays over the page
    shown.page.locator("[data-testid=tops-section]").evaluate(
        "el => { el.style.scrollMarginTop = '76px'; el.scrollIntoView({block: 'start'}); "
        "el.style.scrollMarginTop = ''; }"
    )
    narrow = "-narrow" if width else ""
    check(shown, f"event-tops-{mode}{narrow}-{lang}", tmp_path)


@pytest.mark.parametrize("mode", MODES)
def test_the_delete_dialog(shown, mode, tmp_path):
    shown.show("/event/{newest}", mode=mode)
    shown.tap("event-menu")
    shown.tap("delete-event")
    shown.page.wait_for_selector("[data-testid=confirm]")
    check(shown, f"delete-dialog-{mode}", tmp_path)


@pytest.mark.parametrize("route", ["/events", "/stats"])
@pytest.mark.parametrize("mode", MODES)
def test_empty_screens(shown, route, mode, tmp_path):
    shown.show(route, mode=mode)
    shown.call("clear")
    shown.wait_state(lambda s: not s["events"])
    check(shown, f"empty{route.replace('/', '-')}-{mode}", tmp_path)


# Settings › About: both brightnesses, the three languages, at the narrowest window
ABOUT = [("light", "en"), ("dark", "en"), ("dark", "es"), ("light", "gl")]


@pytest.mark.parametrize(("mode", "lang"), ABOUT)
def test_the_about_section(shown, mode, lang, tmp_path):
    shown.show("/settings", mode=mode, width=360, lang=lang)
    shown.page.locator("[data-testid=about]").scroll_into_view_if_needed()
    shown_logo = shown.page.evaluate(
        "[...document.querySelectorAll('.brand-logo')].filter(i => getComputedStyle(i).display !== 'none')"
        ".map(i => i.className)"
    )
    assert shown_logo == [f"brand-logo on-{mode}"], shown_logo
    shown_version = shown.page.locator("[data-testid=about-version]").inner_text()
    assert f" {workspace_version()} · " in shown_version, shown_version  # painted over in the capture
    check(shown, f"about-{mode}-{lang}-narrow", tmp_path)


@pytest.mark.parametrize(("mode", "width"), [("light", 0), ("dark", 0), ("dark", 360), ("light", 360)])
def test_the_logo_full_screen(shown, mode, width, tmp_path):
    """About's logo double tapped, once its animations have played: the Champion over the page's own background."""
    shown.show("/settings", mode=mode, width=width)
    logo = shown.page.locator("[data-testid=about] [data-testid=logo]")
    logo.scroll_into_view_if_needed()
    logo.dblclick()
    shown.page.locator("#showcase").wait_for(state="visible")
    shown.page.evaluate("document.activeElement.blur()")  # no focus ring in the picture
    # the cheer starts a frame after the Champion is drawn, so the animations are waited for as they end (none
    # finished early): a capture mid-cheer differed from the picture of the finished pose by 189 to 551 px
    shown.page.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")
    shown.page.wait_for_function(
        "() => document.getAnimations().every(a => a.playState !== 'running' && a.playState !== 'pending')"
    )
    shown.settle()
    narrow = "-narrow" if width else ""
    check(shown, f"logo-full-screen-{mode}{narrow}", tmp_path)


@pytest.mark.parametrize(("mode", "lang"), ABOUT)
def test_the_open_licence(shown, mode, lang, tmp_path):
    """What isn't Breren's is under the app's own licence, seen only once that is opened."""
    shown.show("/settings", mode=mode, width=360, lang=lang)
    others = shown.page.locator("[data-testid=third-party]")
    assert not others.is_visible()
    shown.tap("licence-app-summary")
    shown.page.locator("[data-testid=licence-app] > .licence-body").wait_for(timeout=15_000)
    shown.page.evaluate("document.querySelector('[data-testid=third-party]').scrollIntoView({block: 'center'})")
    assert others.is_visible()
    check(shown, f"licence-open-{mode}-{lang}-narrow", tmp_path)


def test_every_licence_opens_in_place(shown):
    """Each licence text is fetched from the app's own assets when its section opens, on every target."""
    shown.show("/settings", mode="light")
    for testid, words in [
        ("licence-app", "PayBack"),
        ("licence-poppins", "SIL OPEN FONT LICENSE"),
        ("licence-icons", "Copyright Google LLC"),
        ("licence-jester", "MIT License"),
        ("licence-crates", "Apache License"),
    ]:
        shown.page.locator(f"[data-testid={testid}-summary]").click()
        body = shown.page.locator(f"[data-testid={testid}] > .licence-body")
        body.wait_for(timeout=15_000)
        assert words in body.inner_text(), f"{testid}: {body.inner_text()[:300]}"
