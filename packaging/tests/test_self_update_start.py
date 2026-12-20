#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 10:57:35.685890
Revised: 2026/12/20 11:04:10.384649

UpdatingApp (test_self_update.py) when its start fails: the app it started is ended and its log closed, without a
device or a built app (Popen, connect and taskkill are faked).
"""

import subprocess
from types import SimpleNamespace

import pytest
import test_self_update as self_update
from test_self_update import UpdatingApp

APP_PID = 4242


class FakeProcess:
    """Stands in for the started app: still running, as a failed start leaves it."""

    pid = APP_PID

    def __init__(self, stdout) -> None:
        self.stdout = stdout

    def poll(self):
        return None

    def wait(self, timeout=None) -> int:
        return 0


def test_a_failed_start_ends_the_app_and_closes_its_log(monkeypatch, tmp_path):
    started: dict = {}
    taskkills: list[list[str]] = []

    def popen(args, **kwargs):
        started["process"] = FakeProcess(kwargs["stdout"])
        return started["process"]

    def run(args, **kwargs):
        if args[0] == "taskkill":
            taskkills.append(args)
        return subprocess.CompletedProcess(args, 0, "", "")

    def connect_fails(self) -> None:
        raise self_update.DriverError("the app's WebView never took a connection")

    monkeypatch.setattr(self_update.subprocess, "Popen", popen)
    monkeypatch.setattr(self_update.subprocess, "run", run)
    monkeypatch.setattr(UpdatingApp, "connect", connect_fails)
    monkeypatch.setattr(self_update, "processes_in", lambda folder: [])
    program = tmp_path / "Timtapper" / "timtapper.exe"
    program.parent.mkdir()
    server = SimpleNamespace(sources="http://127.0.0.1:9/", key="key")

    with pytest.raises(self_update.DriverError):
        UpdatingApp(None, program, server, tmp_path)

    assert ["taskkill", "/PID", str(APP_PID), "/T", "/F"] in taskkills
    assert started["process"].stdout.closed
