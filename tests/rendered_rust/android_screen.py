#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 18:36:04.291489
Revised: 2026/12/22 18:36:04.291489

The screen of an Android phone as the Android rendered tests need it (the Phone class of android_phone.py mixes this
in): the display's size (`size_app`, sized so the page gets the baselines' area between the system bars), the system
bars and the camera cutout read from `dumpsys window`, and the captures of the app's area. adb itself is Phone.run and
Phone.shell."""

import io
import logging
import re
import time

from PIL import Image

from android_display import PhoneError, bars_at, cutout_top

_log = logging.getLogger("tests.android_phone")


class ScreenMixin:
    """The display: needs `shell`, `run`, `density`, `insets` (and `_sizes`, `_resized`) from the Phone it is mixed
    into."""

    # ---- the screen ------------------------------------------------------------------------
    @property
    def scale(self) -> float:
        """Physical pixels per dp."""
        return self.density / 160

    def bars(self) -> tuple[int, int]:
        """The status bar's and navigation bar's heights in pixels, at the display's current width."""
        return bars_at(self.display_dump(), self.display_width())

    def display_dump(self) -> str:
        """`dumpsys window displays`: the default display's bars and cutout, a third of `dumpsys window`'s text."""
        return self.shell("dumpsys", "window", "displays")

    def display_width(self) -> int:
        """The display's width in pixels: `wm size`'s override when one is set, else the physical one."""
        sizes = dict(re.findall(r"(Physical|Override) size: (\d+)x\d+", self.shell("wm", "size")))
        width = sizes.get("Override") or sizes.get("Physical")
        if width is None:
            raise PhoneError("could not read the display size from `wm size`")
        return int(width)

    def size_app(self, width_dp: int, height_dp: int) -> None:
        """Size the display so apps get `width_dp` x `height_dp` between the status and navigation bars. The bars'
        heights change with the display size (the status bar follows the camera cutout, which is scaled), so the size
        is set again from the bars it produced until the space between them is right."""
        width, height = round(width_dp * self.scale), round(height_dp * self.scale)
        if (width, height) in self._sizes:  # found before: one resize, so the app sees a single change
            display, bars = self._sizes.pop((width, height))
            self.shell("wm", "size", display)
            self._resized = True
            if self._settled_bars() == bars:
                self._sizes[(width, height)] = (display, bars)
                self.insets = bars
                time.sleep(1)
                return
            _log.warning("the system bars at %s changed since last time; measuring again", display)
        top, bottom = self._settled_bars()
        for _ in range(3):
            self.shell("wm", "size", f"{width}x{height + top + bottom}")
            self._resized = True
            new = self._settled_bars()
            if new == (top, bottom):
                break
            top, bottom = new
        else:
            raise PhoneError(f"the system bars kept changing while sizing the display: {top}, {bottom}")
        self.insets = (top, bottom)
        self._sizes[(width, height)] = (f"{width}x{height + top + bottom}", self.insets)
        time.sleep(1)  # apps lay themselves out again

    def _settled_bars(self, timeout: float = 60) -> tuple[int, int]:
        """The bars once a new display size has taken. On the emulator the status bar's height follows the camera
        cutout's (the cutout's inset in `dumpsys window` changes at once after `wm size`), but the status bar's own
        frame is animated to the new height over one to six seconds (it passes through other heights meanwhile): it
        still reads the old height at first, and two readings half a second apart that agreed on it sized the display
        from the wrong status bar (17 px off here, the two widths' difference). So the bars count as settled when the
        status bar's frame has reached the cutout's inset. A display
        without a cutout has no such signal: its bars must then read the same a second apart."""
        deadline = time.monotonic() + timeout
        previous = None
        while True:
            windows = self.display_dump()
            cutout = cutout_top(windows)
            bars = self._bars_in(windows)
            if bars is not None and cutout and bars[0] == cutout:
                return bars
            if bars is not None and not cutout and bars == previous:
                return bars
            if time.monotonic() > deadline:
                raise PhoneError(f"the system bars never settled after resizing: {bars} (cutout {cutout})")
            previous = bars
            time.sleep(0.5 if cutout else 1.0)

    def _bars_in(self, windows: str) -> tuple[int, int] | None:
        """The bars the dump lists at the display's width, None while it lists none: a change of dark mode takes the
        navigation bar out of the dump for a moment (measured 2026-12-22: the first dump after `cmd uimode night no`
        had no navigation bar), and the settle waits that out rather than failing on it."""
        try:
            return bars_at(windows, self.display_width())
        except PhoneError:
            return None

    def wait_still(self, settle: float = 0.4, timeout: float = 8) -> None:
        """Wait until nothing moves between the system bars: two screenshots `settle` seconds apart that match (the
        status bar is left out: the emulator's network icons come and go)."""
        deadline = time.monotonic() + timeout
        last = self.screenshot().tobytes()
        while True:
            time.sleep(settle)
            now = self.screenshot().tobytes()
            if now == last:
                return
            if time.monotonic() > deadline:
                raise PhoneError(f"the screen never stood still within {timeout:.0f}s")
            last = now

    def screenshot(self) -> Image.Image:
        """What apps draw between the status bar and the navigation bar, in physical pixels. The bars are read again
        for every screenshot: after a resize (or a cold boot) they can still change after two readings agreed, and a
        crop from the old ones shifted the whole capture by a few pixels against its baseline. A capture taken while
        they move differs from the next one, so a settled capture is cropped as the app is laid out."""
        shot = Image.open(io.BytesIO(self.run("exec-out", "screencap", "-p", binary=True))).convert("RGB")
        self.insets = top, bottom = self.bars()  # taps (tap, drag) then follow this capture's crop
        return shot.crop((0, top, shot.width, shot.height - bottom))
