#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 23:36:35.614171
Revised: 2026/12/24 09:45:32.848875

Build the web release: `dx build` for the web with the release environment (packaging/release_env.py), the asset
paths Dioxus keeps scrubbed, the app's icon for the tab and the home screen, a service worker that keeps the build
for repeat and offline visits (sw.js, register.js), brotli and gzip copies beside every file that compresses (for
a host that serves them), and `timtapper-<version>-web.zip` with its `.b3` and `.minisig`, checked to
name nobody.

The site lives under /timtapper/ (Dioxus.toml's base_path), as the Python web build did, and its worker sits where
the Python one did, so the data (IndexedDB, same origin) carries over and visitors move to the new build. `--root`
builds the copy GitHub Pages serves at the domain's root (timtapper.breren.com), where the Python site's worker sat at
/sw.js; it is staged in target/web-site-root and makes no zip. The page is also 404.html, which every Pages host
answers a path it has no file for with, so a link to a screen (/timtapper/stats) opens the app on a first visit too.

Usage: python packaging/web/build.py [--version X.Y.Z] [--out DIR] [--unsigned] [--root | --site-only]
  --version   default: the workspace's (Cargo.toml)
  --out       default: dist/
  --unsigned  a local test build: no .minisig (the release key isn't needed)
  --root      the copy for the domain root (GitHub Pages) instead of /timtapper/
Needs dx 0.7.10, Node (its zlib makes the brotli copies) and the NDK's clang for SQLite's C code (ANDROID_NDK_HOME,
else the newest NDK of the SDK at ANDROID_HOME or ~/Android/sdk). The built site is also left in target/web-site
for the tests, and dx's output as it came in target/web-site-dx (target/web-site-root-dx for --root).
"""

import argparse
import gzip
import json
import os
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

import blake3

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "packaging"))
sys.path.append(str(ROOT / "packaging" / "android"))

import release_env  # noqa: E402
import release_files  # noqa: E402
from app_icon import add_web_icons  # noqa: E402
from release_notes import workspace_version  # noqa: E402
from signing import newest_ndk  # noqa: E402
from start_screen import DARK, LIGHT  # noqa: E402

APP = ROOT / "crates" / "app" / "timtapper"
OUTPUT = ROOT / "target" / "dx" / "timtapper" / "release" / "web"
SITE = ROOT / "target" / "web-site"
HERE = Path(__file__).resolve().parent
BASE = "/timtapper/"
# where each base's site is staged: the release zip's, and GitHub's at the domain root
SITES = {BASE: SITE, "/": ROOT / "target" / "web-site-root"}
PAGES = {"index.html", "404.html"}  # the page, which the worker keeps as "./"
# the page hidden until shared.css is in (it shows the body), so its unstyled first frame is never seen; shown after
# 2 s whatever happens. The same rule as the desktop and Android start page's (crates/app/timtapper/src/launch.rs).
HIDE_UNTIL_STYLED = "body{visibility:hidden;animation:tt-show 0s 2s forwards}@keyframes tt-show{to{visibility:visible}}"
# the page's colour from its first moment, the default theme's as on Android's start screen: on `html`, since the body
# is hidden until the app's stylesheet (shared.css) is in, which takes this colour off again
START_COLOUR = f"html{{background:{LIGHT}}}@media (prefers-color-scheme:dark){{html{{background:{DARK}}}}}"
COMPRESSIBLE = {".html", ".js", ".wasm", ".css", ".svg", ".json", ".ttf"}  # PNG and WOFF2 are compressed already
DX = ["dx", "build", "--release", "--platform", "web", "--debug-symbols", "false", "--profile", "web-release"]


def wasm_compiler(env: dict[str, str]) -> dict[str, str]:
    """`env` with the NDK's clang and llvm-ar for SQLite's C code in wasm."""
    ndk = Path(env.get("ANDROID_NDK_HOME") or newest_ndk())
    tools = ndk / "toolchains" / "llvm" / "prebuilt" / "windows-x86_64" / "bin"
    return dict(
        env, CC_wasm32_unknown_unknown=str(tools / "clang.exe"), AR_wasm32_unknown_unknown=str(tools / "llvm-ar.exe")
    )


def build(env: dict[str, str], base: str = BASE) -> Path:
    """dx's web release for `base`, from a clean output folder (dx leaves earlier builds' files in it); returns the
    site."""
    if OUTPUT.exists():
        shutil.rmtree(OUTPUT)
    subprocess.run([*DX, "--base-path", base.strip("/") or "/"], cwd=APP, env=env, check=True)
    return OUTPUT / "public"


def site_files(site: Path) -> list[str]:
    """Every file of the site, as paths relative to it, sorted."""
    return sorted(p.relative_to(site).as_posix() for p in site.rglob("*") if p.is_file())


def build_id(site: Path, files: list[str]) -> str:
    """A digest of every file's name and bytes: a new build is a new id, so its worker fills a new cache."""
    digest = blake3.blake3()
    for name in files:
        digest.update(name.encode() + b"\0" + (site / name).read_bytes())
    return digest.hexdigest()[:16]


def add_worker(site: Path, version: str, base: str = BASE) -> None:
    """index.html says its version, has its colour from the start, names its icons (app_icon.py), preloads the wasm and
    the icon font, and registers sw.js, which lists the build's files; 404.html is the same page."""
    add_web_icons(site)
    index = site / "index.html"
    page = index.read_text(encoding="utf-8")
    wasm = next(name for name in site_files(site) if name.endswith(".wasm"))
    # the icon font too: the page asks for it only once the app has drawn, and shows boxes when it takes over 3 s
    icons = "".join(
        f'<link rel="preload" as="font" type="font/woff2" href="{base}{name}" crossorigin>\n'
        for name in site_files(site)
        if name.endswith(".woff2")
    )
    head = (
        f'<meta name="timtapper-version" content="{version}">\n'
        '<meta name="color-scheme" content="light dark">\n'
        f"<style>{START_COLOUR}</style>\n"
        f"<style>{HIDE_UNTIL_STYLED}</style>\n"
        f'<link rel="icon" href="{base}favicon.ico" sizes="any">\n'
        f'<link rel="apple-touch-icon" href="{base}apple-touch-icon.png">\n'
        f'<link rel="preload" as="fetch" type="application/wasm" href="{base}{wasm}" crossorigin>\n' + icons
    )
    register = (HERE / "register.js").read_text(encoding="utf-8")
    body = f'<script data-sw="{base}sw.js">\n{register}</script>\n'
    if page.count("</head>") != 1 or page.count("</body>") != 1:
        raise SystemExit(f"{index}: dx changed its page (no single </head> and </body>)")
    page = page.replace("</head>", head + "</head>").replace("</body>", body + "</body>")
    index.write_text(page, encoding="utf-8", newline="\n")
    (site / "404.html").write_text(page, encoding="utf-8", newline="\n")
    files = site_files(site)
    manifest = {"id": build_id(site, files), "files": ["./", *[f for f in files if f not in PAGES]]}
    worker = f"const BUILD = {json.dumps(manifest, separators=(',', ':'))};\n" + (HERE / "sw.js").read_text("utf-8")
    (site / "sw.js").write_text(worker, encoding="utf-8", newline="\n")


BROTLI = """
const fs = require("fs"), zlib = require("zlib");
const quality = { params: { [zlib.constants.BROTLI_PARAM_QUALITY]: zlib.constants.BROTLI_MAX_QUALITY } };
for (const file of fs.readFileSync(0, "utf8").split(/\\r?\\n/).filter(Boolean)) {
  fs.writeFileSync(file + ".br", zlib.brotliCompressSync(fs.readFileSync(file), quality));
}
"""


def compress(site: Path) -> list[Path]:
    """`<file>.gz` and `<file>.br` beside every file that compresses; returns the files compressed."""
    files = [p for p in site.rglob("*") if p.is_file() and p.suffix in COMPRESSIBLE]
    for file in files:
        file.with_name(file.name + ".gz").write_bytes(gzip.compress(file.read_bytes(), compresslevel=9, mtime=0))
    listing = "\n".join(str(f) for f in files)
    subprocess.run(["node", "-e", BROTLI], input=listing, text=True, check=True)
    return files


def zip_site(site: Path, out: Path, version: str) -> Path:
    """The site as `timtapper-<version>-web.zip`, its files in a fixed order with fixed times."""
    archive = out / f"timtapper-{version}-web.zip"
    out.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zipped:
        for name in site_files(site):
            info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            zipped.writestr(info, (site / name).read_bytes())
    return archive


def unstaged(base: str = BASE) -> Path:
    """Where dx's own output for `base` is kept, as it came (no worker, no copies): dx builds every base into the same
    folder, so the tests that stage another release from it read this one instead."""
    site = SITES[base]
    return site.with_name(f"{site.name}-dx")


def stage(public: Path, version: str, base: str = BASE) -> Path:
    """The built site copied to its folder (SITES), scrubbed of build-machine paths, with its worker and copies;
    dx's output is kept as it came too (`unstaged`)."""
    site = SITES[base]
    for folder in (site, unstaged(base)):
        if folder.exists():
            shutil.rmtree(folder)
        shutil.copytree(public, folder)
    for file in site.rglob("*"):
        if file.suffix in {".wasm", ".js"}:
            release_env.scrub(file)
    add_worker(site, version, base)
    compress(site)
    return site


def main() -> None:
    parser = argparse.ArgumentParser(description="Build the web release.")
    parser.add_argument("--version", default=workspace_version())
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    parser.add_argument("--unsigned", action="store_true")
    parser.add_argument("--root", action="store_true", help="build the copy GitHub Pages serves at the domain root")
    parser.add_argument("--site-only", action="store_true", help="build the site for publish.py and leave dist/ alone")
    args = parser.parse_args()
    if not re.fullmatch(r"\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?", args.version):
        raise SystemExit(f"not a version: {args.version}")
    base = "/" if args.root else BASE
    site = stage(build(release_env.release_env(wasm_compiler(dict(os.environ))), base), args.version, base)
    if args.root or args.site_only:  # published, not released
        release_env.check(site)
        print(site)
        return
    archive = zip_site(site, args.out, args.version)
    release_env.check(archive)
    release_files.finish([archive], signed=not args.unsigned)
    print(archive)


if __name__ == "__main__":
    main()
