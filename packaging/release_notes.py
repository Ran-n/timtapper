#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 03:12:00.621860
Revised: 2026/12/06 03:12:00.621860

The release's checks and notes for CI: the tag must name the workspace version, and CHANGELOG.md must have that
version's section, which becomes the release's text.

Usage: python packaging/release_notes.py <tag> <notes file>
Fails (exit 1) on a tag that isn't `v<workspace version>` or a version without a CHANGELOG section.
"""

import logging
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
_log = logging.getLogger("packaging.release_notes")


class ReleaseError(Exception):
    """The tag or the changelog doesn't fit a release."""


def workspace_version(root: Path = ROOT) -> str:
    """The version in the workspace's Cargo.toml."""
    return tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]


def version_of(tag: str, version: str) -> str:
    """The tag's version, when it is `v<version>`."""
    if tag != f"v{version}":
        raise ReleaseError(f"the tag {tag!r} isn't v{version}, the workspace's version")
    return version


def section(changelog: str, version: str) -> str:
    """The text under `## [version]` up to the next version's heading, without the heading."""
    heading = re.compile(rf"^## \[{re.escape(version)}\][^\n]*\n", re.MULTILINE)
    found = heading.search(changelog)
    if not found:
        raise ReleaseError(f"CHANGELOG.md has no section for {version}")
    rest = changelog[found.end() :]
    following = re.search(r"^## \[", rest, re.MULTILINE)
    text = (rest[: following.start()] if following else rest).strip()
    if not text:
        raise ReleaseError(f"CHANGELOG.md's section for {version} is empty")
    return text + "\n"


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        _log.error("usage: python packaging/release_notes.py <tag> <notes file>")
        return 2
    tag, notes = argv
    try:
        version = version_of(tag, workspace_version())
        text = section((ROOT / "CHANGELOG.md").read_text(encoding="utf-8"), version)
    except ReleaseError as err:
        _log.error("%s", err)
        return 1
    Path(notes).write_text(text, encoding="utf-8", newline="\n")
    _log.info("Timtapper %s: notes written to %s", version, notes)
    return 0


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    sys.exit(main(sys.argv[1:]))
