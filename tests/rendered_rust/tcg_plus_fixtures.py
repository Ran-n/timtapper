#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 21:22:16.186157
Revised: 2026/12/21 21:22:29.917854

The Bandai TCG+ fixtures (TODO 46): the fake TCG+ for a test and the driven app pointed at it, signed out, with its
addresses checked. conftest.py imports them, so every TCG+ test in this folder gets them.
"""

from urllib.parse import urlsplit

import pytest
from fake_tcg_plus import fake_tcg_plus
from tcg_plus_support import BASE_LOGGED, CONFIG, LOCAL_HOSTS, only_windows


@pytest.fixture
def fake():
    """A fake TCG+ for the test; its problems (a call TCG+ would refuse, a path it doesn't know) fail the test."""
    with fake_tcg_plus() as server:
        yield server
        assert not server.problems, server.problems


@pytest.fixture
def tcg(shown, fake):
    """The Windows app pointed at the fake TCG+ and signed out, on fresh demo data."""
    only_windows(shown)
    # a running event asks for the notification permission (Android): granted here, so no system dialog covers the app
    shown.set_notification_permission(True)
    port = urlsplit(fake.base).port
    shown.reach_fake(port)
    shown.write_data_file(CONFIG, f"base={fake.base}\n")
    # a fresh app: an import run, its progress and the queue live in the app's memory, so one test's run would
    # otherwise show in the next test's screens
    shown.restart()
    shown.show("/settings")
    if shown.page.locator("[data-testid=tcg-plus-sign-out]").count():
        shown.tap("tcg-plus-sign-out")
    yield shown
    # the sign-in is kept by the platform (the vault), which the driver's reset doesn't touch: signed out here, or the
    # next test's screens (the updates' banner and Settings, which run after these) would show a signed-in account
    try:
        shown.go("/settings")
        if shown.page.locator("[data-testid=tcg-plus-sign-out]").count():
            shown.tap("tcg-plus-sign-out")
    finally:
        shown.unreach_fake(port)
    # every TCG+ client the app built was at this machine's address (the app logs each one's base)
    log = shown.log_text()
    bases = BASE_LOGGED.findall(log)
    assert bases, (
        f"the app logged no TCG+ address: the calls went unchecked (log {len(log)} characters: {log[-400:]!r})"
    )
    outside = [base for base in bases if urlsplit(base).hostname not in LOCAL_HOSTS]
    assert not outside, f"the driven app named other TCG+ addresses: {outside}"
