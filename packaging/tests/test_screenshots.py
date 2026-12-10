#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/08 01:41:44.639734
Revised: 2026/12/10 22:55:29.318549

The README's screenshots (`packaging/screenshots.py`): each SVG is what its reviewed baselines make now, so a changed
baseline fails here until the SVGs are written again; each shows its light capture by default and its dark one under a
dark colour scheme.
"""

import base64
import io
import re
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "packaging"))

import screenshots  # noqa: E402

PNG = re.compile(r"data:image/png;base64,([A-Za-z0-9+/=]+)")


def pictures(svg: str) -> tuple[str, list[bytes]]:
    """An SVG's text with its embedded PNGs taken out, and their pixels: zlib builds differ between systems, so the
    same pixels can encode to other bytes."""
    found = PNG.findall(svg)
    pixels = [Image.open(io.BytesIO(base64.b64decode(data))).convert("RGBA").tobytes() for data in found]
    return PNG.sub("data:image/png;base64,…", svg), pixels


def test_every_screenshot_is_written_from_its_baselines():
    for shot in screenshots.SHOTS:
        path = screenshots.OUT / f"{shot.name}.svg"
        written = pictures(path.read_text(encoding="utf-8"))
        assert written == pictures(screenshots.svg(shot)), (
            f"{path.name} is out of date: run python packaging/screenshots.py"
        )


def test_each_svg_follows_the_colour_scheme():
    for shot in screenshots.SHOTS:
        text = (screenshots.OUT / f"{shot.name}.svg").read_text(encoding="utf-8")
        assert "@media (prefers-color-scheme: dark)" in text
        assert text.count("data:image/png;base64,") == 2, shot.name
        assert f"<title>{shot.title}</title>" in text


def test_the_svgs_are_kept_out_of_diffs():
    attributes = (ROOT / ".gitattributes").read_text(encoding="utf-8")
    assert "assets/screenshots/*.svg -diff" in attributes
