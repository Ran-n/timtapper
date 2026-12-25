#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.805668
Revised: 2026/12/25 18:00:04.332539

The driven Windows build in its cloaked WebView2 window, driven through WebView2's debugging port.
"""

import os
import shutil
import subprocess
import time
import urllib.request
from pathlib import Path

from rs_targets import BOOT_TIMEOUT, DX_OUT, DriverError, Target, closed_proxy, free_port
from rs_win_dialog import open_file, skip_if_dialogs_are_replaced

EXE = DX_OUT / "windows" / "app" / "timtapper.exe"
# every proxy setting a library might read, upper and lower case: the driven build's requests go to a closed port
LOOPBACK = "127.0.0.1,localhost"
PROXY_VARIABLES = ("ALL_PROXY", "HTTPS_PROXY", "HTTP_PROXY", "NO_PROXY")


def remove_folder(folder: Path, timeout: float = 30) -> None:
    """Deletes `folder`, trying again while WebView2's helper processes, which outlive the app by a few seconds, still
    hold files in it; fails naming what is left. Every run used to leave its `webview` folder behind."""
    deadline = time.monotonic() + timeout
    while True:
        try:
            shutil.rmtree(folder)
            return
        except FileNotFoundError:
            return
        except OSError as error:
            if time.monotonic() > deadline:
                raise DriverError(f"{folder} couldn't be removed: {error}") from error
            time.sleep(0.5)


def scratch_folder() -> Path:
    """A folder under %PUBLIC%, so no path on screen or in a log names the person running the tests."""
    folder = Path(os.environ.get("PUBLIC", r"C:\Users\Public")) / f"timtapper-rendered-{os.getpid()}"
    remove_folder(folder)
    folder.mkdir(parents=True)
    return folder


class WindowsTarget(Target):
    name = "windows"

    def __init__(self, playwright, scratch: Path, shown: bool = False) -> None:
        if not EXE.exists():
            raise DriverError(f"{EXE} is missing: run uv run python tests/rendered_rust/build_driven.py windows")
        self.playwright = playwright
        self.shown = shown
        self.data = scratch_folder()
        self.log_path = scratch / "app.log"
        self.log = open(self.log_path, "w", encoding="utf-8")  # noqa: SIM115 - open for the app's life
        self.proc = None
        self.browser = None
        try:
            self._start()
        except Exception:
            self.quit()
            raise

    def _start(self) -> None:
        """The app on this target's data folder, and Playwright on its page."""
        self.page_lost = None  # a new app, a new page: one lost page fails its own case, not every later one
        self.port = free_port()
        # a proxy the person set is removed: the driven build's requests must reach the closed one, not go around it
        inherited = {k: v for k, v in os.environ.items() if k.upper() not in PROXY_VARIABLES}
        env = {
            **inherited,
            **dict.fromkeys(PROXY_VARIABLES[:3], closed_proxy()),
            # this machine's own fakes (TCG+, the local sources) are reached directly, never through the closed proxy
            "NO_PROXY": LOOPBACK,
            "no_proxy": LOOPBACK,
            "TIMTAPPER_DATA_DIR": str(self.data / "data"),
            "WEBVIEW2_USER_DATA_FOLDER": str(self.data / "webview"),
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": f"--remote-debugging-port={self.port}",
            # shown when the test needs it, or when the person running the tests asks (docs/development.md)
            "TIMTAPPER_SHOW_TEST_WINDOW": "1"
            if self.shown or os.environ.get("TIMTAPPER_SHOW_TEST_WINDOW") == "1"
            else "0",
        }
        self.proc = subprocess.Popen([str(EXE)], env=env, stdout=self.log, stderr=subprocess.STDOUT)
        self._wait_port()
        self._connect()
        self.wait_ready()

    def _connect(self) -> None:
        self.browser = self.playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{self.port}")
        # on a busy machine WebView2 answers on its port before it has made its page
        context = self.browser.contexts[0]
        self.page = context.pages[0] if context.pages else context.wait_for_event("page", timeout=BOOT_TIMEOUT * 1000)

    def find_page_again(self) -> None:
        """WebView2 on a busy machine can swap its first page for another after Playwright has connected: the app is
        running, and the page held is closed. Connects again and takes the page there is now."""
        if self.page.is_closed():
            self.page_lost = None
            self.browser.close()
            self._connect()

    def _stop(self) -> None:
        if self.browser is not None:
            self.browser.close()
            self.browser = None
        if self.proc is not None and self.proc.poll() is None:
            self.proc.terminate()
            self.proc.wait(15)

    def restart(self) -> None:
        """The app closed and started again on the same data."""
        self._stop()
        time.sleep(1)  # WebView2's helper processes let go of their folder
        self._start()

    def _wait_port(self) -> None:
        deadline = time.monotonic() + BOOT_TIMEOUT
        while time.monotonic() < deadline:
            if self.proc.poll() is not None:
                raise DriverError(f"the app exited with {self.proc.returncode} (log: {self.log.name})")
            try:
                urllib.request.urlopen(f"http://127.0.0.1:{self.port}/json/version", timeout=1).close()
                return
            except OSError:
                time.sleep(0.2)
        raise DriverError("WebView2's debugging port never opened")

    def pick_file(self, testid: str, name: str, data: bytes) -> None:
        """Through Windows' open dialog, answered with window messages (rs_win_dialog)."""
        skip_if_dialogs_are_replaced()
        picked = self.data / name
        picked.write_bytes(data)
        self.page.locator(f"[data-testid={testid}]").click(no_wait_after=True)
        open_file(self.proc.pid, str(picked))

    def data_folder(self) -> Path:
        return self.data / "data"

    def log_text(self) -> str:
        return self.log_path.read_text(encoding="utf-8", errors="replace")

    def quit(self) -> None:
        self._stop()
        self.log.close()
        remove_folder(self.data)
