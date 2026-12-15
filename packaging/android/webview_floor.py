#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/14 02:11:37.870207
Revised: 2026/12/15 15:27:42.508700

The oldest Android WebView the APK must run on: Chrome 83, Android 11's stock WebView on a phone that never updated
it. That WebView drops a CSS rule it doesn't know (`inset: 0` left every sheet unsized), and dx's CSS minifier writes
for the targets in the workspace's `.browserslistrc`; it folds four edges back into `inset` for `defaults`. So a
stylesheet in a built APK or bundle that uses anything newer means those targets were lost, and the build stops.

Flex `gap` (Chrome 84) isn't used either, but a grid's `gap` is fine, so the sources' tests (`ui/shared`'s styles
tests) check that, not this. The JavaScript the app needs on that WebView is
stood in by the start page (`launch.rs`)."""

import re
import zipfile
from pathlib import Path

# what Chrome 83 lacks and dx's minifier can write or leave in place
NEWER = (
    "accent-color",
    "inset:",
    "dvh",
    "svh",
    "lvh",
    "aspect-ratio",
    ":has(",
    ":is(",
    ":where(",
    "color-mix(",
    "@container",
)


def newer_features(css: str) -> list[str]:
    """The features in `css` (comments left out) that Chrome 83 lacks."""
    rules = re.sub(r"/\*.*?\*/", "", css, flags=re.DOTALL)
    return [feature for feature in NEWER if feature in rules]


def check(package: Path) -> None:
    """Stop when a stylesheet in the APK or bundle `package` uses a feature Chrome 83 lacks."""
    with zipfile.ZipFile(package) as archive:
        found = {
            name: newer
            for name in archive.namelist()
            if name.endswith(".css") and (newer := newer_features(archive.read(name).decode("utf-8")))
        }
    if found:
        raise SystemExit(f"{package}: stylesheets newer than Chrome 83 (is .browserslistrc still read?): {found}")
