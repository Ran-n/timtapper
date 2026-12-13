#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 08:25:43.371617
Revised: 2026/12/13 08:25:43.371617

timtapper's launcher icon in the Gradle project dx generated, in place of Dioxus' own (dx 0.7.10 writes its icon on
every build and reads no icon setting for Android): `ic_launcher.png` per density for launchers before Android 8,
and an adaptive icon for the rest, the same picture as its foreground (packaging/icon.png keeps the mark inside the
safe circle) on the frame's colour.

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
# dx's icon files, all removed: a .webp beside our .png is a duplicate resource, and its vector layers stay unused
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
        (res / f"mipmap-{density}" / "ic_launcher.webp").unlink(missing_ok=True)
        save_png(res / f"mipmap-{density}" / "ic_launcher.png", round(LEGACY_DP * scale))
        save_png(res / f"mipmap-{density}" / "ic_launcher_foreground.png", round(LAYER_DP * scale))
    (res / "mipmap-anydpi-v26" / "ic_launcher.xml").write_text(ADAPTIVE, encoding="utf-8")
    (res / "values" / "timtapper_launcher.xml").write_text(COLOR, encoding="utf-8")
