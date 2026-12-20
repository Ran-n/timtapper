#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 10:57:55.687361
Revised: 2026/12/20 11:04:10.446386

The files AndroidTarget.pick_file pushes to the phone's Downloads are removed in quit(), also when a test failed
before its own clean-up, and the phone is closed whatever an earlier step did. The phone is a fake: no adb, no emulator.
"""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tests" / "rendered_rust"))

from rs_android import PACKAGE, AndroidTarget


class FakePhone:
    """Records what the target asks of the phone, in order."""

    def __init__(self) -> None:
        self.calls: list[tuple] = []

    def run(self, *args, check=True, **kwargs) -> str:
        self.calls.append(("run", *args))
        return ""

    def shell(self, *args, check=True) -> str:
        self.calls.append(("shell", *args))
        return ""

    def stop(self, package: str) -> None:
        self.calls.append(("stop", package))

    def uninstall(self, package: str) -> None:
        self.calls.append(("uninstall", package))

    def close(self) -> None:
        self.calls.append(("close",))


def target_with(phone: FakePhone, pushed: list[str]) -> AndroidTarget:
    target = object.__new__(AndroidTarget)
    target.phone = phone
    target.pushed = pushed
    target.port = None
    target.relay = None
    target.browser = None
    target.playwright = None
    return target


def removed(phone: FakePhone) -> list[str]:
    return [call[-1] for call in phone.calls if call[:2] == ("shell", "rm")]


def test_quit_removes_what_pick_file_pushed():
    phone = FakePhone()
    target = target_with(phone, ["/sdcard/Download/a.json", "/sdcard/Download/b.json"])

    target.quit()

    assert removed(phone) == ["/sdcard/Download/a.json", "/sdcard/Download/b.json"]
    assert target.pushed == []
    assert phone.calls[-1] == ("close",)


def test_a_failed_disconnect_still_removes_the_files_and_closes_the_phone(monkeypatch):
    phone = FakePhone()
    target = target_with(phone, ["/sdcard/Download/a.json"])

    def broken_disconnect() -> None:
        raise RuntimeError("the relay is gone")

    monkeypatch.setattr(target, "_disconnect", broken_disconnect)

    with pytest.raises(RuntimeError, match="relay is gone"):
        target.quit()

    assert removed(phone) == ["/sdcard/Download/a.json"]
    assert phone.calls[-1] == ("close",)


def test_restart_removes_the_pushed_files_too(monkeypatch):
    phone = FakePhone()
    target = target_with(phone, ["/sdcard/Download/a.json"])
    monkeypatch.setattr(target, "_disconnect", lambda: None)
    monkeypatch.setattr(target, "_start", lambda playwright: None)

    target.restart()

    assert removed(phone) == ["/sdcard/Download/a.json"]
    assert ("stop", PACKAGE) in phone.calls
