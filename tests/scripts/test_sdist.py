#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/02 19:11:21.601319
Revised: 2026/12/02 19:11:21.601319

The source release (sdist) holds the project's files only: hatchling packs every file the repo's own .gitignore
doesn't exclude (it never reads the global one), so local tool state such as Claude Code's `.claude/` and flet run's
`.flet/` must be ignored there.
"""

import shutil
import subprocess
import tarfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
LOCAL_STATE = (".claude", ".flet")


@pytest.mark.regression
def test_sdist_leaves_out_local_tool_state(tmp_path: Path) -> None:
    """Releases 1.3.0 to 1.5.0 shipped `.claude/scheduled_tasks.lock` and `.flet/` in their sdist."""
    tree = tmp_path / "tree"
    files = subprocess.run(
        ["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True, text=True
    ).stdout.split("\0")
    for name in filter(None, files):
        if (ROOT / name).is_file():
            (tree / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / name, tree / name)
    shutil.copy2(ROOT / ".gitignore", tree / ".gitignore")
    for folder in LOCAL_STATE:
        (tree / folder).mkdir(exist_ok=True)
        (tree / folder / "state.lock").write_text("{}", encoding="utf-8")
    out = tmp_path / "dist"
    subprocess.run(["uv", "build", "--sdist", "--out-dir", str(out)], cwd=tree, capture_output=True, check=True)
    [archive] = out.glob("*.tar.gz")
    with tarfile.open(archive) as sdist:
        names = [name.split("/", 1)[-1] for name in sdist.getnames()]
    leaked = [name for name in names if name.startswith(LOCAL_STATE)]
    assert not leaked, leaked
    assert "pyproject.toml" in names
