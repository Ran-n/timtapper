#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 11:04:13.988681
Revised: 2026/12/20 11:04:13.988681

A failed Android release build leaves no half-filled target/android-release, and a failed bundle copy leaves no
partial signed.aab. Every path is a temporary folder and every process is faked: no dx, Gradle, signer or secret.
"""

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "android"))

import build
import signing
from signing import UploadKey


@pytest.fixture
def build_folders(monkeypatch, tmp_path) -> Path:
    """Every folder the build writes to, moved under tmp_path before any step can touch the real ones."""
    root = tmp_path / "root"
    root.mkdir()
    project = root / "gradle"
    monkeypatch.setattr(build, "STAGE", root / "android-release")
    monkeypatch.setattr(build, "DIST", root / "dist")
    monkeypatch.setattr(build, "GRADLE_PROJECT", project)
    monkeypatch.setattr(build, "JNI_LIBS", project / "jniLibs")
    monkeypatch.setattr(build, "ASSETS", project / "assets")
    monkeypatch.setattr(build, "UploadKey", type("Key", (), {"load": staticmethod(lambda: None)}))
    monkeypatch.setattr(build, "build_env", lambda: {})
    return root


def test_a_failed_library_build_leaves_no_stage_folder(build_folders, monkeypatch):
    commands: list[list[str]] = []

    def dx_fails_after_one_library(command, **kwargs):
        commands.append(command)
        if command[0] == "dx":
            (build.STAGE / "arm64-v8a").mkdir(parents=True)
            (build.STAGE / "arm64-v8a" / "libmain.so").write_bytes(b"half")
            raise subprocess.CalledProcessError(1, command)
        return subprocess.CompletedProcess(command, 0)

    monkeypatch.setattr(build.subprocess, "run", dx_fails_after_one_library)

    with pytest.raises(subprocess.CalledProcessError):
        build.main(["1.6.0"])

    assert not build.STAGE.exists()
    assert not any("gradlew" in command[0] for command in commands)  # no project to stop yet


def test_a_failed_bundle_copy_leaves_no_partial_signed_bundle(tmp_path, monkeypatch):
    unsigned = tmp_path / "app.aab"
    unsigned.write_bytes(b"bundle")
    out = tmp_path / "timtapper-1.6.0.aab"

    def half_copy(source, target):
        Path(target).write_bytes(b"bun")
        raise OSError("disk full")

    def no_signer(*args, **kwargs):
        pytest.fail("jarsigner must not run after a failed copy")

    monkeypatch.setattr(signing.shutil, "copyfile", half_copy)
    monkeypatch.setattr(signing.subprocess, "run", no_signer)

    with pytest.raises(OSError, match="disk full"):
        signing.sign_bundle(unsigned, out, UploadKey("store.jks", "upload", "secret"))

    assert sorted(p.name for p in tmp_path.iterdir()) == ["app.aab"]
