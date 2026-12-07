#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 18:08:55.348068
Revised: 2026/12/07 15:40:51.646380

Android's own parts of the shell, on the phone: the back key, the phone's dark mode switched with the app open, the
log file, and the app removed from Recents.
The cases of the Python app's tests/android/ that concern the activity.
"""

import re
import time

import pytest

from rs_checks import css_var

pytestmark = pytest.mark.regression


def test_androids_back_key_returns_to_the_list_then_leaves_without_a_crash(shown):
    if shown.name != "android":
        pytest.skip("Android's back key")
    newest = shown.show("/events")
    shown.tap(f"event-{newest}")
    shown.wait_state(lambda s: s["screen"] == f"/event/{newest}")
    shown.press_back()
    shown.wait_state(lambda s: s["screen"] == "/events")
    shown.press_back()
    shown.press_back()
    shown.bring_back()
    assert shown.state()["screen"] == "/events", "the app was in the background, alive, and came back as it was"


def test_switching_androids_dark_mode_keeps_the_app_running_and_followed(shown):
    """dx's activity didn't take dark mode (or a SIM, language or font change) in place: Android recreated it, which
    tao can't survive, and the app aborted."""
    if shown.name != "android":
        pytest.skip("Android's dark mode setting")
    shown.show("/events", mode="system")
    package = "com.breren.timtapper.driven"
    pid = shown.phone.shell("pidof", package).strip()
    light = css_var(shown, "bg")
    try:
        shown.phone.shell("cmd", "uimode", "night", "yes")
        for _ in range(50):
            if css_var(shown, "bg") != light:
                break
            shown.page.wait_for_timeout(200)
        assert css_var(shown, "bg") != light, "System mode didn't follow the phone into dark"
    finally:
        shown.phone.shell("cmd", "uimode", "night", "no")
    assert shown.phone.shell("pidof", package).strip() == pid, "the app was restarted: it had died"
    assert shown.phone.run("logcat", "-d", "-b", "crash", check=False).strip() == "", "the app crashed"


def test_the_app_keeps_its_log_file_in_its_data_folder(shown):
    """Windows' log file is checked by packaging/tests/test_data_folder_move.py; this is Android's."""
    if shown.name != "android":
        pytest.skip("Android's log file")
    shown.show("/events")
    package = "com.breren.timtapper.driven"
    (name,) = shown.phone.shell("run-as", package, "ls", "files/data/logs").split()
    assert re.fullmatch(r"timtapper\.\d{4}-\d\d-\d\d\.log", name), name
    text = shown.phone.shell("run-as", package, "cat", f"files/data/logs/{name}")
    assert "[INFO    ] timtapper: starting" in text, text[-2000:]


def test_removing_the_app_from_recents_stops_its_work_first(shown):
    """Removing the app's task, as swiping it away in Recents does, destroys its activity: `MainActivity.onDestroy`
    stops the background work, and the log says "stopped" (crates/app/timtapper/src/shutdown.rs). The app is started
    again after: tao doesn't survive its activity being destroyed yet."""
    if shown.name != "android":
        pytest.skip("Android's Recents")
    shown.show("/events")
    package = "com.breren.timtapper.driven"
    activities = shown.phone.shell("dumpsys", "activity", "activities")
    task = re.search(rf"Task\{{\w+ #(\d+) type=standard A=\d+:{re.escape(package)}", activities)
    assert task, activities[-2000:]
    try:
        shown.phone.shell("cmd", "activity", "stack", "remove", task[1])
        deadline = time.monotonic() + 15
        log = ""
        while "timtapper.shutdown: stopped" not in log and time.monotonic() < deadline:
            time.sleep(0.5)
            log = shown.phone.shell("run-as", package, "sh", "-c", "cat files/data/logs/*.log", check=False)
        if "timtapper.shutdown: stopped" not in log:
            crash = shown.phone.run("logcat", "-d", "-b", "crash", check=False)
            events = shown.phone.run("logcat", "-d", "-b", "events", "-s", "wm_on_destroy_called", check=False)
            pytest.fail("\n".join(["no 'stopped' in the log", log[-1500:], "crashes:", crash, "destroyed:", events]))
    finally:
        shown.restart()
