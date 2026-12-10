#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 14:59:22.167926
Revised: 2026/12/10 21:15:21.748952

Quitting the plain app on Windows (`plain_app.py`): the window closed, or the Windows session ending, while the leader
check's download hangs. Within 2 s the log ends with "stopped" and, for a closed window, the process is gone
(`crates/app/timtapper/src/shutdown.rs`). The download goes to this test's own proxy, which takes the connection and
never answers: nothing leaves the machine, and the download stays in flight. The window gets its messages as Windows
sends them; no input is taken from the person at the machine.

Marker `rust_windows` (never in a default run).
"""

import socket
import time
from collections.abc import Generator
from contextlib import contextmanager

import pytest

from plain_app import WM_CLOSE, end_session, post, running

pytestmark = pytest.mark.rust_windows

QUIT_WITHIN = 2.0
STOPPED = "timtapper.shutdown: stopped"


@contextmanager
def silent_proxy() -> Generator[socket.socket]:
    """A local proxy that takes connections and never answers."""
    with socket.socket() as server:
        server.bind(("127.0.0.1", 0))
        server.listen()
        server.settimeout(60)
        yield server


def stopped_within(app, seconds: float) -> bool:
    """Whether the app logs "stopped" within `seconds`."""
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if STOPPED in app.log():
            return True
        time.sleep(0.05)
    return False


def test_closing_the_window_during_a_download_quits_within_two_seconds(program, scratch):
    with silent_proxy() as proxy, running(program, scratch, proxy.getsockname()[1]) as app:
        held, _ = proxy.accept()  # the leader check's download is in flight
        with held:
            post(app.proc.pid, WM_CLOSE)
            posted = time.monotonic()
            app.proc.wait(10)
            took = time.monotonic() - posted
            log = app.log()
    assert took < QUIT_WITHIN, f"{took:.2f} s"
    assert "fetching url=" in log, "the download had started"
    assert log.rstrip().endswith(STOPPED), log[-2000:]


def test_the_windows_session_ending_during_a_download_stops_the_app_in_time(program, scratch):
    """Windows ends the process once the app has answered WM_ENDSESSION; a test can't, so this checks the app stopped
    its work and said so within the 2 s. (Left running, tao then panics on its next event, which a real session's end
    never gets to.)"""
    with silent_proxy() as proxy, running(program, scratch, proxy.getsockname()[1]) as app:
        held, _ = proxy.accept()
        with held:
            started = time.monotonic()
            end_session(app.proc.pid)
            assert stopped_within(app, QUIT_WITHIN - (time.monotonic() - started)), app.log()[-2000:]
