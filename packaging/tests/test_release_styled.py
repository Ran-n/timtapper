#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 17:40:36.784708
Revised: 2026/12/15 12:49:59.436825

The Windows release, alone in an empty folder as a person runs it, is styled: its stylesheets, fonts and leader
pictures come from inside the exe (packaging/windows/appended_assets.py, crates/app/timtapper/src/bundle.rs).
2.0.0 and 2.0.1 shipped only the exe that dx builds beside an `assets` folder: every stylesheet answered 404, the app
ran unstyled, and from 2.0.1 it stayed hidden for the 2 s its hide-until-styled rule allows. The rendered tests never
saw it, since their build sits beside its folder.

Needs dist/'s portable exe (packaging/windows/build-installer.py).
"""

import shutil
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "windows"))
from appended_assets import read_index  # packaging/windows/, found through the path above

pytestmark = [pytest.mark.rust_windows, pytest.mark.regression]

SHEETS = """async () => Promise.all([...document.querySelectorAll('link[rel=stylesheet]')].map(async link => {
    const answer = await fetch(link.href);
    return [link.href, answer.status, answer.headers.get('content-type'), link.sheet.cssRules.length];
}))"""
FETCH = """async url => { const answer = await fetch(url);
    return [answer.status, answer.headers.get('content-type'), (await answer.arrayBuffer()).byteLength]; }"""


def test_the_lone_portable_exe_is_styled_and_has_its_pictures(scratch, tmp_path):
    from playwright.sync_api import sync_playwright

    from plain_app import running
    from test_start_time import READY, first_page, release_file

    program = tmp_path / "lone" / "timtapper.exe"
    program.parent.mkdir()
    shutil.copy(release_file("windows-x86_64-portable.exe"), program)
    index = read_index(program)
    portrait = next(name for name in index if name.startswith("leaders") and name.endswith(".webp"))
    font = next(name for name in index if name.endswith(".ttf"))
    with running(program, scratch) as app, sync_playwright() as pw:
        browser = pw.chromium.connect_over_cdp(f"http://127.0.0.1:{app.port}")
        try:
            page = first_page(browser)
            page.wait_for_selector(READY, timeout=30_000)
            sheets = page.evaluate(SHEETS)
            assert sheets, "the app links its stylesheets"
            for href, status, kind, rules in sheets:
                assert (status, kind) == (200, "text/css") and rules > 0, (href, status, kind, rules)
            assert page.evaluate("() => getComputedStyle(document.body).fontSize") == "15px", "shared.css applies"
            assert page.evaluate(FETCH, f"/assets/{portrait}")[:2] == [200, "image/webp"]
            assert page.evaluate(FETCH, f"/assets/{font}")[:2] == [200, "font/ttf"]
            assert page.evaluate(FETCH, "/assets/no-such-file.css")[0] == 404
        finally:
            browser.close()


def test_every_file_dx_built_is_inside_the_exe():
    from test_start_time import release_file

    built = (
        Path(__file__).resolve().parents[2] / "target" / "dx" / "timtapper" / "release" / "windows" / "app" / "assets"
    )
    # a missing folder fails, naming it: a skip here would let a release pass without the check it exists for
    assert built.is_dir(), (
        f"{built} is missing: the release build's folder, which this test compares with the exe's files; build the "
        "Windows release first (python packaging/windows/build-installer.py)"
    )
    names = {path.relative_to(built).as_posix() for path in built.rglob("*") if path.is_file()}
    assert set(read_index(release_file("windows-x86_64-portable.exe"))) == names
