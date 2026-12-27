#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.750907
Revised: 2026/12/27 06:08:13.225275

The driven APK (`com.breren.timtapper.driven`) on an Android emulator, driven through its WebView's developer tools
socket, forwarded by adb. tests/rendered_rust/android_phone.py boots the emulator headless when none runs; everything
this changes on the phone (the installed app, the port forward, a booted emulator) is undone in quit(). The AVD is
TIMTAPPER_AVD's, else tests/rendered_rust/android_phone.py's default, the shared test phone (unlocked with its PIN
when it boots)."""

import logging
import math
import time
from contextlib import ExitStack
from pathlib import Path

from playwright.sync_api import TimeoutError as PlaywrightTimeoutError
from rs_android_webview import connect, devtools_socket, page_of, wait_for_page

from rs_cdp_relay import CdpRelay
from rs_targets import DX_OUT, DriverError, Target, free_port

APK = DX_OUT / "android" / "app" / "app" / "build" / "outputs" / "apk" / "debug" / "app-debug.apk"
_log = logging.getLogger("tests.rendered_rust.android")

PACKAGE = "com.breren.timtapper.driven"
ACTIVITY = f"{PACKAGE}/dev.dioxus.main.MainActivity"  # dx's activity, whatever the package is called
# the app opened as its icon does: Android adds a second activity to a task started with another intent
OPEN = ("am", "start", "-a", "android.intent.action.MAIN", "-c", "android.intent.category.LAUNCHER", "-n", ACTIVITY)
# the app's area between the system bars, in pixels, that the baselines were drawn at: left to the emulator, its
# height moved by 8 px from one boot to the next (the bars' heights differ)
APP_AREA = (1080, 2210)
LAUNCH_TIMEOUT = 15  # seconds for a launched app to have a process


NARROW = 360  # dp, the narrowest phones


def webview_px(app_px: float, scale: float) -> int:
    """The WebView's size in device pixels for an app area of `app_px` device pixels at `scale` pixels per dp (2.625 on
    the 420 dpi test phone). Measured on the emulator: the page is whole dp, rounded up (411.43 dp becomes 412), and its
    device size is that dp size rounded up again (1080 px gives 1082, 2210 px gives 2211, 945 px stays 945)."""
    dp = math.ceil(app_px / scale - 1e-9)
    return math.ceil(dp * scale - 1e-9)


class AndroidTarget(Target):
    name = "android"

    def __init__(self, playwright, scratch: Path) -> None:
        from android_phone import Phone

        if not APK.exists():
            raise DriverError(f"{APK} is missing: run uv run python tests/rendered_rust/build_driven.py android")
        self.phone = Phone(scratch / "emulator.log")
        self.scratch = scratch
        self.pushed: list[str] = []  # files put in the phone's Downloads, removed in quit()
        self.playwright = playwright
        self.port = None
        self.relay = None
        self.browser = None
        self.width = 0  # the display's width in dp, once sized
        self.app_px = APP_AREA  # the page's size now, in device pixels
        try:
            # Wi-Fi and mobile data off for the run (Phone.close puts them back): the driven app asks no site, and a
            # request that did would fail here rather than reach the internet
            self.phone.go_offline()
            self.phone.size_app(APP_AREA[0] / self.phone.scale, self._height())
            self.width = round(APP_AREA[0] / self.phone.scale)
            self.phone.run("logcat", "-b", "crash", "-c")  # only this run's crashes are reported in quit()
            self.phone.install(APK)
            self.phone.clear(PACKAGE)
            self._start(playwright, again=True)
        except Exception:
            self.quit()
            raise

    def _start(self, playwright, again: bool = False) -> None:
        """The app started, its WebView's developer tools forwarded and relayed, and Playwright on its page. `again`: a
        launch that gets no process is tried once more. Only for the run's first start: a case that opens the app again
        must see such a launch fail."""
        self.page_lost = None
        self.phone.shell(*OPEN)  # no -W: the readiness waits below are the driver's own
        if again and not self._came_up():
            _log.warning("the app's process never came up: started once more")
            self.phone.shell(*OPEN)
        socket_name = devtools_socket(self.phone, PACKAGE)
        self.port = free_port()
        self.phone.run("forward", f"tcp:{self.port}", f"localabstract:{socket_name}")
        wait_for_page(self.phone, PACKAGE, self.port)
        self.relay = CdpRelay(self.port)
        self.browser = connect(playwright, self.relay.port)
        self.page = page_of(self.browser, self.port)
        self.wait_ready()

    def _came_up(self) -> bool:
        """Whether the app has a process within LAUNCH_TIMEOUT. On 2026-12-23 Android dropped the launch that followed
        the install and `pm clear` before giving it a process, and the whole run failed on it. An app that crashes had
        a process, and quit() reports it."""
        deadline = time.monotonic() + LAUNCH_TIMEOUT
        while time.monotonic() < deadline:
            if self.phone.shell("pidof", PACKAGE, check=False).strip():
                return True
            time.sleep(0.5)
        return False

    def resize(self, window_width: int) -> None:
        """The phone's own width, or a 360 dp phone's for a narrow case: the display itself is resized, as a real
        phone has it. (A width set through DevTools changes `innerWidth` but not the WebView's layout, so the captures
        were the wide page cut off at 360.)"""
        width = NARROW if window_width else round(APP_AREA[0] / self.phone.scale)
        # a field the last case left focused keeps the input method's strip (126 px) over the page: the page is
        # shorter than its baseline until the field lets go, so it lets go before the layout is checked
        self.page.evaluate("() => document.activeElement && document.activeElement.blur()")
        if width != self.width:
            self.phone.size_app(width if window_width else APP_AREA[0] / self.phone.scale, self._height())
            self.width = width
        self.app_px = (NARROW * self.phone.scale if window_width else APP_AREA[0], APP_AREA[1])
        self._wait_for_layout(self.app_px)

    def _wait_for_layout(self, app_px: tuple[float, float]) -> None:
        """Until the WebView is the size its baselines were drawn at, in device pixels, exactly. Chromium lays the page
        out in whole dp and rounds that back up to device pixels (`webview_px`): a WebView 1 px taller than the area
        moves everything anchored to its bottom (the New event button's "+") by that pixel, and 1 px wider moves the
        centred Champion. A tolerance of 2 dp let exactly those sizes through."""
        expected = [webview_px(px, self.phone.scale) for px in app_px]
        laid_out = (
            "([width, height]) => { const d = window.devicePixelRatio;"
            " const r = document.documentElement.getBoundingClientRect();"
            " return Math.abs(r.width * d - width) < 0.5 && Math.abs(r.height * d - height) < 0.5; }"
        )
        try:
            self.page.wait_for_function(laid_out, arg=expected)
        except PlaywrightTimeoutError as error:
            measured = self.page.evaluate(
                "() => { const d = window.devicePixelRatio, r = document.documentElement.getBoundingClientRect();"
                " return [r.width * d, r.height * d]; }"
            )
            raise DriverError(
                f"the WebView never laid out {expected[0]} x {expected[1]} device px (it measured {measured}; the "
                f"display is {self.phone.display_width()} px wide, its bars {self.phone.insets})"
            ) from error

    def _height(self) -> float:
        return APP_AREA[1] / self.phone.scale

    def _disconnect(self) -> None:
        if self.browser is not None:
            self.browser.close()
            self.browser = None
        if self.relay is not None:
            self.relay.close()
            self.relay = None
        if self.port is not None:
            self.phone.run("forward", "--remove", f"tcp:{self.port}", check=False)
            self.port = None

    def restart(self) -> None:
        """The app stopped and started again on the same data."""
        self._disconnect()
        self._remove_pushed()
        self.phone.stop(PACKAGE)
        self._start(self.playwright)

    def detach(self) -> None:
        """The developer tools let go of the page, and the app goes on without them until `reopen`."""
        self._disconnect()

    def reopen(self) -> None:
        """The app opened again as from its icon, after its process ended on its own (nothing is stopped here)."""
        self._disconnect()
        self._start(self.playwright)

    def pick_file(self, testid: str, name: str, data: bytes) -> None:
        """Through Android's own file picker: the file goes to the phone's Downloads, then is picked there."""
        host = self.scratch / name
        host.write_bytes(data)
        on_phone = f"/sdcard/Download/{name}"
        self.phone.run("push", str(host), on_phone)
        # DocumentsUI lists a pushed file only once the media scanner has seen it
        self.phone.shell(
            "am", "broadcast", "-a", "android.intent.action.MEDIA_SCANNER_SCAN_FILE", "-d", f"file://{on_phone}"
        )
        # the app reads the file after the picker closes, so it is removed in quit() (or restart())
        self.pushed.append(on_phone)
        host.unlink()
        # a real touch, found by its label: the WebView opens its file chooser only for one (a click sent over CDP
        # doesn't)
        label = self.page.locator(f"[data-testid={testid}]")
        label.scroll_into_view_if_needed()
        words = label.inner_text().splitlines()[-1].strip()  # the words, not the icon
        self.phone.tap_on_screen(words, exact=True)
        if self.phone.wait_on_screen(name, timeout=20) is None:  # the picker lists a fresh file slowly
            self.phone.tap_on_screen("Show roots")
            self.phone.tap_on_screen("Downloads")
        self.phone.tap_on_screen(name)
        # a tap the picker was still loading ignores: it is sent once more while the picker stays open
        if not self._picker_closed():
            self.phone.tap_on_screen(name)

    def _picker_closed(self) -> bool:
        """Whether the file picker's activity has gone within a few seconds (the app's own page is in front)."""
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            if "documentsui" not in self.phone.top_activity():
                return True
            time.sleep(0.5)
        return False

    def _remove_pushed(self) -> None:
        """Deletes the files pick_file pushed to the phone's Downloads, then forgets them."""
        for pushed in self.pushed:
            self.phone.shell("rm", "-f", pushed, check=False)
        self.pushed.clear()

    def wait_no_keyboard(self) -> None:
        deadline = time.monotonic() + 20
        while self.phone.keyboard_up():
            if time.monotonic() > deadline:
                raise DriverError("the keyboard stayed up after its field was left")
            time.sleep(0.2)
        self._wait_for_layout(self.app_px)

    def press_back(self) -> None:
        self.phone.keys("back")
        time.sleep(0.5)

    def bring_back(self) -> None:
        """The app to the front again (after back sent it to the background); fails if it died meanwhile."""
        pid = self.phone.shell("pidof", PACKAGE, check=False).strip()
        if not pid:
            raise DriverError("the app is no longer running")
        self.phone.shell(*OPEN)  # no -W: the readiness waits below are the driver's own
        if self.phone.shell("pidof", PACKAGE, check=False).strip() != pid:
            raise DriverError("the app was started again: it had died")
        self.settle()

    def write_data_file(self, name: str, text: str) -> None:
        """Leaves the app a file in its data folder (files/data): the debug build's run-as copies it in from the
        phone's scratch folder, as the app's own user does."""
        local = self.scratch / name
        local.write_text(text, encoding="utf-8")
        staged = f"/data/local/tmp/{name}"
        self.phone.run("push", str(local), staged)
        self.phone.shell("run-as", PACKAGE, "sh", "-c", f"mkdir -p files/data && cp {staged} files/data/{name}")
        self.phone.shell("rm", "-f", staged, check=False)

    def today(self) -> str:
        """Today on the phone's clock, which is the app's."""
        return self.phone.shell("date", "+%Y-%m-%d").strip()

    def reach_fake(self, port: int) -> None:
        """The phone's loopback reaches this machine's `port` through adb reverse (a transport of adb's own)."""
        self.phone.run("reverse", f"tcp:{port}", f"tcp:{port}")

    def unreach_fake(self, port: int) -> None:
        self.phone.run("reverse", "--remove", f"tcp:{port}", check=False)

    def set_notification_permission(self, granted: bool) -> None:
        """The runtime permission, granted or revoked through pm (the debug build allows it)."""
        verb = "grant" if granted else "revoke"
        self.phone.shell("pm", verb, PACKAGE, "android.permission.POST_NOTIFICATIONS")

    def log_text(self) -> str:
        """The app's log files, read as the debug build allows (run-as); the app writes them under its files folder."""
        return self.phone.shell("run-as", PACKAGE, "sh", "-c", "cat files/data/logs/*.log", check=False)

    def quit(self) -> None:
        """Ends the app and undoes what the run changed on the phone. Each step runs even when an earlier one fails
        (the last to fail is raised), so the phone is always closed."""
        with ExitStack() as undo:
            undo.callback(self.phone.close)
            undo.callback(self.phone.uninstall, PACKAGE)
            undo.callback(self.phone.stop, PACKAGE)
            undo.callback(self._remove_pushed)
            undo.callback(self._disconnect)
            undo.callback(self._log_crashes)

    def _log_crashes(self) -> None:
        crash = self.phone.run("logcat", "-d", "-b", "crash", check=False)
        if crash.strip():
            _log.error("the app crashed on the phone:\n%s", crash[-4000:])
