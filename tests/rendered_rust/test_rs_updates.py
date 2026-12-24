#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 17:14:26.982658
Revised: 2026/12/24 10:49:10.626476

Settings › Updates and the update banner as rendered: every state a person can meet, its words, its buttons, its
look in light and dark against reviewed baselines, and 4.5:1 contrast. A driven build is a build from source and never
checks, so the driver's `updates` command puts the updater into each state (crates/ui/workspace/src/driver/updates.rs);
the web build has no updater and shows neither.
"""

import pytest
from playwright.sync_api import expect

from rs_checks import low_contrast, matches_app_baseline, workspace_version

pytestmark = pytest.mark.snapshot

MODES = ["light", "dark"]

# status: what Settings' status line says
STATUS_LINES = {
    "source": "This copy was built from source. Update it with git pull and a new build.",
    "google_play": "Google Play updates this copy of Timtapper.",
    "up_to_date": "Timtapper is up to date (checked 14:02).",
    "available": "Timtapper 1.6.0 is available (checked 14:02).",
    "no_build": "Timtapper 1.6.0 is out, but has no build for this system yet.",
    "skipped": "Timtapper 1.6.0 is available; you chose to skip it (checked 14:02).",
    "failed": "Couldn't check for updates: GitHub: the request timed out; GitLab: the server answered 503",
}


@pytest.fixture
def updates(shown):
    """The app with an updater (the web has none: its cases are the last test's), back to a source build after."""
    if shown.name == "web":
        pytest.skip("the web build has no updater: test_the_web_build_shows_no_updater covers it")
    yield shown
    shown.call("updates", status="source")


def put(app, **state) -> None:
    assert app.call("updates", **state) is True
    app.settle()


def check(app, name, tmp_path) -> None:
    problems = low_contrast(app.page)
    matches_app_baseline(app, name, tmp_path)
    assert not problems, f"{name}: text below 4.5:1: {problems}"


@pytest.mark.parametrize("status", list(STATUS_LINES))
def test_settings_says_what_the_last_check_found(updates, status):
    updates.show("/settings")
    put(updates, status=status)
    expect(updates.page.locator("[data-testid=update-version]")).to_have_text(f"Version {workspace_version()}")
    expect(updates.page.locator("[data-testid=update-status]")).to_have_text(STATUS_LINES[status])
    controls = updates.page.locator("[data-testid=update-check]")
    expect(controls).to_have_count(0 if status in {"source", "google_play"} else 1)
    expect(updates.page.locator("[data-testid=update-install-settings]")).to_have_count(int(status == "available"))
    expect(updates.page.locator("[data-testid=update-unskip]")).to_have_count(int(status == "skipped"))


@pytest.mark.parametrize("mode", MODES)
def test_settings_offers_the_update_and_explains_the_check(updates, mode, tmp_path):
    updates.show("/settings", mode=mode)
    put(updates, status="available")
    updates.page.locator("[data-testid=update-install-settings]").scroll_into_view_if_needed()
    expect(updates.page.locator("[data-testid=update-automatic] input")).to_be_checked(checked=False)
    check(updates, f"settings-updates-{mode}", tmp_path)


def test_the_drawn_daily_check_switch_turns_on_and_off_with_a_tap(updates):
    """The switch is drawn (Chrome 83 has no accent-color), so tapping its track must still flip the checkbox."""
    updates.show("/settings")
    put(updates, status="not_checked")  # a build from source shows no update controls
    switch = updates.page.locator("[data-testid=update-automatic]")
    switch.scroll_into_view_if_needed()
    box = switch.locator("input")
    expect(box).to_be_checked(checked=False)
    switch.locator(".switch-track").click()
    expect(box).to_be_checked()
    switch.locator(".switch-track").click()
    expect(box).to_be_checked(checked=False)


def test_a_failed_check_someone_asked_for_is_said_in_their_language(updates):
    updates.show("/settings", lang="es")
    put(updates, status="failed", error="check")
    alert = updates.page.locator("[data-testid=update-status] ~ [role=alert]")
    expect(alert).to_have_count(1)
    assert "GitHub" in alert.inner_text() and "Couldn't" not in alert.inner_text(), alert.inner_text()


@pytest.mark.parametrize("mode", MODES)
def test_the_banner_offers_the_update_on_every_screen(updates, mode, tmp_path):
    updates.show("/events", mode=mode)
    put(updates, status="available")
    banner = updates.page.locator("[data-testid=update-banner]")
    expect(banner.locator(".text")).to_have_text("Timtapper 1.6.0 is available.")
    for button in ["update-install", "update-skip", "update-hide"]:
        expect(banner.locator(f"[data-testid={button}]")).to_be_visible()
    check(updates, f"banner-available-{mode}", tmp_path)
    updates.go("/stats")
    expect(banner).to_be_visible()


def test_an_update_going_into_place_offers_no_cancel(updates):
    updates.show("/events")
    put(updates, status="available", task="installing")
    banner = updates.page.locator("[data-testid=update-banner]")
    expect(banner.locator(".text")).to_have_text("Installing Timtapper 1.6.0…")
    expect(banner.locator("button")).to_have_count(0)


@pytest.mark.parametrize(
    ("task", "words", "button"),
    [
        ("downloading", "Downloading Timtapper 1.6.0… 42 %", "update-cancel"),
        ("installed", "Timtapper 1.6.0 is installed. Restarting…", "update-restart"),
        ("handed_over", "Timtapper 1.6.0 was handed to Android's installer.", "update-retry"),
    ],
)
def test_the_banner_follows_the_download(updates, task, words, button):
    updates.show("/events")
    put(updates, status="available", task=task)
    banner = updates.page.locator("[data-testid=update-banner]")
    expect(banner.locator(".text")).to_have_text(words)
    expect(banner.locator("[data-testid=update-install]")).to_have_count(0)
    expect(banner.locator(f"[data-testid={button}]")).to_be_visible()


@pytest.mark.parametrize("mode", MODES)
def test_a_refused_download_says_why_and_where_to_get_it(updates, mode, tmp_path):
    updates.show("/events", mode=mode)
    put(updates, status="available", error="signature")
    expect(updates.page.locator("[data-testid=update-banner] .text")).to_have_text(
        "The download of Timtapper 1.6.0 isn't signed with Timtapper's release key, so it wasn't installed."
    )
    check(updates, f"banner-refused-{mode}", tmp_path)


def test_hiding_the_banner_keeps_it_hidden_for_that_version(updates):
    updates.show("/events")
    put(updates, status="available")
    updates.tap("update-hide")
    expect(updates.page.locator("[data-testid=update-banner]")).to_have_count(0)
    updates.go("/settings")
    expect(updates.page.locator("[data-testid=update-banner]")).to_have_count(0)
    expect(updates.page.locator("[data-testid=update-install-settings]")).to_have_count(1)


def test_the_web_build_shows_no_updater(shown):
    if shown.name != "web":
        pytest.skip("only the web build has no updater")
    shown.show("/settings")
    assert shown.call("updates", status="available") is False
    shown.settle()
    expect(shown.page.locator("[data-testid=update-version]")).to_have_count(0)
    expect(shown.page.locator("[data-testid=update-banner]")).to_have_count(0)
