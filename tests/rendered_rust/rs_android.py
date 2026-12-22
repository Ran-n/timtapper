#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.750907
Revised: 2026/12/22 03:12:07.238865

The driven APK (`com.breren.timtapper.driven`) on an Android emulator, driven through its WebView's developer tools
socket, forwarded by adb. tests/rendered_rust/android_phone.py boots the emulator headless when none runs; everything
this changes on the phone (the installed app, the port forward, a booted emulator) is undone in quit(). The AVD is
TIMTAPPER_AVD's, else tests/rendered_rust/android_phone.py's default, the shared test phone (unlocked with its PIN
when it boots)."""

import logging
import time
from contextlib import ExitStack
from pathlib import Path

from playwright.sync_api import TimeoutError as PlaywrightTimeoutError

from rs_cdp_relay import CdpRelay
from rs_targets import BOOT_TIMEOUT, DX_OUT, DriverError, Target, free_port

APK = DX_OUT / "android" / "app" / "app" / "build" / "outputs" / "apk" / "debug" / "app-debug.apk"
_log = logging.getLogger("tests.rendered_rust.android")

PACKAGE = "com.breren.timtapper.driven"
ACTIVITY = f"{PACKAGE}/dev.dioxus.main.MainActivity"  # dx's activity, whatever the package is called
# the app's area between the system bars, in pixels, that the baselines were drawn at: left to the emulator, its
# height moved by 8 px from one boot to the next (the bars' heights differ)
APP_AREA = (1080, 2210)


NARROW = 360  # dp, the narrowest phones


class AndroidTarget(Target):
    name = "android"

    def __init__(self, playwright, scratch: Path) -> None:
        from android_phone import Phone

        if not APK.exists():
            raise DriverError(f"{APK} is missing: run python tests/rendered_rust/build_driven.py android")
        self.phone = Phone(scratch / "emulator.log")
        self.scratch = scratch
        self.pushed: list[str] = []  # files put in the phone's Downloads, removed in quit()
        self.playwright = playwright
        self.port = None
        self.relay = None
        self.browser = None
        self.width = 0  # the display's width in dp, once sized
        try:
            # Wi-Fi and mobile data off for the run (Phone.close puts them back): the driven app asks no site, and a
            # request that did would fail here rather than reach the internet
            self.phone.go_offline()
            self.phone.size_app(APP_AREA[0] / self.phone.scale, self._height())
            self.width = round(APP_AREA[0] / self.phone.scale)
            self.phone.run("logcat", "-b", "crash", "-c")  # only this run's crashes are reported in quit()
            self.phone.install(APK)
            self.phone.clear(PACKAGE)
            self._start(playwright)
        except Exception:
            self.quit()
            raise

    def _start(self, playwright) -> None:
        """The app started, its WebView's developer tools forwarded and relayed, and Playwright on its page."""
        self.phone.shell("am", "start", "-n", ACTIVITY)  # no -W: the readiness waits below are the driver's own
        socket_name = self._devtools_socket()
        self.port = free_port()
        self.phone.run("forward", f"tcp:{self.port}", f"localabstract:{socket_name}")
        self.relay = CdpRelay(self.port)
        self.browser = self._connect(playwright)
        self.page = self._app_page()
        self.wait_ready()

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
        # the WebView rounds its width up to whole dp: 412.19 on the 411.43 dp phone. Its height is checked too: the
        # page is the display between the bars, so a height taken from stale bars shows here (the captures were 19 px
        # taller than their baselines on some boots).
        laid_out = (
            "([width, height]) => Math.abs(document.documentElement.getBoundingClientRect().width - width) < 2"
            " && Math.abs(window.innerHeight - height) < 2"
        )
        try:
            self.page.wait_for_function(laid_out, arg=[width, self._height()])
        except PlaywrightTimeoutError as error:
            measured = self.page.evaluate(
                "() => [document.documentElement.getBoundingClientRect().width, window.innerHeight]"
            )
            raise DriverError(
                f"the WebView never laid out {width} x {self._height():.1f} dp (it measured {measured}; the display is "
                f"{self.phone.display_width()} px wide, its bars {self.phone.insets})"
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

    def reopen(self) -> None:
        """The app opened again as from its icon, after its process ended on its own (nothing is stopped here)."""
        self._disconnect()
        self._start(self.playwright)

    def _devtools_socket(self) -> str:
        """The socket the app's WebView serves its developer tools on, once the app runs."""
        deadline = time.monotonic() + BOOT_TIMEOUT
        while time.monotonic() < deadline:
            pid = self.phone.shell("pidof", PACKAGE, check=False).strip()
            if pid:
                sockets = self.phone.shell("cat", "/proc/net/unix")
                if f"webview_devtools_remote_{pid}" in sockets:
                    return f"webview_devtools_remote_{pid}"
            time.sleep(0.5)
        raise DriverError(f"{PACKAGE} never opened its WebView developer tools")

    def _connect(self, playwright):
        """Playwright on the relay, once the WebView's endpoint answers (it opens before it serves)."""
        deadline = time.monotonic() + BOOT_TIMEOUT
        while True:
            try:
                return playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{self.relay.port}", timeout=20_000)
            except Exception:
                if time.monotonic() > deadline:
                    raise
                time.sleep(1)

    def _app_page(self):
        deadline = time.monotonic() + BOOT_TIMEOUT
        while time.monotonic() < deadline:
            pages = [p for c in self.browser.contexts for p in c.pages]
            if pages:
                return pages[0]
            time.sleep(0.5)
        raise DriverError("the WebView shows no page")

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
        if self.phone.wait_on_screen(name, timeout=5) is None:
            self.phone.tap_on_screen("Show roots")
            self.phone.tap_on_screen("Downloads")
        self.phone.tap_on_screen(name)

    def _remove_pushed(self) -> None:
        """Deletes the files pick_file pushed to the phone's Downloads, then forgets them."""
        for pushed in self.pushed:
            self.phone.shell("rm", "-f", pushed, check=False)
        self.pushed.clear()

    def press_back(self) -> None:
        self.phone.keys("back")
        time.sleep(0.5)

    def bring_back(self) -> None:
        """The app to the front again (after back sent it to the background); fails if it died meanwhile."""
        pid = self.phone.shell("pidof", PACKAGE, check=False).strip()
        if not pid:
            raise DriverError("the app is no longer running")
        self.phone.shell("am", "start", "-n", ACTIVITY)  # no -W: the readiness waits below are the driver's own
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
