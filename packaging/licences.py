#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 23:25:37.577866
Revised: 2026/12/07 23:25:37.577866

The licence texts Settings › About shows, written into `crates/ui/settings/assets/licences/` (the app fetches each
only when its section is opened, so none weighs on the start):

- `rust-crates.html`: every Rust crate the app ships with and its licence, by `cargo about` (settings and template in
  `packaging/licences/`), over the release targets, without build or dev dependencies;
- copies of the app's own licence and the bundled art's: `LICENSE` (PayBack License), Poppins' `OFL.txt`, the
  Material Icons' licence and the bye jester's Fluent Emoji notice.

Run it after `cargo update` or a new dependency, and after any of those files changes; `packaging/tests/
test_licences.py` fails while a copy differs from its source. Needs `cargo install cargo-about --locked --features
cli`.

    python packaging/licences.py
"""

import logging
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "crates" / "ui" / "settings" / "assets" / "licences"
SETTINGS = ROOT / "packaging" / "licences"
FONTS = ROOT / "crates" / "ui" / "shared" / "assets" / "fonts"
# the copy in the app's assets: the source it must equal
COPIES = {
    "payback-license.txt": ROOT / "LICENSE",
    "poppins-ofl.txt": FONTS / "OFL.txt",
    "material-icons-license.txt": FONTS / "material-icons-LICENSE.txt",
    "fluent-emoji-license.txt": ROOT / "src" / "timtapper" / "assets" / "LICENSE-fluent-emoji.txt",
}
CRATES = "rust-crates.html"

_log = logging.getLogger("packaging.licences")


def copy_texts() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for name, source in COPIES.items():
        shutil.copyfile(source, OUT / name)


def crate_licences() -> None:
    subprocess.run(
        [
            "cargo",
            "about",
            "generate",
            "--manifest-path",
            str(ROOT / "crates" / "app" / "timtapper" / "Cargo.toml"),
            "--features",
            "desktop,mobile,web",
            "-c",
            str(SETTINGS / "about.toml"),
            str(SETTINGS / "about.hbs"),
            "-o",
            str(OUT / CRATES),
        ],
        cwd=ROOT,
        check=True,
    )


def main() -> int:
    logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)-8s] %(name)s: %(message)s")
    copy_texts()
    crate_licences()
    _log.info("licences written to %s", OUT.relative_to(ROOT))
    return 0


if __name__ == "__main__":
    sys.exit(main())
