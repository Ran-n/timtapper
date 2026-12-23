#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.692021
Revised: 2026/12/23 06:03:11.128370

What every rendered screen is checked for: its look against a reviewed baseline, and readable text.

Baselines live in baselines/<target>/<name>.png, one set per target, since each platform rasterises text its own
way. A changed look fails until it is approved: rerun with TIMTAPPER_UPDATE_BASELINES=1, look at every rewritten
picture, keep them. A failure saves `<name>-actual.png` and `<name>-diff.png` in the test's tmp folder.
"""

import os
import tomllib
from pathlib import Path

from PIL import Image, ImageChops

BASELINES = Path(__file__).resolve().parent / "baselines"
ROOT = Path(__file__).resolve().parents[2]
UPDATE = os.environ.get("TIMTAPPER_UPDATE_BASELINES") == "1"
# a pixel counts as changed past this channel difference; anti-aliasing jitter stays well below it
PIXEL_TOLERANCE = 48
MAX_CHANGED = 12  # pixels allowed to change: rendering is deterministic, and a redrawn icon changes far more
MIN_CONTRAST = 4.5  # WCAG AA for body text, asked of every text on every screen


def workspace_version() -> str:
    """The version in the workspace's Cargo.toml: the one a driven build shows."""
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    return workspace["workspace"]["package"]["version"]


def changed_pixels(actual: Image.Image, expected: Image.Image) -> tuple[int, Image.Image]:
    """How many pixels differ past the tolerance, and a mask of them."""
    diff = ImageChops.difference(actual, expected)
    r, g, b = diff.split()
    worst = ImageChops.lighter(ImageChops.lighter(r, g), b).point(lambda v: 255 if v > PIXEL_TOLERANCE else 0)
    return worst.histogram()[255], worst


# The layout a capture was taken at: the Android baselines differed by 72 or 73 px on the New event "+" in a discrete
# state, and a failure says which layout (scroll, zoom, the button's and its icon's boxes) its capture had.
LAYOUT_NOTE = """() => {
  const fab = document.querySelector('[data-testid=new-event]');
  const icon = fab && fab.querySelector('.icon');
  const box = (el) => {
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return [r.left, r.top, r.width, r.height];
  };
  return JSON.stringify({
    scroll: [window.scrollX, window.scrollY], zoom: window.visualViewport && visualViewport.scale,
    dpr: window.devicePixelRatio, size: [window.innerWidth, window.innerHeight], fab: box(fab), icon: box(icon),
  });
}"""


def matches_baseline(target: str, name: str, actual: Image.Image, *, out: Path) -> None:
    """Asserts `actual` is the baseline `name` of `target` (or writes it, when updating)."""
    path = BASELINES / target / f"{name}.png"
    if UPDATE or not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        actual.save(path)
        if not UPDATE:
            raise AssertionError(f"new baseline {path}: review it, then rerun")
        return
    expected = Image.open(path).convert("RGB")
    if expected.size != actual.size:
        actual.save(out / f"{name}-actual.png")
        raise AssertionError(f"{name}: size {actual.size}, baseline {expected.size}")
    changed, mask = changed_pixels(actual, expected)
    if changed > MAX_CHANGED:
        actual.save(out / f"{name}-actual.png")
        mask.save(out / f"{name}-diff.png")
        raise AssertionError(f"{name}: {changed} pixels changed (see {out})")


def matches_app_baseline(app, name: str, out: Path) -> None:
    """`matches_baseline` for a driven app's capture; a failure also says the layout the capture was taken at."""
    try:
        matches_baseline(app.name, name, app.capture(), out=out)
    except AssertionError as error:
        raise AssertionError(f"{error}; layout {app.page.evaluate(LAYOUT_NOTE)}") from error


# Every visible text's colour against what is painted behind it (the nearest opaque background, the colours'
# alpha blended), as WCAG computes contrast. Disabled controls are exempt, as WCAG exempts them; icons need 3:1.
CONTRAST_JS = r"""
(min) => {
  // rgb()/rgba() in 0-255, or color(srgb r g b / a) in 0-1 (what color-mix() computes to)
  const parse = (c) => {
    const m = c.match(/[\d.]+/g).map(Number);
    const scale = c.startsWith('color(') ? 255 : 1;
    // the screen shows 8-bit channels: a blended fill is compared as painted
    return [Math.round(m[0] * scale), Math.round(m[1] * scale), Math.round(m[2] * scale), m.length > 3 ? m[3] : 1];
  };
  // an icon font's glyphs (private use areas) are graphics: WCAG asks 3:1 of them, not text's 4.5:1
  const icon = (text) => /^[-\u{F0000}-\u{FFFFD}]+$/u.test(text);
  const channel = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
  const lum = ([r, g, b]) => 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
  const over = (top, under) => [0, 1, 2].map(i => top[i] * top[3] + under[i] * (1 - top[3]));
  const backdrop = (el) => {
    const layers = [];
    for (let e = el; e; e = e.parentElement) {
      const bg = parse(getComputedStyle(e).backgroundColor);
      if (bg[3] > 0) { layers.push(bg); if (bg[3] >= 1) break; }
    }
    let colour = [255, 255, 255];
    for (const layer of layers.reverse()) colour = over(layer, colour);
    return colour;
  };
  const failures = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const el = node.parentElement;
    const exempt = 'script,style,[disabled],[aria-disabled="true"],[hidden]';
    if (!node.textContent.trim() || !el || el.closest(exempt)) continue;
    const rect = el.getBoundingClientRect();
    const style = getComputedStyle(el);
    if (rect.width === 0 || rect.height === 0 || style.visibility === 'hidden' || +style.opacity === 0) continue;
    const back = backdrop(el);
    const fore = over(parse(style.color), back);
    const [a, b] = [lum(fore), lum(back)].sort((x, y) => y - x);
    const ratio = (a + 0.05) / (b + 0.05);
    if (ratio < (icon(node.textContent.trim()) ? 3 : min)) {
      const text = node.textContent.trim().slice(0, 40);
      failures.push(`${text}: ${ratio.toFixed(2)} (${style.color} on rgb(${back.map(Math.round)}))`);
    }
  }
  return failures;
}
"""


def css_var(app, name: str) -> str:
    """The page root's CSS variable `--name`, as computed."""
    return app.page.evaluate(f"getComputedStyle(document.documentElement).getPropertyValue('--{name}').trim()")


def choose(app, testid: str, value: str) -> None:
    """Open a dropdown the app draws (dropdown.rs) and pick `value` in its list, as a person does."""
    app.page.locator(f"[data-testid={testid}]").click()
    app.page.locator(f'[data-testid="{testid}-option-{value}"]').click()


def low_contrast(page) -> list[str]:
    """Every text on screen below the minimum contrast, with its ratio and colours."""
    return page.evaluate(CONTRAST_JS, MIN_CONTRAST)
