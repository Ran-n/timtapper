#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.861009
Revised: 2026/12/10 22:06:57.145283

The rendered suite's own checks, on made-up pictures: a broken baseline fails, jitter doesn't.
"""

import pytest
from PIL import Image, ImageDraw

import rs_checks as checks


def picture(colour="#282828", mark=None):
    image = Image.new("RGB", (120, 80), colour)
    if mark:
        ImageDraw.Draw(image).rectangle(mark, fill="#fbf1c7")
    return image


@pytest.fixture
def baselines(tmp_path, monkeypatch):
    monkeypatch.setattr(checks, "BASELINES", tmp_path / "baselines")
    monkeypatch.setattr(checks, "UPDATE", False)
    path = checks.BASELINES / "web" / "screen.png"
    path.parent.mkdir(parents=True)
    picture().save(path)
    return tmp_path


def test_the_same_picture_passes(baselines):
    checks.matches_baseline("web", "screen", picture(), out=baselines)


def test_anti_aliasing_jitter_passes(baselines):
    jittered = picture()
    jittered.putpixel((3, 3), (40, 50, 40))
    checks.matches_baseline("web", "screen", jittered, out=baselines)


def test_a_deliberately_broken_baseline_fails(baselines):
    with pytest.raises(AssertionError, match="pixels changed"):
        checks.matches_baseline("web", "screen", picture(mark=(10, 10, 30, 30)), out=baselines)
    assert (baselines / "screen-diff.png").exists()


def test_another_size_fails(baselines):
    with pytest.raises(AssertionError, match="size"):
        checks.matches_baseline("web", "screen", Image.new("RGB", (100, 80)), out=baselines)


def test_a_missing_baseline_is_written_and_fails_until_reviewed(baselines):
    with pytest.raises(AssertionError, match="review"):
        checks.matches_baseline("web", "new-screen", picture(), out=baselines)
    assert (checks.BASELINES / "web" / "new-screen.png").exists()
