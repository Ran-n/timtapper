#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/08 04:00:27.645376
Revised: 2026/12/10 21:15:21.130002

Every local link, image and anchor in the project's Markdown (the root `*.md` files and `docs/`) resolves: the file
exists, and an anchor names a heading of it as GitHub, GitLab and Codeberg make anchors from headings.
"""

import re
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
DOCS = sorted([*ROOT.glob("*.md"), *(ROOT / "docs").glob("*.md")])

MARKDOWN_LINK = re.compile(r"\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
HTML_LINK = re.compile(r"""\b(?:href|src)="([^"]+)\"""")
HEADING = re.compile(r"^#{1,6}\s+(.+?)\s*#*\s*$")
FENCE = re.compile(r"^\s*(```|~~~)")
CODE_SPAN = re.compile(r"(`+)(?:(?!\1).)+\1")  # inline code: a link written there is an example, not a link
EXTERNAL = ("http://", "https://", "mailto:")


def prose(text: str) -> list[str]:
    """The lines of `text` outside fenced code blocks."""
    lines, fenced = [], False
    for line in text.splitlines():
        if FENCE.match(line):
            fenced = not fenced
        elif not fenced:
            lines.append(line)
    return lines


def slug(heading: str) -> str:
    """The anchor the forges make of a heading: lower case, punctuation dropped, spaces to hyphens."""
    text = re.sub(r"<[^>]+>", "", heading)
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = re.sub(r"[^\w\- ]", "", text.lower())
    return text.replace(" ", "-")


def anchors(path: Path) -> set[str]:
    """Every anchor `path` has: one per heading, a repeat numbered `-1`, `-2`… as the forges number it."""
    found: set[str] = set()
    seen: dict[str, int] = {}
    for line in prose(path.read_text(encoding="utf-8")):
        if match := HEADING.match(line):
            base = slug(match.group(1))
            count = seen.get(base, 0)
            seen[base] = count + 1
            found.add(base if count == 0 else f"{base}-{count}")
    return found


def links(path: Path) -> list[str]:
    targets = []
    for line in prose(path.read_text(encoding="utf-8")):
        line = CODE_SPAN.sub("", line)
        targets += MARKDOWN_LINK.findall(line) + HTML_LINK.findall(line)
    return [target for target in targets if not target.startswith(EXTERNAL)]


def broken(path: Path) -> list[str]:
    problems = []
    for target in links(path):
        file_part, _, anchor = target.partition("#")
        linked = (path.parent / file_part).resolve() if file_part else path
        if not linked.exists():
            problems.append(f"{target}: no such file")
        elif anchor and linked.suffix == ".md" and anchor not in anchors(linked):
            problems.append(f"{target}: no such heading in {linked.name}")
    return problems


def test_a_link_inside_inline_code_is_an_example_not_a_link(tmp_path):
    page = tmp_path / "page.md"
    page.write_text("# Page\n\nWrite one `- [<n>. title](#anchor)` line, see [the top](#page) or [x](#missing).\n")
    assert broken(page) == ["#missing: no such heading in page.md"]


@pytest.mark.parametrize("path", DOCS, ids=lambda path: str(path.relative_to(ROOT)))
def test_every_local_link_resolves(path):
    assert broken(path) == []


def test_the_slugs_match_the_forges():
    assert slug("Run from source") == "run-from-source"
    assert slug("Why Timtapper?") == "why-timtapper"
    assert slug("The Rust rewrite (branch `rust-rewrite`)") == "the-rust-rewrite-branch-rust-rewrite"
    assert slug("Logging (Rust)") == "logging-rust"


def test_the_checker_finds_a_broken_link(tmp_path):
    page = tmp_path / "page.md"
    page.write_text("# Top\n\n[ok](#top) [gone](missing.md) [bad](#nowhere)\n\n```\n[code](skipped.md)\n```\n")
    assert broken(page) == ["missing.md: no such file", "#nowhere: no such heading in page.md"]
