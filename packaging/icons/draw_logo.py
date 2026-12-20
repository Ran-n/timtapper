#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 00:34:26.377807
Revised: 2026/12/20 17:15:20.924833

The app's logo, the Champion (a card that won its match), drawn from logo.svg into every file that shows it:

- `assets/logo_mark.png` and its copy in `crates/ui/shared/assets/`: the champion alone, with no background, in the
  app and on share images
- `packaging/icon.png`: the champion small enough for Android's safe circle, on a square background
- `packaging/windows/timtapper.ico`: the exe, the installer, the shortcuts and the web page's tab
- `docs/logo.png`: the logo beside the name, for the README

    uv run python packaging/icons/draw_logo.py

Run it again after changing logo.svg. It draws with the installed Edge, headless.
"""

import base64
import io
import re
from pathlib import Path

from PIL import Image
from playwright.sync_api import Page, sync_playwright

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
LOGO = HERE / "logo.svg"
NAME_FONT = ROOT / "assets/fonts/Poppins-ExtraBold.ttf"
MARKS = (ROOT / "assets/logo_mark.png", ROOT / "crates/ui/shared/assets/logo_mark.png")
ICON = ROOT / "packaging/icon.png"
ICO = ROOT / "packaging/windows/timtapper.ico"
README_LOGO = ROOT / "docs/logo.png"

CORNER = 0.225  # of the side
SAFE_SCALE = 0.62  # keeps the crown's tips and the feet inside Android's 66 dp circle of the 108 dp layer
ALONE_SCALE = 1.1  # the champion fills the square to its edges
ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)
SMALL = 32  # px: up to this size the arms and legs only blur, so the card is drawn larger without them
NAME_COLOURS = ("#1f7fd6", "#e5484d")  # "timt" and "er", then "app": both read on white and on dark pages


def placed(svg: str, transform: str) -> str:
    """logo.svg with the champion moved or scaled by `transform`, its background left alone."""
    return svg.replace('id="champion"', f'id="champion" transform="{transform}"')


def without_limbs(svg: str) -> str:
    """The small sizes' drawing: the crowned card alone, filling the square."""
    return placed(
        re.sub(r'<g id="limbs".*?</g>', "", svg, flags=re.DOTALL), "translate(256 256) scale(1.12) translate(-256 -234)"
    )


def alone(svg: str) -> str:
    """The champion with no background, filling the square. His limbs take the background's blue, since their own navy
    disappears on a dark theme, and cross the card's cream edge, which disappears on a light one, so they stay joined
    to him on both."""
    background = re.search(r'<rect id="background"[^>]*fill="([^"]+)"/>', svg)
    limbs = re.search(r'<g id="limbs".*?</g>', svg, re.DOTALL)
    edge = re.search(r'<rect [^>]*fill="#fffaf0"/>', svg)
    if background is None or limbs is None or edge is None:
        raise SystemExit(f"{LOGO}: no background, limbs or card edge by the names this expects")
    blue = re.sub(r'stroke="#[^"]+"', f'stroke="{background.group(1)}"', limbs.group())
    blue = blue.replace("M140 300", "M162 324").replace("M372 300", "M350 324")  # from under the red
    champion = svg.replace(background.group(), "").replace(limbs.group(), "").replace(edge.group(), edge.group() + blue)
    return placed(champion, f"translate(256 256) scale({ALONE_SCALE}) translate(-256 -256)")


def draw(page: Page, html: str, size: tuple[int, int]) -> Image.Image:
    """`html` drawn on a transparent page of `size` px."""
    page.set_viewport_size({"width": size[0], "height": size[1]})
    page.set_content(f"<style>*{{margin:0}}svg{{display:block;width:100%;height:100%}}</style>{html}")
    page.evaluate("document.fonts.ready")
    return Image.open(io.BytesIO(page.screenshot(omit_background=True))).convert("RGBA")


def square(page: Page, svg: str, size: int, *, corner: float = CORNER) -> Image.Image:
    """`svg` as a square of `size` px with round corners."""
    box = f"width:{size}px;height:{size}px;border-radius:{size * corner}px;overflow:hidden"
    return draw(page, f'<div style="{box}">{svg}</div>', (size, size))


def write_ico(page: Page, svg: str) -> None:
    """Every size drawn on its own rather than shrunk from the largest."""
    images = [square(page, without_limbs(svg) if size <= SMALL else svg, size) for size in ICO_SIZES]
    images[-1].save(ICO, sizes=[(size, size) for size in ICO_SIZES], append_images=images[:-1])


def readme_logo(page: Page, svg: str) -> Image.Image:
    """The logo beside the name, trimmed to an even margin."""
    font = base64.b64encode(NAME_FONT.read_bytes()).decode()
    name, app = NAME_COLOURS
    html = f"""<style>@font-face{{font-family:Name;src:url(data:font/ttf;base64,{font})}}</style>
<div style="display:flex;align-items:center;padding:40px;width:max-content;font:800 270px/400px Name;color:{name}">
<div style="width:400px;height:400px;border-radius:90px;overflow:hidden;margin-right:56px">{svg}</div>
<div>timt<span style="color:{app}">app</span>er</div></div>"""
    drawn = draw(page, html, (2000, 480))
    return drawn.crop((0, 0, drawn.getbbox()[2] + 40, 480))


def main() -> None:
    svg = LOGO.read_text(encoding="utf-8")
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="msedge", args=["--disable-gpu"])
        page = browser.new_page()
        mark = square(page, alone(svg), 512, corner=0)
        for out in MARKS:
            mark.save(out, optimize=True)
        safe = placed(svg, f"translate(256 256) scale({SAFE_SCALE}) translate(-256 -258)")
        square(page, safe, 1024, corner=0).convert("RGB").save(ICON, optimize=True)
        write_ico(page, svg)
        readme_logo(page, svg).save(README_LOGO, optimize=True)
        browser.close()


if __name__ == "__main__":
    main()
