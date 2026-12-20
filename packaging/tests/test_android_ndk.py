#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 10:59:28.625181
Revised: 2026/12/20 11:04:10.589174

The NDK both packaging/android/build.py and ndk_link.py pick: the newest by version number (9.x is older than 26.x),
the same one in both, and ndk_link's rewritten args file gone once the link is done, however it ends. Clang is faked.
"""

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "android"))

import ndk_link

import build
import signing

NDKS = ["9.0.8", "26.1.10909125", "28.2.13676358"]


@pytest.fixture
def sdk_with_ndks(monkeypatch, tmp_path) -> Path:
    for name in ("NDK_HOME", "ANDROID_NDK_HOME"):
        monkeypatch.delenv(name, raising=False)
    monkeypatch.setenv("ANDROID_HOME", str(tmp_path))
    for name in NDKS:
        (tmp_path / "ndk" / name).mkdir(parents=True)
    return tmp_path


def test_both_scripts_pick_the_newest_ndk_by_version_number(sdk_with_ndks, monkeypatch):
    monkeypatch.setattr(build, "sdk", lambda: sdk_with_ndks)
    expected = sdk_with_ndks / "ndk" / "28.2.13676358"
    assert build.ndk() == expected
    assert expected in ndk_link.ndk_clang().parents


def test_an_sdk_without_an_ndk_says_so(monkeypatch, tmp_path):
    monkeypatch.setenv("ANDROID_HOME", str(tmp_path))
    monkeypatch.delenv("NDK_HOME", raising=False)
    monkeypatch.delenv("ANDROID_NDK_HOME", raising=False)
    (tmp_path / "ndk").mkdir()
    with pytest.raises(SystemExit, match="no NDK"):
        ndk_link.ndk_clang()


def test_the_args_file_is_removed_after_a_link(monkeypatch, tmp_path, sdk_with_ndks):
    args_file = tmp_path / "args.txt"
    args_file.write_text("C:\\a\\b.o\n", encoding="utf-8")
    seen: list[bool] = []

    def link(command, check=False):
        seen.append(Path(command[-1][1:]).exists())
        return subprocess.CompletedProcess(command, 1)

    monkeypatch.setattr(ndk_link, "ndk_clang", lambda: Path("clang.exe"))
    monkeypatch.setattr(ndk_link.subprocess, "run", link)
    monkeypatch.setattr(ndk_link.sys, "argv", ["ndk_link.py", "aarch64-linux-android", f"@{args_file}"])

    assert ndk_link.main() == 1
    assert seen == [True]  # the rewritten file was there for clang
    assert list(tmp_path.glob("*.fixed")) == []


def test_the_args_file_is_removed_when_the_link_cannot_start(monkeypatch, tmp_path, sdk_with_ndks):
    args_file = tmp_path / "args.txt"
    args_file.write_text("C:\\a\\b.o\n", encoding="utf-8")

    def cannot_start(command, check=False):
        raise FileNotFoundError(command[0])

    monkeypatch.setattr(ndk_link, "ndk_clang", lambda: Path("clang.exe"))
    monkeypatch.setattr(ndk_link.subprocess, "run", cannot_start)
    monkeypatch.setattr(ndk_link.sys, "argv", ["ndk_link.py", "aarch64-linux-android", f"@{args_file}"])

    with pytest.raises(FileNotFoundError):
        ndk_link.main()
    assert list(tmp_path.glob("*.fixed")) == []


def test_signing_and_build_share_one_version_order():
    assert signing.version_key("26.1.10909125") > signing.version_key("9.0.8")
    assert signing.version_key("36.0.0-rc1") > signing.version_key("35.0.0")
