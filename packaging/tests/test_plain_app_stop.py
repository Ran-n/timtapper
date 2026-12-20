#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 11:00:54.094665
Revised: 2026/12/20 11:04:10.711618

plain_app.stop: when taskkill can't end the app, the fallback ends the app's own processes (its WebView2 children
too) and no other. The process table, the terminating and taskkill are faked: nothing real is ended.
"""

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import plain_app

TABLE = [(100, 1), (101, 100), (102, 101), (103, 100), (200, 1)]  # 100 is the app; 200 an unrelated process


class StubbornProcess:
    """The app after taskkill failed: it does not end within the first wait."""

    pid = 100

    def __init__(self) -> None:
        self.waits = [subprocess.TimeoutExpired("app", 15), 0]

    def wait(self, timeout=None) -> int:
        next_wait = self.waits.pop(0)
        if isinstance(next_wait, Exception):
            raise next_wait
        return next_wait

    def kill(self) -> None:
        pytest.fail("the fallback must end the app's processes itself, not kill only the app")


def test_the_fallback_ends_the_app_and_its_children_and_nothing_else(monkeypatch):
    terminated: list[int] = []
    monkeypatch.setattr(
        plain_app.subprocess, "run", lambda *a, **k: subprocess.CompletedProcess(a, 128, "", "access denied")
    )
    monkeypatch.setattr(plain_app, "process_table", lambda: TABLE, raising=False)
    monkeypatch.setattr(plain_app, "terminate", terminated.append, raising=False)

    plain_app.stop(StubbornProcess())

    assert sorted(terminated) == [100, 101, 102, 103]


def test_descendants_are_the_whole_tree_below_a_process():
    assert sorted(plain_app.descendants(100, TABLE)) == [101, 102, 103]
    assert plain_app.descendants(200, TABLE) == []
