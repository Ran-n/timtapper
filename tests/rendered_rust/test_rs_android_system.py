#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 18:08:55.348068
Revised: 2026/12/24 10:49:10.597821

Android's own parts of the shell, on the phone: the back key, the phone's dark mode switched with the app open, the
log file, and the app removed from Recents.
The cases of the Python app's tests/android/ that concern the activity.
"""

import io
import re
import shlex
import time

import pytest
from PIL import Image
from playwright.sync_api import TimeoutError as PlaywrightTimeoutError

from rs_android import OPEN
from rs_checks import css_var
from start_screen import DARK, LIGHT  # packaging/android, put on the path by conftest.py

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


def test_androids_back_key_closes_an_open_menu_before_leaving_the_screen(shown):
    """Back used to leave the event with its menu (or a dialog) still open over the next screen."""
    if shown.name != "android":
        pytest.skip("Android's back key")
    newest = shown.show("/events")
    shown.tap(f"event-{newest}")
    shown.wait_state(lambda s: s["screen"] == f"/event/{newest}")
    shown.tap("event-menu")
    shown.page.locator("#event-menu").wait_for(state="visible")
    shown.press_back()
    shown.page.locator("#event-menu").wait_for(state="detached")
    assert shown.state()["screen"] == f"/event/{newest}", "back closed the menu and stayed on the event"
    shown.press_back()
    shown.wait_state(lambda s: s["screen"] == "/events")


def page_answers(shown) -> str:
    """The page's answers to back so far, as the activity logs them (one line for each press that reached the app)."""
    return shown.phone.shell("logcat", "-d", "-s", "timtapper.back:I", check=False).strip()


def wait_for_the_keyboard(shown, up: bool) -> None:
    for _ in range(100):
        if shown.phone.keyboard_up() == up:
            return
        shown.page.wait_for_timeout(200)
    raise AssertionError(f"the keyboard {'never came up' if up else 'stayed up after back'}")


def back_past_the_keyboard(shown) -> None:
    """The picker opens with its search focused, so Android raises the keyboard, and the first back closes only that (as
    in every Android app). Android calls the keyboard up a moment before the keyboard takes back for itself, and a back
    in that moment goes to the page: then the page has answered, and that press was the one that closes the sheet."""
    wait_for_the_keyboard(shown, up=True)
    before = page_answers(shown)
    shown.press_back()
    wait_for_the_keyboard(shown, up=False)
    shown.page.wait_for_timeout(500)  # the activity writes its line just after the page answers
    if page_answers(shown) == before:
        assert shown.page.locator("#leader-picker-sheet").is_visible(), "the keyboard's own back left the sheet open"
        shown.press_back()


@pytest.mark.parametrize(
    ("opens", "overlay"),
    [(("event-menu", "delete-event"), "#confirm-dialog"), (("add-round",), "#leader-picker-sheet")],
    ids=["delete-question", "leader-picker"],
)
def test_androids_back_key_closes_a_question_or_the_picker_and_stays(shown, opens, overlay):
    """Back used to leave the event with the question or the picker still open over the next screen."""
    if shown.name != "android":
        pytest.skip("Android's back key")
    newest = shown.show("/event/{newest}")
    for testid in opens:
        shown.tap(testid)
    shown.page.locator(overlay).wait_for(state="visible")
    # the sheet or question slides in: back is pressed once it has settled (a back pressed mid-animation was ignored),
    # and once the page answers back (its bridge, crates/ui/workspace/src/back.rs, is installed by the screen's mount)
    shown.page.wait_for_function("() => document.getAnimations().every(a => a.playState !== 'running')")
    shown.page.wait_for_function("() => typeof window.timtapperBack === 'function'")
    if overlay == "#leader-picker-sheet":
        back_past_the_keyboard(shown)
    else:
        shown.press_back()
    try:
        shown.page.locator(overlay).wait_for(state="detached")
    except PlaywrightTimeoutError as error:  # the app's own log says what the press did
        raise AssertionError(
            f"back did not close {overlay}; the page's answers: {page_answers(shown)[-800:]}; the app's log:\n"
            f"{shown.log_text()[-3000:]}"
        ) from error
    assert shown.state()["screen"] == f"/event/{newest}", "back closed it and stayed on the event"
    assert any(e["id"] == newest for e in shown.state()["events"]), "closing the question deleted nothing"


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


def strip_colours(phone) -> list[str]:
    """The colour most of the status bar's strip has, then the navigation bar's."""
    shot = Image.open(io.BytesIO(phone.run("exec-out", "screencap", "-p", binary=True))).convert("RGB")
    top, bottom = phone.bars()
    strips = (shot.crop((0, 0, shot.width, top)), shot.crop((0, shot.height - bottom, shot.width, shot.height)))
    return ["#{:02x}{:02x}{:02x}".format(*max(s.getcolors(s.width * s.height))[1]) for s in strips]


def test_the_bars_take_the_apps_colour_and_follow_the_phones_dark_mode(shown):
    """The bars were grey and black before Android 15, and from 15 they stayed light when the phone went dark with
    the app open, with white icons nobody could read on them."""
    if shown.name != "android":
        pytest.skip("Android's bars")
    shown.show("/events", mode="system")
    try:
        for night, colour in (("no", LIGHT), ("yes", DARK), ("no", LIGHT)):
            shown.phone.shell("cmd", "uimode", "night", night)
            deadline = time.monotonic() + 15
            while (seen := strip_colours(shown.phone)) != [colour] * 2 and time.monotonic() < deadline:
                time.sleep(0.5)
            assert seen == [colour] * 2, f"night mode {night}: the bars are {seen}"
    finally:
        shown.phone.shell("cmd", "uimode", "night", "no")


def test_a_new_system_theme_keeps_the_app_running(shown):
    """New wallpaper colours put a theme overlay on every app: an activity that doesn't declare `assetsPaths` is
    recreated for it, which ended the app (often just after the phone started, when Android applies its own)."""
    if shown.name != "android":
        pytest.skip("Android's system theme")
    shown.show("/events")
    package, setting = "com.breren.timtapper.driven", ("secure", "theme_customization_overlay_packages")
    pid = shown.phone.shell("pidof", package).strip()
    before = shown.phone.shell("settings", "get", *setting).strip()
    key = "android.theme.customization"
    theme = f'{{"{key}.system_palette":"B1611C","{key}.accent_color":"B1611C","{key}.color_source":"preset"}}'
    shown.phone.run("logcat", "-b", "events", "-c")
    try:
        shown.phone.shell("settings", "put", *setting, theme)  # shell() quotes the value itself
        for _ in range(50):
            if "configuration_changed" in shown.phone.run("logcat", "-d", "-b", "events"):
                break
            shown.page.wait_for_timeout(200)
        else:
            pytest.fail("the phone never applied the new theme")
        shown.page.wait_for_timeout(3000)  # Android recreates an activity within a second of the change
        assert shown.phone.shell("pidof", package, check=False).strip() == pid, "the new theme ended the app"
    finally:
        restore = ("delete", *setting) if before == "null" else ("put", *setting, before)
        shown.phone.shell("settings", *restore)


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


def own_crashes(phone, package: str, pids: set[str]) -> list[str]:
    """The crash buffer's lines from the app: its own processes' and its tombstones' (written by crash_dump, which
    names the package); the emulator's other apps crash on their own (Messages, after a boot)."""
    lines = phone.run("logcat", "-d", "-b", "crash", check=False).splitlines()
    return [line for line in lines if package in line or (len(line.split()) > 2 and line.split()[2] in pids)]


# seconds from the swipe-away to the app opened again: at first Android puts the new activity into the old process,
# later into a new one, and a second after the removal it used to end the app by name, the new launch included
REOPEN_DELAYS = (0, 0.3, 0.6, 0.9, 1.3)


def task_of(phone, package: str) -> str:
    activities = phone.shell("dumpsys", "activity", "activities")
    task = re.search(rf"Task\{{\w+ #(\d+) type=standard A=\d+:{re.escape(package)}", activities)
    assert task, activities[-2000:]
    return task[1]


def remove_task(phone, package: str, pid: str) -> None:
    """Removes `package`'s task as Recents does, with the crash log cleared first, and waits (up to 15 s) for the
    process `pid` to end."""
    task = task_of(phone, package)
    phone.run("logcat", "-b", "crash", "-c")
    phone.shell("cmd", "activity", "stack", "remove", task)
    deadline = time.monotonic() + 15
    while phone.shell("pidof", package, check=False).strip() == pid and time.monotonic() < deadline:
        time.sleep(0.5)


def wait_for_log(phone, package: str, line: str, timeout: float = 20) -> str:
    """The app's log files once they hold `line` (the app writes it as it stops, and the process ends after that), or
    what they hold when `timeout` ends."""
    deadline = time.monotonic() + timeout
    while True:
        log = phone.shell("run-as", package, "sh", "-c", "cat files/data/logs/*.log", check=False)
        if line in log or time.monotonic() > deadline:
            return log
        time.sleep(0.5)


def test_removing_the_app_from_recents_stops_its_work_ends_it_cleanly_and_it_reopens_on_its_tab(shown):
    """Removing the app's task, as swiping it away in Recents does, destroys its activity with the process kept, as
    low memory or "Don't keep activities" do. `MainActivity.onDestroy` stops the background work, and the log says
    "stopped" (crates/app/timtapper/src/shutdown.rs); a few seconds later it ends the process, without tao's teardown
    (the app's threads aborted on a destroyed mutex). Opening the app again starts it fresh on the tab it was left on.
    ("Don't keep activities" itself couldn't be switched from adb on the API 34 emulator: the setting written with
    `settings put` left the activity alive, and the Developer options page opened as disabled.)"""
    if shown.name != "android":
        pytest.skip("Android's Recents")
    shown.show("/events")
    shown.tap("nav-stats")
    shown.wait_state(lambda s: s["screen"] == "/stats")
    package = "com.breren.timtapper.driven"
    pid = shown.phone.shell("pidof", package).strip()
    remove_task(shown.phone, package, pid)
    log = wait_for_log(shown.phone, package, "timtapper.shutdown: stopped")
    crashes = own_crashes(shown.phone, package, {pid})
    assert not crashes, "the app crashed:\n" + "\n".join(crashes[-40:])
    still = shown.phone.shell("pidof", package, check=False).strip()
    assert "timtapper.shutdown: stopped" in log and still != pid, f"pid {pid} now {still}; the log: {log[-1500:]}"
    shown.reopen()
    assert shown.state()["screen"] == "/stats", "the app didn't come back on the tab it was left on"
    reopened = shown.phone.shell("pidof", package).strip()
    crashes = own_crashes(shown.phone, package, {pid, reopened})
    assert not crashes, "the app crashed on reopening:\n" + "\n".join(crashes[-40:])


@pytest.mark.parametrize("delay", REOPEN_DELAYS)
def test_the_app_opened_again_right_after_a_swipe_away_starts_on_its_tab(shown, delay):
    """It stayed on its start screen for good when opened within about a second of the swipe: Android either put it in
    the old process, where tao can't start twice, or ended it with the old one."""
    if shown.name != "android":
        pytest.skip("Android's Recents")
    shown.show("/events")
    shown.tap("nav-stats")
    shown.wait_state(lambda s: s["screen"] == "/stats")
    package = "com.breren.timtapper.driven"
    old = shown.phone.shell("pidof", package).strip()
    task = task_of(shown.phone, package)
    shown.phone.run("logcat", "-b", "crash", "-c")
    # one line on the phone: an adb call between the two would add its own delay
    shown.phone.run("shell", f"cmd activity stack remove {task}; sleep {delay}; {shlex.join(OPEN)}")
    shown.phone.shell("sleep", "2")  # past the second after which Android ended the new launch
    shown.reopen()  # only attaches to it: the app is in front already
    new = shown.phone.shell("pidof", package).strip()
    assert new and new != old, f"still the old process {old}"
    assert shown.state()["screen"] == "/stats", "the app didn't come back on the tab it was left on"
    crashes = own_crashes(shown.phone, package, {old, new})
    assert not crashes, "the app crashed:\n" + "\n".join(crashes[-40:])
