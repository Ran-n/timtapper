#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 18:36:04.330538
Revised: 2026/12/22 18:36:04.330538

Touches and keys on an Android phone (the Phone class of android_phone.py mixes this in): taps, drags, typed text and
key presses, and finding an element by its label in the accessibility tree (`uiautomator dump`), which needs the same
adb calls as the rest of the Phone."""

import re
import time

from android_display import PhoneError

KEYCODES = {"enter": 66, "tab": 61, "escape": 111, "backspace": 67, "back": 4, "end": 123, "ctrl": 113, "a": 29}


class TouchMixin:
    """Touches and keys: needs `shell`, `run`, `clear_way`, `insets`, `screenshot`, `wait_still` from the Phone it is
    mixed into."""

    def find_on_screen(self, label: str, exact: bool = False) -> tuple[int, int] | None:
        """The centre (physical pixels, whole screen) of the first on-screen element whose text or description is
        `label` (else, unless `exact`, contains it), from the accessibility tree: system screens and Flutter's
        semantics alike."""
        self.clear_way()
        dump = self.run("exec-out", "uiautomator", "dump", "/dev/tty")
        nodes = [dict(re.findall(r'(\w[\w-]*)="([^"]*)"', n)) for n in re.findall(r"<node [^>]*>", dump)]
        labels = [(n, n.get("text", ""), n.get("content-desc", "")) for n in nodes]
        # an exact label first: "Preview the file x.json" (an icon beside the file) also contains "x.json"
        matches = [n for n, text, desc in labels if label in (text, desc)]
        if not exact:
            matches = matches or [n for n, text, desc in labels if label in text or label in desc]
        if not matches:
            return None
        x0, y0, x1, y1 = map(int, re.findall(r"\d+", matches[0].get("bounds", "")))
        return (x0 + x1) // 2, (y0 + y1) // 2

    def wait_on_screen(self, label: str, timeout: float = 20, exact: bool = False) -> tuple[int, int] | None:
        """Where an element labelled `label` (see find_on_screen) is, once it shows; None if it doesn't in time."""
        deadline = time.monotonic() + timeout
        while (found := self.find_on_screen(label, exact)) is None:
            if time.monotonic() > deadline:
                return None
            time.sleep(0.5)
        return found

    def tap_on_screen(self, label: str, timeout: float = 20, exact: bool = False) -> None:
        """Wait for an element labelled `label` (see find_on_screen) to show and stay put, then touch it: a dialog
        is listed while it still animates in, and Flutter ignores touches until it has."""
        deadline = time.monotonic() + timeout
        found = self.wait_on_screen(label, timeout, exact)
        while found is not None:
            time.sleep(0.5)
            again = self.find_on_screen(label, exact)
            if again == found:
                self.wait_still()
                self.shell("input", "tap", str(found[0]), str(found[1]))
                return
            if time.monotonic() > deadline:
                break
            found = again
        raise PhoneError(f"nothing labelled {label!r} stayed on screen within {timeout:.0f}s")

    def tap(self, x: float, y: float) -> None:
        """A touch at pixel (x, y) of a screenshot()."""
        self.clear_way()
        self.shell("input", "tap", str(round(x)), str(round(y + self.insets[0])))

    def text(self, text: str) -> None:
        """Type ASCII `text` into the focused field (adb's key events can't carry anything else)."""
        if not text.isascii():
            raise PhoneError(f"adb types ASCII only, not {text!r}")
        self.shell("input", "text", text.replace(" ", "%s"))

    def keys(self, *names: str) -> None:
        """Press keys one after another (KEYCODES names), in one adb call."""
        self.clear_way()
        self.shell("input", "keyevent", *(str(KEYCODES[k]) for k in names))

    def combination(self, *names: str) -> None:
        """Press keys together (KEYCODES names), e.g. ctrl+a."""
        self.clear_way()
        self.shell("input", "keycombination", *(str(KEYCODES[k]) for k in names))

    def drag(self, x: float, y: float, dy: float) -> None:
        """A finger drag from pixel (x, y) of a screenshot() by `dy` (negative: up) that stops before it lifts, so a
        list doesn't fling on past where the finger left it."""
        x, y0 = round(x), round(y + self.insets[0])
        y1 = round(y0 + dy)
        moves = "; ".join(f"input motionevent MOVE {x} {round(y0 + (y1 - y0) * i / 8)}" for i in range(1, 9))
        self.run("shell", f"input motionevent DOWN {x} {y0}; {moves}; sleep 0.3; input motionevent UP {x} {y1}")
        time.sleep(0.2)
