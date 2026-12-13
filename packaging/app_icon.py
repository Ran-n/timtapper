#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 08:25:43.108387
Revised: 2026/12/13 12:21:14.412693

The app's icon in each build that dx would otherwise give Dioxus' own (or none): the Windows exe takes
packaging/windows/timtapper.ico through Dioxus.toml's `[bundle] icon`; the web site gets favicon.ico and
apple-touch-icon.png (web/build.py); the Android launcher gets the PNGs and the adaptive icon
android/launcher_icon.py writes from them.

packaging/icon.png is the Python app's (its scripts/make_icon.py drew it): the mark on its dark frame, 1024 px,
shrunk into Android's adaptive-icon safe circle, so one picture serves every target.
"""

from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
ICON = HERE / "icon.png"
FAVICON = HERE / "windows" / "timtapper.ico"
BACKGROUND = "#1D2021"  # icon.png's frame (gruvbox bg0_h), behind Android's adaptive foreground
TOUCH_ICON = 180  # px, what iOS asks of apple-touch-icon


def save_png(out: Path, size: int) -> None:
    """icon.png scaled to `size` px square, written to `out` (its folder made) in the format its suffix names (.png,
    or .webp, written lossless)."""
    out.parent.mkdir(parents=True, exist_ok=True)
    with Image.open(ICON) as icon:
        scaled = icon.convert("RGB").resize((size, size), Image.Resampling.LANCZOS)
    scaled.save(out, lossless=True) if out.suffix == ".webp" else scaled.save(out, optimize=True)


def add_web_icons(site: Path) -> None:
    """favicon.ico and apple-touch-icon.png at the site's root (dx's page names no icon, so the tab showed none)."""
    (site / "favicon.ico").write_bytes(FAVICON.read_bytes())
    save_png(site / "apple-touch-icon.png", TOUCH_ICON)
