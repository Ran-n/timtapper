#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 21:22:13.812061
Revised: 2026/12/23 15:22:18.674541

The Bandai TCG+ rendered flows' shared parts (TODO 46): the fake's fixtures, the driven app pointed at it and signed
in or out, the list and the import helpers, the live notices' helpers and the Android permission's. The flows are in
test_rs_tcg_plus.py (the Settings section, the list, imports, edits, sign-out) and test_rs_tcg_plus_live.py (the
live notices and the Android notifications).
"""

import re
import time

import pytest
from playwright.sync_api import TimeoutError as PlaywrightTimeoutError

from rs_android import PACKAGE
from rs_checks import low_contrast, matches_app_baseline

CONFIG = "tcg_plus_driven.txt"
LOCAL_HOSTS = ("127.0.0.1", "localhost")
BASE_LOGGED = re.compile(r"driven build: TCG\+ is at this address.*?base=(\S+)")
# the fake's events: 2001 entered (a team event, not played), 1001 and 1002 played (past)
ENTERED, PLAYED, BLOCKED = 2001, 1001, 1002
# a listed row shows its short name (never its id), crates/model/tcg_import/src/short_name.rs: the series title minus
# its game, type and date words, else the store's name ("Store Tournament" and "Regionals" are types, so the store
# stands)
TITLES = {ENTERED: "Madrid", PLAYED: "Store A", BLOCKED: "Store B"}


def check(app, name, tmp_path):
    problems = low_contrast(app.page)
    matches_app_baseline(app, name, tmp_path)
    assert not problems, f"{name}: text below 4.5:1: {problems}"


# writes a fixed day over today's in the page, in its texts and its date fields: (today, the fixed day), YYYY-MM-DD
FIXED_TODAY_JS = """([today, fixed]) => {
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (texts.nextNode()) {
    const text = texts.currentNode;
    if (text.data.includes(today)) text.data = text.data.split(today).join(fixed);
  }
  for (const field of document.querySelectorAll('input[type=date]')) if (field.value === today) field.value = fixed;
}"""


def check_on_a_fixed_day(app, name, tmp_path):
    """`check` for a page with an event of today: the picture shows a fixed day, so its baseline holds on every day."""
    app.page.evaluate(FIXED_TODAY_JS, [app.today(), "2026-12-21"])
    check(app, name, tmp_path)


def only_windows(app):
    if app.name == "web":
        pytest.skip("the web build has no TCG+")


SIGNED_IN = "() => document.querySelector('[data-testid=tcg-plus-who]')?.textContent.includes('Player A')"


def sign_in(app):
    """Signs in unless the app already is: the driven app keeps its sign-in between tests, and then the sign-in button
    is gone (Settings shows the account card instead)."""
    if app.page.evaluate(SIGNED_IN):
        return
    app.tap("tcg-plus-sign-in")
    app.page.wait_for_function(SIGNED_IN)


def sign_out(app):
    """Signs out if signed in: "Sign out" asks inline first, and the confirmation is what signs out."""
    if not app.page.locator("[data-testid=tcg-plus-sign-out]").count():
        return
    app.tap("tcg-plus-sign-out")
    app.tap("tcg-plus-sign-out-confirm")


def open_list(app):
    app.go("/tcg-plus")
    # the screen opens on the tab last shown, and on Upcoming while nothing is played: the list is "Your events"
    app.page.locator("[data-testid=tcg-plus-tab-mine]").click()
    try:
        app.page.wait_for_selector("[data-testid=tcg-plus-events]")
    except PlaywrightTimeoutError as error:  # the page says what it showed instead of the list
        body = app.page.inner_text("body")[:500]
        raise AssertionError(f"the TCG+ list never showed; the page says {body!r}") from error
    return app.page.locator("[data-testid=tcg-plus-row]")


def row_for(app, tcg_id):
    return app.page.locator("[data-testid=tcg-plus-row]", has_text=TITLES[tcg_id]).first


# a listed row holding the title that offers Open, which only an imported event does (whatever the language)
IMPORTED_ROW_JS = (
    "title => [...document.querySelectorAll('[data-testid=tcg-plus-row]')].some(r => "
    "r.textContent.includes(title) && r.querySelector('[data-testid=tcg-plus-open]'))"
)


def import_row(app, tcg_id):
    """Imports the listed event; waits until its row says it is imported."""
    row = row_for(app, tcg_id)
    if not row.count():
        listed = app.page.locator("[data-testid=tcg-plus-row]").all_text_contents()
        raise AssertionError(
            f"{TITLES[tcg_id]} is not listed; the rows say {listed!r}; the page says "
            f"{app.page.inner_text('body')[:400]!r}"
        )
    row.locator("[data-testid=tcg-plus-import]").click()
    try:
        app.page.wait_for_function(IMPORTED_ROW_JS, arg=TITLES[tcg_id], timeout=10_000)
    except PlaywrightTimeoutError as error:
        raise AssertionError(f"{TITLES[tcg_id]} never read Imported: {app.page.inner_text('body')[:600]!r}") from error
    app.settle()


def stored_id(app):
    """The stored event's id of the event route the app is on."""
    return int(app.state()["screen"].rsplit("/", 1)[1])


# the final results of an event: held back while it runs (TCG+'s "not played" answer), released when it is over
RESULTS = "/api/user/ranking/event_result/{}"
PAIRED = "Round {} is paired"


def open_event(app):
    """Opens the imported event's row and returns its stored id."""
    row_for(app, PLAYED).locator("[data-testid=tcg-plus-open]").click()
    app.wait_state(lambda s: s["screen"].startswith("/event/"))
    return stored_id(app)


def reopen(app, event_id):
    """Leaves the event and opens it again: its live watch starts at once (not after its three minutes)."""
    app.go("/settings")
    app.go(f"/event/{event_id}")


def told_in_app(app, text):
    app.wait_state(lambda s: text in (s.get("notice") or ""))


# Android: the notification permission and the system's own notifications (the driven build's notice path is the
# platform's once the test turns it on, `notice_real`)
NOTIFICATIONS = "android.permission.POST_NOTIFICATIONS"


def only_android(app):
    if app.name != "android":
        pytest.skip("the notification permission and the system notifications are Android's here")


def permission_granted(app) -> bool:
    return f"{NOTIFICATIONS}: granted=true" in app.phone.shell("dumpsys", "package", PACKAGE)


def notice_lines(app) -> list[str]:
    """The app's log lines about notices, for a failure's message (the log never carries what is typed)."""
    return [line for line in app.log_text().splitlines() if "notif" in line.lower() or "notice" in line.lower()][-12:]


def wait_for_system_notification(app, text: str, timeout: float = 20.0) -> str:
    """Waits until the system's notification list holds a notice of the driven package whose text has `text`, and
    returns that record (`dumpsys notification --noredact`, the phone's own user)."""
    deadline = time.monotonic() + timeout
    while True:
        dump = app.phone.shell("dumpsys", "notification", "--noredact", check=False)
        found = [part for part in dump.split("NotificationRecord(") if f"pkg={PACKAGE}" in part and text in part]
        if found:
            return found[0]
        if time.monotonic() > deadline:
            mine = [part[:300] for part in dump.split("NotificationRecord(") if f"pkg={PACKAGE}" in part]
            raise AssertionError(
                f"no system notification of {PACKAGE} with {text!r} within {timeout:.0f}s; its records: {mine}; "
                f"the app's log lines about notices: {notice_lines(app)!r}; the channel: "
                f"{[line.strip() for line in dump.splitlines() if 'Live events' in line][:3]!r}"
            )
        time.sleep(1)


def answer_permission_dialog(app, allow: bool) -> None:
    """Taps the system's answer to the notification permission dialog, by its button's resource id (the permission
    controller's `permission_allow_button` or `permission_deny_button`, whatever the phone's language)."""
    button = "permission_allow_button" if allow else "permission_deny_button"
    deadline = time.monotonic() + 20
    while True:
        dump = app.phone.run("exec-out", "uiautomator", "dump", "/dev/tty")
        for node in re.findall(r"<node [^>]*>", dump):
            if f":id/{button}" in node:
                bounds = re.search(r'bounds="([^"]*)"', node).group(1)
                x0, y0, x1, y1 = map(int, re.findall(r"\d+", bounds))
                app.phone.shell("input", "tap", str((x0 + x1) // 2), str((y0 + y1) // 2))
                return
        if time.monotonic() > deadline:
            raise AssertionError(f"no permission dialog with {button} within 20s")
        time.sleep(1)


def wait_for_count(count, target: int, timeout: float = 10.0) -> None:
    """Waits until `count()` (a read of the fake's calls, say) reaches `target`."""
    deadline = time.monotonic() + timeout
    while count() < target:
        if time.monotonic() > deadline:
            raise AssertionError(f"still {count()} of {target} after {timeout:.0f}s")
        time.sleep(0.1)


def import_running_event(app, fake):
    """Signs in and imports the running event (today, its results held back). Nothing is opened: a test sets the
    fake and the driver's switches first, since opening the event starts its live check."""
    app.show("/settings")
    sign_in(app)
    fake.start_on(PLAYED, f"{app.today()} 10:00:00")
    fake.hold(RESULTS.format(PLAYED))
    open_list(app)
    import_row(app, PLAYED)
