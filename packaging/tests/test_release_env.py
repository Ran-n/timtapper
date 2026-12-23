#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:26:24.557882
Revised: 2026/12/23 22:29:55.453150

packaging/release_env.py: the remap flags a release build gets, and the scan that keeps the builder's name out of
every artifact.
"""

import io
import os
import sys
import zipfile
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import release_env

HOME = Path("C:/Users/builder")
FORMS = release_env.needles(HOME, "builder")
ENV = {"CARGO_HOME": "D:/tools/cargo", "RUSTUP_HOME": "D:/tools/rustup", "RUSTFLAGS": "-C target-cpu=x86-64-v2"}


def test_each_of_the_four_folders_is_remapped_most_general_first():
    flags = release_env.release_env(ENV, HOME)["RUSTFLAGS"].split()
    assert flags == [
        "-C",
        "target-cpu=x86-64-v2",
        f"--remap-path-prefix={HOME}=/home",
        f"--remap-path-prefix={Path('D:/tools/rustup')}=/rustup",
        f"--remap-path-prefix={Path('D:/tools/cargo')}=/cargo",
        f"--remap-path-prefix={release_env.ROOT}=/timtapper",
    ]


def test_cargo_and_rustup_default_to_the_home_folder():
    flags = release_env.release_env({}, HOME)["RUSTFLAGS"]
    assert f"{HOME / '.cargo'}=/cargo" in flags and f"{HOME / '.rustup'}=/rustup" in flags


def test_the_environment_is_a_copy():
    env = dict(ENV)
    release_env.release_env(env, HOME)
    assert env == ENV


def test_a_folder_with_a_space_is_refused():
    with pytest.raises(SystemExit, match="space"):
        release_env.release_env({}, Path("C:/Users/Some One"))


def test_scrub_overwrites_the_workspace_path_in_both_slash_styles_keeping_the_size(tmp_path):
    workspace = Path("D:/Users/builder/sw/timtapper")
    binary = tmp_path / "libmain.so"
    before = b"\x00" + str(workspace).encode() + b"\\crates\\a.css\x00" + workspace.as_posix().encode() + b"/b.css"
    binary.write_bytes(before)
    assert release_env.scrub(binary, workspace, HOME) == 2
    after = binary.read_bytes()
    assert len(after) == len(before)
    assert b"builder" not in after and after.count(b"/timtapper") == 2
    assert after.endswith(b"/timtapper/b.css")


def test_scrub_overwrites_the_home_folder_c_libraries_keep_in_any_case(tmp_path):
    binary = tmp_path / "app.exe"
    before = rb"x C:\Users\builder\.cargo\registry\aws-lc\ec.c y c:\users\BUILDER\CARGO~1\a.c"
    binary.write_bytes(before)
    assert release_env.scrub(binary, Path("D:/elsewhere/timtapper"), HOME) == 2
    after = binary.read_bytes()
    assert len(after) == len(before)
    assert b"builder" not in after.lower() and after.count(b"/home\\") == 2
    assert release_env.scan_bytes("app.exe", after, FORMS) == []


def test_scrub_overwrites_utf16_paths_as_msvc_keeps_them(tmp_path):
    binary = tmp_path / "app.exe"
    wide = r"C:\Users\Builder\.cargo\x.c".encode("utf-16-le")
    before = bytes(2) + wide + bytes(2)
    binary.write_bytes(before)
    assert release_env.scrub(binary, Path("D:/elsewhere/timtapper"), HOME) == 1
    after = binary.read_bytes()
    assert len(after) == len(before)
    assert r"/home\.cargo".encode("utf-16-le") in after
    assert release_env.scan_bytes("app.exe", after, FORMS) == []


def test_scrub_leaves_a_binary_without_the_path_alone(tmp_path):
    binary = tmp_path / "app.exe"
    binary.write_bytes(b"nothing to see")
    assert release_env.scrub(binary, Path("D:/Users/builder/sw/timtapper"), HOME) == 0
    assert binary.read_bytes() == b"nothing to see"


def test_a_workspace_path_too_short_to_overwrite_is_refused(tmp_path):
    binary = tmp_path / "app.exe"
    binary.write_bytes(b"C:/tt/x")
    with pytest.raises(SystemExit, match="too short"):
        release_env.scrub(binary, Path("C:/tt"), HOME)


def zipped(files: dict[str, bytes]) -> bytes:
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w") as archive:
        for name, data in files.items():
            archive.writestr(name, data)
    return buffer.getvalue()


def test_a_home_path_planted_in_a_nested_zip_is_found(tmp_path):
    inner = zipped({"lib/x86_64/libmain.so": b"\0panicked at C:\\Users\\builder\\.cargo\\registry\\src\\x.rs\0"})
    apk = tmp_path / "app.apk"
    apk.write_bytes(zipped({"classes.dex": b"clean", "assets/inner.zip": inner}))
    findings = release_env.scan(apk, HOME, "builder")
    assert {f.where for f in findings} == {f"{apk}!assets/inner.zip!lib/x86_64/libmain.so"}
    assert {f.needle for f in findings} >= {"builder", r"C:\Users\builder"}  # as planted, on any system


def test_utf16_text_and_any_case_are_found(tmp_path):
    exe = tmp_path / "app.exe"
    exe.write_bytes("Built by BUILDER".encode("utf-16-le"))
    assert [f.needle for f in release_env.scan(exe, HOME, "builder")] == ["builder"]


def test_a_clean_artifact_passes(tmp_path):
    site = tmp_path / "site"
    site.mkdir()
    (site / "index.html").write_text("panicked at /timtapper/crates/app/src/main.rs and /cargo/registry/x.rs")
    (site / "app.zip").write_bytes(zipped({"a.wasm": b"/home/.rustup/toolchains"}))
    assert release_env.scan(site, HOME, "builder") == []


def test_check_names_every_finding(tmp_path, monkeypatch):
    bad = tmp_path / "bad.bin"
    bad.write_bytes(b"C:/Users/builder/x")
    monkeypatch.setattr(release_env, "scan", lambda path: release_env.scan_bytes(str(path), path.read_bytes(), FORMS))
    with pytest.raises(SystemExit) as refused:
        release_env.check(bad)
    assert "bad.bin: holds 'builder'" in str(refused.value)
    assert "holds 'C:/Users/builder'" in str(refused.value)


@pytest.mark.skipif(not os.environ.get("TIMTAPPER_RELEASE_ARTIFACTS"), reason="set TIMTAPPER_RELEASE_ARTIFACTS")
def test_the_built_artifacts_pass():
    """The real release artifacts (the folder TIMTAPPER_RELEASE_ARTIFACTS names, e.g. dist/) name nobody."""
    assert release_env.scan(Path(os.environ["TIMTAPPER_RELEASE_ARTIFACTS"])) == []


def test_githubs_shared_account_is_looked_for_only_as_a_home_folder() -> None:
    forms = release_env.needles(Path("/home/runner"))
    assert "runner" not in forms, "Android's own class names hold the word"
    assert any(form.endswith("runner") for form in forms), "the home folder still betrays the machine"
    assert "someone" in release_env.needles(Path("/home/someone")), "a person's name is always looked for"
