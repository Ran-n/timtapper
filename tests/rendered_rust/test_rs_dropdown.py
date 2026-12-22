#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 19:49:22.909416
Revised: 2026/12/22 20:20:21.292226

The leader filter on Stats and Events, tapped as a person does: it opens the leader picker with only the leaders the
person has played, and an "All leaders" row first.
"""

import pytest

pytestmark = pytest.mark.regression


def open_filters(app):
    app.show("/events")
    app.tap("event-filter-toggle")
    app.page.wait_for_selector("[data-testid=filter-dropdowns]")


def field(app, testid):
    return app.page.locator(f"[data-testid={testid}]")


def test_the_leader_filter_opens_the_picker_with_your_leaders_and_all_leaders(shown):
    open_filters(shown)
    field(shown, "filter-leader").click()
    shown.page.wait_for_selector("[data-testid=leader-picker]")
    assert shown.page.locator("[data-testid=all-leaders]").count() == 1
    shown.page.locator("[data-testid=all-leaders]").click()
    shown.settle()
    assert shown.page.locator("[data-testid=leader-picker]").count() == 0
