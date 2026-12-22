#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 00:46:57.854561
Revised: 2026/12/22 00:46:57.854561

What the phone's own dumps say about its display: the status bar's and navigation bar's heights and the camera cutout's
inset, read from `dumpsys window displays` (or the full `dumpsys window`) text. Pure text parsing, no adb: the Phone
class in android_phone.py reads the dumps and sizes the display from these numbers (see its `_settled_bars`)."""

import re


class PhoneError(RuntimeError):
    """adb failed, or the phone didn't come up, or its dumps didn't say what the tests need."""


BAR = r"type=(?:{}) frame=\[0,(\d+)\]\[(\d+),(\d+)\]"
STATUS_BAR = BAR.format("statusBars|ITYPE_STATUS_BAR")  # Android 11's names: ITYPE_STATUS_BAR / ITYPE_NAVIGATION_BAR
NAVIGATION_BAR = BAR.format("navigationBars|ITYPE_NAVIGATION_BAR")
CUTOUT_TOP = re.compile(r"mDisplayCutout=DisplayCutout\{insets=Rect\(0, (\d+)")


def cutout_top(windows: str) -> int | None:
    """The camera cutout's top inset in the dump's text, None when the display has no cutout."""
    found = CUTOUT_TOP.search(windows)
    return int(found[1]) if found else None


def bars_at(windows: str, width: int) -> tuple[int, int]:
    """The status bar's and navigation bar's heights in the dump's text, for a display `width` pixels wide. A dump can
    list bars of other widths too (windows laid out before a resize): only the frames at `width` count, and the last
    one of them is the newest."""

    def height(pattern: str) -> int:
        frames = [(int(t), int(b)) for t, right, b in re.findall(pattern, windows) if int(right) == width]
        if not frames:
            raise PhoneError(f"`dumpsys window` shows no bar {width} px wide ({pattern})")
        return frames[-1][1] - frames[-1][0]

    return height(STATUS_BAR), height(NAVIGATION_BAR)
