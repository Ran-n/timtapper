#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 17:40:36.728925
Revised: 2026/12/13 17:40:36.728925

The Windows release's assets appended to its exe (packaging/windows/appended_assets.py): every file goes in with an
index the app reads back (crates/app/timtapper/src/bundle.rs has the same layout and its own tests), and a build
that went wrong is refused rather than shipped without its stylesheets.
"""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "windows"))
from appended_assets import MAGIC, append, read_index  # packaging/windows/, found through the path above

pytestmark = pytest.mark.regression


def folder_of(root: Path, files: dict[str, bytes]) -> Path:
    for name, data in files.items():
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_bytes(data)
    return root


def test_every_file_is_appended_and_read_back_by_name(tmp_path):
    exe = tmp_path / "timtapper.exe"
    exe.write_bytes(b"MZ the program")
    files = {"shared-dxh1.css": b"body{visibility:visible}", "leaders-dxh2/OP01-001.webp": b"RIFF....WEBP"}
    assert append(exe, folder_of(tmp_path / "assets", files)) == 2
    data = exe.read_bytes()
    assert data.startswith(b"MZ the program") and data.endswith(MAGIC), "the program is kept as it was"
    index = read_index(exe)
    assert sorted(index) == sorted(files)
    for name, (offset, length) in index.items():
        assert data[offset : offset + length] == files[name]


def test_an_exe_without_assets_reads_as_none(tmp_path):
    exe = tmp_path / "timtapper.exe"
    exe.write_bytes(b"MZ the program, with nothing after it")
    assert read_index(exe) == {}


@pytest.mark.parametrize("case", ["missing folder", "empty folder", "appended twice"])
def test_a_build_that_went_wrong_is_refused(tmp_path, case):
    exe = tmp_path / "timtapper.exe"
    exe.write_bytes(b"MZ the program")
    assets = tmp_path / "assets"
    if case == "empty folder":
        assets.mkdir()
    if case == "appended twice":
        append(exe, folder_of(assets, {"a.css": b"x"}))
    with pytest.raises(SystemExit):
        append(exe, assets)
