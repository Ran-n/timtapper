#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 13:57:33.696915
Revised: 2026/12/20 17:15:22.556005

The in-app updater on an all-users install, end to end: Timtapper 0.0.1 in Program Files finds 0.0.2 on a local
release server, asks Windows for administrator rights, and its elevated helper (elevated.rs) checks and swaps the
program and corrects the all-users record; the app then restarts into 0.0.2.

Marker `windows_admin` (never in a default run, nor with `rust_windows`): a person has to be there. Windows asks three
times, for the test's own install, for the update (the one under test) and for the uninstall; answer Yes to each.

An elevated program gets no environment from the app that asks for it, so 0.0.1 is built here with the test's key
compiled in (`TIMTAPPER_UPDATE_KEY`, debug builds only); the rest is test_self_update.py's.
"""

import os
import shutil
import subprocess
from pathlib import Path

import pytest
from test_self_update import (
    NEW,
    OLD,
    TARGET,
    build_old_installer,
    check_replaced,
    installer_test,
    public_scratch,
    remove_folder,
    running_updater,
    update_through_settings,
    wait_record,
)

from self_update_release import ReleaseServer, build_app, make_key, publish

pytestmark = pytest.mark.windows_admin

INSTALLED = Path(os.environ.get("PROGRAMFILES", r"C:\Program Files")) / "Timtapper-update-test"


@pytest.fixture
def playwright():
    from playwright.sync_api import sync_playwright

    with sync_playwright() as pw:
        yield pw


@pytest.fixture
def builds(tmp_path, monkeypatch) -> dict:
    """Both versions of the app, the old one trusting the key the new one is signed with."""
    secret = tmp_path / "test-signing.key"
    new = build_app(NEW, tmp_path / NEW)
    key = make_key(secret, NEW)
    monkeypatch.setenv("TIMTAPPER_UPDATE_KEY", key)
    old = build_app(OLD, tmp_path / OLD)
    monkeypatch.delenv("TIMTAPPER_UPDATE_KEY")
    released = publish(new, (f"{TARGET}-portable", NEW), folder=tmp_path / "release", secret=secret)
    return {"old": old.parent, "released": released, "key": key}


@pytest.fixture
def all_users(monkeypatch):
    """The installer test's checks on the all-users record and shortcuts, with no real install of either kind there."""
    monkeypatch.setattr(installer_test, "SCOPE", installer_test.Scope(all_users=False))
    installer_test.refuse_beside_a_real_install()
    monkeypatch.setattr(installer_test, "SCOPE", installer_test.Scope(all_users=True))
    installer_test.refuse_beside_a_real_install()
    assert not INSTALLED.exists(), f"{INSTALLED} is there already: not touching it"


def as_administrator(folder: Path, lines: list[str]) -> None:
    """Runs PowerShell `lines` with administrator rights (Windows asks) and waits for them; a declined question or a
    failing line fails the test."""
    script = folder / "elevated.ps1"
    script.write_text("\n".join(["$ErrorActionPreference = 'Stop'", *lines, "exit 0"]), encoding="utf-8-sig")
    arguments = f'-NoProfile -ExecutionPolicy Bypass -File "{script}"'
    start = f"Start-Process powershell -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList '{arguments}'"
    command = f"$p = {start}; exit $p.ExitCode"
    done = subprocess.run(["powershell", "-NoProfile", "-Command", command], capture_output=True, text=True)
    script.unlink()
    assert done.returncode == 0, f"the administrator step failed ({done.returncode}): {done.stderr.strip()}"


def install(setup: Path, assets: Path, folder: Path) -> None:
    quoted = installer_test.quoted
    switches = f'/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /ALLUSERS /DIR="{INSTALLED}"'
    run = f"$p = Start-Process {quoted(setup)} -Wait -PassThru -ArgumentList {quoted(switches)}"
    # a debug build reads its stylesheets from the folder beside it; the installer carries only the program
    copy = f"Copy-Item {quoted(assets)} {quoted(INSTALLED / 'assets')} -Recurse"
    as_administrator(folder, [run, "if ($p.ExitCode -ne 0) { exit $p.ExitCode }", copy])


def uninstall(folder: Path) -> None:
    """The test's install gone, whatever state a failure left it in."""
    quoted = installer_test.quoted
    uninstaller = quoted(INSTALLED / "unins000.exe")
    silent = "'/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'"
    as_administrator(
        folder,
        [
            f"if (Test-Path {uninstaller}) {{ Start-Process {uninstaller} -Wait -ArgumentList {silent} }}",
            "Start-Sleep 3",  # the uninstaller finishes in a copy of itself
            f"if (Test-Path {quoted(INSTALLED)}) {{ Remove-Item {quoted(INSTALLED)} -Recurse -Force }}",
        ],
    )


def test_an_all_users_copy_updates_itself_with_administrator_rights(all_users, builds, playwright, tmp_path):
    setup = build_old_installer(builds, tmp_path / "setup")
    server = ReleaseServer(builds["released"].parent, NEW, key=builds["key"])
    scratch = public_scratch("self-update-all-users")
    program = INSTALLED / "timtapper.exe"
    try:
        install(setup, builds["old"] / "assets", scratch)
        wait_record(OLD)
        with pytest.raises(PermissionError):  # else no administrator rights would be asked for
            (INSTALLED / "probe.txt").write_text("", encoding="utf-8")
        with running_updater(playwright, program, server, scratch) as app:
            update_through_settings(app)
            wait_record(NEW)
        check_replaced(program, builds, server)
        assert not list((scratch / "updates").glob("*")), "the download and its proofs are cleared away"
    finally:
        server.close()
        if INSTALLED.exists():
            uninstall(scratch)
        shutil.rmtree(tmp_path / "setup", ignore_errors=True)
        remove_folder(scratch)
    assert not INSTALLED.exists() and installer_test.record() is None, "the uninstall left something"
