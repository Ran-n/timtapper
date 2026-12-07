#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 03:12:00.650060
Revised: 2026/12/06 03:12:00.650060

The release checks CI runs on a tag: the tag names the workspace version, the CHANGELOG section becomes the notes.
"""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import release_notes  # noqa: E402 - packaging/, found through the path above
from release_notes import ReleaseError, section, version_of  # noqa: E402

CHANGELOG = """# Changelog

## [Unreleased]

### Added

- Something not out yet

## [1.6.0] — 2026-12-06

### Added

- The Rust app

## [1.5.0] — 2026-10-19

### Fixed

- An old fix
"""


def test_a_tag_naming_the_workspace_version_passes() -> None:
    assert version_of("v1.6.0", "1.6.0") == "1.6.0"


@pytest.mark.parametrize("tag", ["1.6.0", "v1.6.1", "v1.6", "v1.6.0-rc1", ""])
def test_a_tag_that_differs_from_the_workspace_version_fails(tag: str) -> None:
    with pytest.raises(ReleaseError, match="isn't v1.6.0"):
        version_of(tag, "1.6.0")


def test_the_notes_are_the_versions_section_alone() -> None:
    assert section(CHANGELOG, "1.6.0") == "### Added\n\n- The Rust app\n"


def test_the_last_section_runs_to_the_end() -> None:
    assert section(CHANGELOG, "1.5.0") == "### Fixed\n\n- An old fix\n"


def test_a_version_without_a_section_fails() -> None:
    with pytest.raises(ReleaseError, match="no section for 1.7.0"):
        section(CHANGELOG, "1.7.0")


def test_a_similar_version_is_not_taken_for_it() -> None:
    with pytest.raises(ReleaseError, match="no section for 1.6"):
        section(CHANGELOG, "1.6")


def test_an_empty_section_fails() -> None:
    with pytest.raises(ReleaseError, match="empty"):
        section("## [2.0.0] — 2027-01-01\n\n## [1.0.0]\n\n- x\n", "2.0.0")


def test_the_real_changelog_has_the_workspace_versions_section() -> None:
    version = release_notes.workspace_version()
    changelog = (release_notes.ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    assert section(changelog, version).strip()


def test_main_writes_the_notes_and_refuses_a_wrong_tag(tmp_path: Path) -> None:
    version = release_notes.workspace_version()
    notes = tmp_path / "notes.md"
    assert release_notes.main([f"v{version}", str(notes)]) == 0
    assert notes.read_text(encoding="utf-8").strip()
    assert release_notes.main(["v0.0.0", str(tmp_path / "other.md")]) == 1
    assert not (tmp_path / "other.md").exists()
    assert release_notes.main([]) == 2
