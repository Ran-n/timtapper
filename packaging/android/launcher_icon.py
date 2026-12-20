#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 08:25:43.371617
Revised: 2026/12/20 00:33:27.040907

timtapper's launcher icon in the Gradle project dx generated, in place of Dioxus' own (dx 0.7.10 writes its icon on
every build and reads no icon setting for Android): `ic_launcher.webp` per density for launchers before Android 8,
and an adaptive icon for the rest, the same picture as its foreground (packaging/icon.png keeps the mark inside the
safe circle) on its background's colour.

Used by activity.py's install_activity, so the release artifacts and the driven test build both carry it.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from app_icon import BACKGROUND, save_png  # packaging/, found through the path above

RES = Path("app") / "src" / "main" / "res"
# density -> its scale over mdpi (48 dp launcher icon, 108 dp adaptive layer)
DENSITIES = {"mdpi": 1.0, "hdpi": 1.5, "xhdpi": 2.0, "xxhdpi": 3.0, "xxxhdpi": 4.0}
LEGACY_DP, LAYER_DP = 48, 108
# dx's adaptive layers, removed (unused once our adaptive icon is in). The legacy icon keeps dx's own name,
# ic_launcher.webp: dx overwrites it on its next build instead of leaving a second ic_launcher beside ours, which
# Gradle refuses as a duplicate resource (the driven build's dx assembles the project it last left).
DX_ICON = ("drawable/ic_launcher_background.xml", "drawable-v24/ic_launcher_foreground.xml")

ADAPTIVE = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/timtapper_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
</adaptive-icon>
"""

COLOR = f"""<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="timtapper_launcher_background">{BACKGROUND}</color>
</resources>
"""


def install_icon(gradle_project: Path) -> None:
    """Replaces dx's launcher icon in `gradle_project`'s resources with timtapper's."""
    res = gradle_project / RES
    if not (res / "mipmap-anydpi-v26" / "ic_launcher.xml").exists():
        raise SystemExit(f"{res} has no mipmap-anydpi-v26/ic_launcher.xml: dx changed its launcher icon")
    for name in DX_ICON:
        (res / name).unlink(missing_ok=True)
    for density, scale in DENSITIES.items():
        (res / f"mipmap-{density}" / "ic_launcher.png").unlink(missing_ok=True)  # an earlier build's, if any
        save_png(res / f"mipmap-{density}" / "ic_launcher.webp", round(LEGACY_DP * scale))
        save_png(res / f"mipmap-{density}" / "ic_launcher_foreground.png", round(LAYER_DP * scale))
    (res / "mipmap-anydpi-v26" / "ic_launcher.xml").write_text(ADAPTIVE, encoding="utf-8")
    (res / "values" / "timtapper_launcher.xml").write_text(COLOR, encoding="utf-8")
