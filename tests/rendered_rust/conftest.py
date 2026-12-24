#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.721001
Revised: 2026/12/24 10:49:10.538784

One real app per target for the whole session; every rendered case runs on each target: Windows (marker
`rust_windows`), the web (`rust_web`) and Android (`rust_android`), all kept out of the default run. The
`desktop_real` group (real mouse and keyboard on a shown window) is opt-in too. rs_targets.py starts and drives them.
"""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.append(str(Path(__file__).resolve().parents[2] / "packaging" / "android"))  # start_screen's colours

from tcg_plus_fixtures import fake, tcg  # noqa: F401 (the TCG+ flows' fixtures, for every test here)

TARGETS = [
    pytest.param("windows", marks=pytest.mark.rust_windows),
    pytest.param("web", marks=pytest.mark.rust_web),
    pytest.param("android", marks=pytest.mark.rust_android),
]


@pytest.fixture(scope="session")
def driver_playwright():
    from playwright.sync_api import sync_playwright

    with sync_playwright() as playwright:
        yield playwright


@pytest.fixture(scope="session", params=TARGETS)
def app(request, driver_playwright, tmp_path_factory):
    from rs_targets import open_target

    target = open_target(request.param, driver_playwright, tmp_path_factory.mktemp(request.param))
    yield target
    target.quit()


@pytest.fixture
def shown(app):
    """The app after each case: dialogs closed, so the next case starts clean even after a failure."""
    yield app
    app.call("close")
