#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 23:25:37.832000
Revised: 2026/12/07 23:25:37.832000

The licence texts About shows (`packaging/licences.py`): each copy equals its source, and the crates' page is there
and names no build-machine path.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "packaging"))

import licences  # noqa: E402


def test_every_copied_licence_equals_its_source():
    for name, source in licences.COPIES.items():
        copy = licences.OUT / name
        assert copy.read_bytes() == source.read_bytes(), f"{name} differs from {source}: run packaging/licences.py"


def test_the_crates_page_lists_licences_and_no_machine_path():
    page = (licences.OUT / licences.CRATES).read_text(encoding="utf-8")
    assert page.count("<section>") > 50, "cargo about wrote too few licences"
    assert "MIT License" in page and "Apache License" in page
    for leak in ("C:\\Users", "/Users/", "/home/", ".cargo"):
        assert leak not in page, leak
