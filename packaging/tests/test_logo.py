#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 01:38:50.887226
Revised: 2026/12/23 16:28:35.748805

The files that show the logo are the ones packaging/icons/draw_logo.py draws from logo.svg: a change to the drawing
that isn't drawn again would ship the old icons.
"""

import re
import sys
from pathlib import Path

import pytest
from PIL import Image, ImageChops, ImageStat

PACKAGING = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(PACKAGING), str(PACKAGING / "icons")]
import app_icon  # noqa: E402  found through the path above
import draw_logo  # noqa: E402

DRAWN = {"MARKS": draw_logo.MARKS, "ICON": draw_logo.ICON, "ICO": draw_logo.ICO, "README_LOGO": draw_logo.README_LOGO}
SAME = 2.0  # mean difference out of 255: another Chromium smooths edges slightly differently


def frames(path: Path) -> list[Image.Image]:
    """The picture, or each of an .ico's."""
    with Image.open(path) as image:
        if path.suffix != ".ico":
            return [image.convert("RGBA")]
        return [image.ico.getimage((size, size)).convert("RGBA") for size in draw_logo.ICO_SIZES]


def test_androids_background_is_the_logos():
    fill = re.search(r'id="background"[^>]*fill="([^"]+)"', draw_logo.LOGO.read_text(encoding="utf-8")).group(1)
    assert app_icon.BACKGROUND.lower() == fill.lower()


def test_the_icon_file_holds_every_size():
    with Image.open(draw_logo.ICO) as icon:
        assert icon.info["sizes"] == {(size, size) for size in draw_logo.ICO_SIZES}


def test_the_mark_has_no_background_and_no_limb_the_dark_themes_hide():
    """Inside the app the champion stands on the page itself."""
    with Image.open(draw_logo.MARKS[0]) as image:
        mark = image.convert("RGBA")
    corners = [(0, 0), (511, 0), (0, 511), (511, 511)]
    assert [mark.getpixel(at)[3] for at in corners] == [0, 0, 0, 0]
    blue = tuple(bytes.fromhex(app_icon.BACKGROUND.lstrip("#")))
    raised_hand, foot = mark.getpixel((46, 212)), mark.getpixel((208, 490))
    assert raised_hand[:3] == blue and foot[:3] == blue, (raised_hand, foot)


def test_the_apps_moving_champion_is_drawn_from_the_logo_as_it_is_now():
    drawn = draw_logo.moving_parts(draw_logo.LOGO.read_text(encoding="utf-8"))
    shipped = draw_logo.CHAMPION.read_text(encoding="utf-8")
    assert drawn == shipped, f"{draw_logo.CHAMPION} is out of date: run packaging/icons/draw_logo.py"


def test_the_moving_champion_has_each_part_once_and_no_ids():
    champion = draw_logo.CHAMPION.read_text(encoding="utf-8")
    for part in ("jump", "arm-l", "arm-r", "leg-l", "leg-r", "crown", "mouth"):
        assert champion.count(f'class="{part}"') == 1, part
    assert " id=" not in champion, "the page shows him more than once"
    blue = app_icon.BACKGROUND.lower()
    assert champion.lower().count(f'stroke="{blue}"') == 4, "arms and legs in the background's blue, as on the mark"


@pytest.mark.rust_web
def test_every_file_is_drawn_from_the_logo_as_it_is_now(tmp_path, monkeypatch):
    monkeypatch.setattr(draw_logo, "MARKS", tuple(tmp_path / f"mark-{i}.png" for i in range(len(draw_logo.MARKS))))
    for name in ("ICON", "ICO", "README_LOGO"):
        monkeypatch.setattr(draw_logo, name, tmp_path / DRAWN[name].name)
    draw_logo.main()
    pairs = [*zip(draw_logo.MARKS, DRAWN["MARKS"], strict=True)]
    pairs += [(tmp_path / DRAWN[name].name, DRAWN[name]) for name in ("ICON", "ICO", "README_LOGO")]
    for drawn, shipped in pairs:
        for new, old in zip(frames(drawn), frames(shipped), strict=True):
            assert new.size == old.size, shipped
            difference = max(ImageStat.Stat(ImageChops.difference(new, old)).mean)
            assert difference < SAME, f"{shipped} is out of date: run packaging/icons/draw_logo.py"
