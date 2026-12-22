#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 19:35:47.802714
Revised: 2026/12/22 19:35:47.802714

The first-frame check's decision (`packaging/android/first_frame.py`): a drawn page passes, a window's plain
background fails, on synthetic screens (the emulator itself is the Android CI job's, not this test's).
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "android"))
import first_frame

NORD_DARK = (0x2E, 0x34, 0x40)
SIZE = (360, 640)


def test_a_plain_background_is_not_a_drawn_screen():
    assert not first_frame.is_drawn(Image.new("RGB", SIZE, NORD_DARK))


def test_a_blank_white_window_is_not_a_drawn_screen():
    assert not first_frame.is_drawn(Image.new("RGB", SIZE, (255, 255, 255)))


def test_a_page_with_a_card_is_a_drawn_screen():
    screen = Image.new("RGB", SIZE, NORD_DARK)
    ImageDraw.Draw(screen).rectangle([40, 120, 320, 480], fill=(0xD8, 0xDE, 0xE9))
    assert first_frame.is_drawn(screen)


def test_a_few_stray_pixels_are_not_a_drawn_screen():
    screen = Image.new("RGB", SIZE, NORD_DARK)
    ImageDraw.Draw(screen).rectangle([0, 0, 9, 9], fill=(255, 255, 255))  # 100 of 230 400 pixels: under 2 %
    assert not first_frame.is_drawn(screen)


def test_a_colour_close_to_the_background_is_still_background():
    screen = Image.new("RGB", SIZE, NORD_DARK)
    near = tuple(c + 4 for c in NORD_DARK)  # within SAME_COLOUR: a gradient's step, not a page
    ImageDraw.Draw(screen).rectangle([0, 0, 359, 319], fill=near)
    assert not first_frame.is_drawn(screen)
