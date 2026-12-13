#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 08:39:02.807090
Revised: 2026/12/13 08:39:02.807090

What the phone shows while the app starts, in place of dx's white: the activity's window background is the default
theme's page background, light or dark as the phone is (a `-night` resource; the activity's theme stays dx's light
one, so the WebView's colour handling doesn't change). Android 12's splash screen paints it behind the launcher icon,
and it shows through the WebView, which MainActivity.kt makes transparent, until the page's first frame.

The colours are gruvbox's `bg`, the default theme's (crates/ui/shared/src/palettes.rs); test_android_build.py checks
they still match it.

Used by activity.py's install_activity, so the release artifacts and the driven test build both carry it.
"""

import re
from pathlib import Path

RES = Path("app") / "src" / "main" / "res"
LIGHT, DARK = "#fbf1c7", "#282828"
COLOR_NAME = "timtapper_window"


def color_xml(value: str) -> str:
    return (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        f'<resources>\n    <color name="{COLOR_NAME}">{value}</color>\n</resources>\n'
    )


def install_start_screen(gradle_project: Path) -> None:
    """The window background colours, and dx's AppTheme set to use them."""
    res = gradle_project / RES
    styles = res / "values" / "styles.xml"
    text = styles.read_text(encoding="utf-8") if styles.exists() else ""
    theme = re.search(r'<style name="AppTheme"[^>]*>(.*?)</style>', text, re.DOTALL)
    if theme is None:
        raise SystemExit(f"{styles} has no AppTheme: dx changed its theme")
    item = f'<item name="android:windowBackground">@color/{COLOR_NAME}</item>'
    if item not in theme.group(1):
        text = text[: theme.end(1)] + f"    {item}\n    " + text[theme.end(1) :]
        styles.write_text(text, encoding="utf-8")
    for folder, value in (("values", LIGHT), ("values-night", DARK)):
        (res / folder).mkdir(parents=True, exist_ok=True)
        (res / folder / f"{COLOR_NAME}.xml").write_text(color_xml(value), encoding="utf-8")
