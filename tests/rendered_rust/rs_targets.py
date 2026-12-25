#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.832787
Revised: 2026/12/25 18:00:04.268712

The Rust app on each platform it ships to, behind one interface, so every rendered case runs on all of them:

    windows   the driven build in its cloaked WebView2 window, through WebView2's debugging port (marker `rust_windows`)
    web       the driven web build in headless Chromium (marker `rust_web`)
    android   the driven APK on an emulator, through the WebView's developer-tools socket (marker `rust_android`)

All three are driven the same way: Playwright over the Chrome DevTools Protocol. Input is posted to the page (never
the person's mouse or keyboard); state comes from the app's test driver (`window.timtapperDriver`, the
`#timtapper-state` element), never from pixels; captures are the page's own. Build the driven apps first with
`uv run python tests/rendered_rust/build_driven.py`.
"""

import io
import json
import socket
import time
from datetime import datetime
from pathlib import Path

from PIL import Image
from playwright.sync_api import Error as PlaywrightError

ROOT = Path(__file__).resolve().parents[2]
DX_OUT = ROOT / "target" / "dx" / "timtapper" / "debug"

BOOT_TIMEOUT = 120  # seconds for an app to answer its first command
# Chromium's host rules: every host but this machine's own fails to resolve, so no request leaves the machine (the
# rendered web build and packaging/tests/test_web_release.py use it)
LOCAL_ONLY = "--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1"
# the Python desktop window's client area (412 x 892 less the frame); a `width` of 360 (the narrowest window) leaves 344
CLIENT_HEIGHT = 853
WINDOW_FRAME = 16
DEFAULT_WIDTH = 412
# the version lines (Settings › Updates, About) are painted over in captures, so a version bump changes no baseline, and
# so is the time From TCG+ was last read, which is the clock's; the tests read their text instead
VERSION_LINES = "[data-testid=update-version], [data-testid=about-version], [data-testid=tcg-plus-updated]"
ONE_LINE_VERSION = f"{VERSION_LINES} {{ white-space: nowrap !important; overflow: hidden !important; }}"
HIDE_VERSION = (
    f"{VERSION_LINES} {{ color: transparent !important; background: #808080 !important; }}"
    + ONE_LINE_VERSION  # one line whatever the version's width
)
# set from `show` on: a version line that wraps (2.2.0 is wider than 2.1.0 in Poppins) would otherwise move everything a
# case scrolls to before the capture applies HIDE_VERSION
PIN_VERSION_LINES = f"""() => {{
    const style = document.getElementById('tt-one-line-version') || document.createElement('style');
    style.id = 'tt-one-line-version';
    style.textContent = {ONE_LINE_VERSION!r};
    document.head.appendChild(style);
}}"""


def client_width(window_width: int) -> int:
    """The dp a window `window_width` wide gives the page: 0 is the default window."""
    return (window_width or DEFAULT_WIDTH) - WINDOW_FRAME


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class DriverError(RuntimeError):
    """The app's test driver refused a command or never answered."""


class Target:
    """One running app. Subclasses start it and hand over its Playwright page (`self.page`)."""

    name = ""
    page = None
    page_lost: str | None = None  # why the page closed under the driver; then every call fails at once, until a restart

    # ---- the driver ---------------------------------------------------------------
    def wait_ready(self) -> None:
        """Until the app's driver answers. The webview may still be loading its first page: a check that meets that
        navigation ("execution context was destroyed") is simply made again."""
        deadline = time.monotonic() + BOOT_TIMEOUT
        while time.monotonic() < deadline:
            try:
                if self.page.evaluate("() => typeof window.timtapperDriver === 'function'"):
                    self.call("dialogs")  # answers only once the channel runs
                    return
            except Exception as error:  # a page mid-navigation, retried below
                last = error
                self.find_page_again()
            else:
                last = None
            time.sleep(0.2)
        raise DriverError(f"{self.name}: the app's driver never started ({last})")

    def find_page_again(self) -> None:
        """Finds the app's page again when the one held closed while the app was starting (nothing to do here)."""

    def call(self, cmd: str, **args):
        if self.page_lost is not None:  # fail at once: the page is gone and every later call would fail the same way
            raise DriverError(f"{cmd}: {self.page_lost}")
        try:
            reply = self.page.evaluate("c => window.timtapperDriver(c)", {"cmd": cmd, **args})
        except PlaywrightError as error:
            if "has been closed" not in str(error):
                raise
            self.page_lost = (
                f"the WebView's page closed under the driver ({error}); the app is no longer running on the phone "
                "or its WebView was torn down; the cases after this one cannot run"
            )
            raise DriverError(f"{cmd}: {self.page_lost}") from error
        if not reply["ok"]:
            raise DriverError(f"{cmd}: {reply['error']}")
        return reply["result"]

    def state(self) -> dict:
        return json.loads(self.page.text_content("#timtapper-state"))

    def wait_state(self, check, timeout: float = 10.0) -> dict:
        """The state once `check(state)` holds; fails with the last state after `timeout` seconds."""
        deadline = time.monotonic() + timeout
        state = {}
        while time.monotonic() < deadline:
            try:
                state = self.state()
            except Exception:  # the element is rebuilt with each screen: read it again
                state = {}
            if state and check(state):
                return state
            time.sleep(0.05)
        raise AssertionError(f"{self.name}: state never matched; last {state}")

    def event(self, event_id: int) -> dict:
        return self.call("event", id=event_id)

    # ---- showing a screen ---------------------------------------------------------
    def show(self, route: str = "/events", *, mode: str = "dark", lang: str = "en", width: int = 0) -> int:
        """The demo data fresh, in gruvbox, `mode` and `lang`, at `width`, on `route` ({newest} is the newest
        event's id); returns that id."""
        self.resize(width)
        self.call("appearance", lang=lang, mode=mode, theme="gruvbox")
        generation = self.state()["generation"]
        newest = self.call("reset")
        self.wait_state(lambda s: s["generation"] > generation and s["screen"] == "/events")
        route = route.format(newest=newest)
        if route != "/events":
            self.go(route)
        self.page.evaluate(PIN_VERSION_LINES)
        self.settle()
        return newest

    def go(self, route: str) -> None:
        self.call("go", route=route)
        self.wait_state(lambda s: s["screen"] == route)

    def resize(self, window_width: int) -> None:
        """The page as a window `window_width` wide gives it, checked: an override sent through a DevTools session of
        its own ended with that session, so the "narrow" captures were the default width up to 2.3.1."""
        width = client_width(window_width)
        self.page.set_viewport_size({"width": width, "height": CLIENT_HEIGHT})
        self.page.wait_for_function("width => window.innerWidth === width", arg=width)

    def leave_field(self, field) -> None:
        """Leaves the focused `field` and puts it in the middle of the page, for a picture: with a field focused,
        Android moves the page by its keyboard's room, a different amount on each run."""
        self.page.evaluate("() => document.activeElement && document.activeElement.blur()")
        self.wait_no_keyboard()
        field.evaluate("field => field.scrollIntoView({block: 'center'})")
        self.settle()

    def wait_no_keyboard(self) -> None:
        """Until the on-screen keyboard is gone (none here)."""

    def settle(self) -> None:
        """Stylesheets and fonts loaded, pictures decoded, estimates worked out and two frames drawn."""
        self.page.evaluate(
            """async () => {
                const sheets = [...document.querySelectorAll('link[rel=stylesheet]')].filter(l => !l.sheet);
                await Promise.all(sheets.map(l => new Promise(done => {
                    l.addEventListener('load', done, {once: true});
                    l.addEventListener('error', done, {once: true});
                })));
                // each face asked for: `fonts.ready` alone answers before a font the next layout needs is requested
                await Promise.all([...document.fonts].map(f => f.load()));
                await document.fonts.ready;
                await Promise.all([...document.images].map(i => i.decode().catch(() => {})));
                // the chance of each top is worked out after the rows are drawn (crates/ui/shared/src/tops.rs)
                while (document.querySelector('[data-testid=tops][data-ready=false]')) {
                    await new Promise(r => setTimeout(r, 20));
                }
                await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
            }"""
        )

    # ---- input and captures ---------------------------------------------------------
    def tap(self, testid: str, nth: int = 0) -> None:
        self.page.locator(f"[data-testid='{testid}']").nth(nth).click()
        self.settle()

    def capture(self) -> Image.Image:
        self.settle()
        # a style, not the screenshot's `mask`: that needs the popover API, which Android's WebView lacks
        png = self.page.screenshot(animations="disabled", caret="hide", style=HIDE_VERSION)
        return Image.open(io.BytesIO(png)).convert("RGB")

    def pick_file(self, testid: str, name: str, data: bytes) -> None:
        """Picks a file `name` holding `data` through the file input inside `testid`, the way this platform picks
        one. The web hands the bytes to the input; the desktop and Android builds read a picked file by its path, so
        their targets go through the real picker."""
        self.page.locator(f"[data-testid={testid}] input[type=file]").set_input_files(
            files=[{"name": name, "mimeType": "application/json", "buffer": data}]
        )

    def data_folder(self) -> Path | None:
        """The folder the app keeps its data in, where a test may leave a file for it (Windows); None elsewhere."""
        return None

    def write_data_file(self, name: str, text: str) -> None:
        """Leaves the driven app a file in its data folder (Windows: the folder itself)."""
        folder = self.data_folder()
        if folder is None:
            raise NotImplementedError(f"{self.name} has no data folder a test can write")
        (folder / name).write_text(text, encoding="utf-8")

    def today(self) -> str:
        """Today's date (YYYY-MM-DD) on the app's clock: the host's, here."""
        return datetime.now().strftime("%Y-%m-%d")

    def reach_fake(self, port: int) -> None:
        """Lets the app reach a local fake server on this machine's `port` (the host's own loopback: nothing to do)."""

    def unreach_fake(self, port: int) -> None:
        """Undoes `reach_fake`."""

    def set_notification_permission(self, granted: bool) -> None:
        """Grants or takes away the system's notification permission (Android 13 and later asks for it; the desktop
        has none, so nothing here)."""

    def quit(self) -> None:
        raise NotImplementedError

    def log_text(self) -> str:
        """What the app logged so far (its standard output, its log file, or the browser's console)."""
        raise NotImplementedError


def closed_proxy() -> str:
    """An HTTP proxy address nothing listens on: a driven build that goes through it fails to connect, and never
    reaches the site. `http://`, since the updater's client ignores a `socks5h://` proxy and would connect directly."""
    return f"http://127.0.0.1:{free_port()}"


def open_target(name: str, playwright, scratch: Path) -> Target:
    if name == "windows":
        from rs_windows import WindowsTarget

        return WindowsTarget(playwright, scratch)
    if name == "web":
        from rs_web import WebTarget

        return WebTarget(playwright)
    if name == "android":
        from rs_android import AndroidTarget

        return AndroidTarget(playwright, scratch)
    raise ValueError(name)
