#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 17:02:00.114497
Revised: 2026/12/22 17:02:00.114497

Finishing an event as a person does (posted taps): Finish hides the add buttons and shows the finished line and
Reopen; Reopen brings them back; checked on screen and in the database.
"""

import pytest

pytestmark = pytest.mark.regression


def test_finish_and_reopen_on_screen_and_in_the_database(shown):
    newest = shown.show("/event/{newest}")
    page = shown.page
    page.locator("[data-testid=finish-event]").click()
    shown.settle()
    assert shown.event(newest)["finished"] is True
    assert page.locator("[data-testid=event-finished-line]").is_visible()
    assert page.locator("[data-testid=add-round]").count() == 0
    assert page.locator("[data-testid=add-bye]").count() == 0
    page.locator("[data-testid=reopen-event]").click()
    shown.settle()
    assert shown.event(newest)["finished"] is False
    assert page.locator("[data-testid=add-round]").is_visible()
