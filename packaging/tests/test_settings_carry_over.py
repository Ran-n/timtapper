#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/08 07:50:46.053389
Revised: 2026/12/10 21:15:21.655172

The Python app's settings carried over in the real Windows app: a Python-era install (its data folder and its
`shared_preferences.json` with Español, Nord and Dark, as the Python app wrote it) opens in Spanish and the dark
mode, keeps Nord, and a second start looks no more.

Starts the plain debug app (`plain_app.py`), as `test_data_folder_move.py` does, and reads its page over WebView2's
debugging port. Marker `rust_windows` (never in a default run).
"""

import json
import shutil
from pathlib import Path

import pytest

from plain_app import ROOT, running

pytestmark = pytest.mark.rust_windows

DATABASE = ROOT / "crates" / "platform" / "storage" / "tests" / "fixtures" / "python-0006.db"
STORE = ROOT / "crates" / "platform" / "prefs" / "tests" / "fixtures" / "python-windows.json"


def python_era_install(roaming: Path) -> Path:
    app = roaming / "Your Company" / "Timtapper"
    (app / "data").mkdir(parents=True)
    shutil.copy2(DATABASE, app / "data" / "timtapper.db")
    shutil.copy2(STORE, app / "shared_preferences.json")
    return app


def root_of_page(app) -> tuple[str, str]:
    """The page root's language and class, once the app has drawn its first screen."""
    from playwright.sync_api import sync_playwright

    with sync_playwright() as pw:
        browser = pw.chromium.connect_over_cdp(f"http://127.0.0.1:{app.port}")
        page = browser.contexts[0].pages[0]
        page.wait_for_selector("[data-testid=theme-style]", state="attached")
        # the class and the language are set together, after the first draw
        page.wait_for_function("document.documentElement.className.startsWith('mode-')")
        found = page.evaluate("[document.documentElement.lang, document.documentElement.className]")
        browser.close()
    return found[0], found[1]


def test_the_python_app_s_choices_open_the_rust_app(program, scratch):
    python_era_install(scratch / "Roaming")
    with running(program, scratch) as app:
        lang, classes = root_of_page(app)
        log = app.log()
    assert lang == "es", lang
    assert "mode-dark" in classes.split(), classes
    assert "settings carried over from the Python app" in log, log[-2000:]
    settings = scratch / "Roaming" / "Breren" / "timtapper" / "data" / "settings.json"
    saved = json.loads(settings.read_text(encoding="utf-8"))
    assert {key: saved.get(key) for key in ("lang", "theme", "theme_mode")} == {
        "lang": "es",
        "theme": "nord",
        "theme_mode": "dark",
    }
    assert saved.get("python_settings_checked") == "1"

    # a later start: the Python file changed (as it could, were the old app run again), the Rust choices stay
    store = scratch / "Roaming" / "Your Company" / "Timtapper" / "shared_preferences.json"
    store.write_text(json.dumps({"flutter.timtapper.lang": "gl"}), encoding="utf-8")
    with running(program, scratch) as app:
        lang, _ = root_of_page(app)
        log = app.log()
    assert lang == "es", lang
    assert "carried over" not in log and "carry over" not in log, log[-2000:]
