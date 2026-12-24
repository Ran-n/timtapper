#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 23:39:45.657496
Revised: 2026/12/24 09:45:32.649367

The web release as a visitor meets it, in headless Chromium against the built site (target/web-site, from
packaging/web/build.py): a first visit at 18 Mbit/s is ready no slower than the Rust slice's 1.47 s (medians of
five); after one visit the app opens offline; and a new release takes over on the next visit and keeps the data.

The site is served under /timtapper/ as the Pages hosts do: each file's brotli or gzip copy when the browser accepts
it, kept for ten minutes (GitHub Pages' max-age).

Marker `rust_web` (never in a default run). Build the site first: `python packaging/web/build.py --unsigned`.
"""

import http.server
import importlib.util
import io
import logging
import shutil
import statistics
import sys
import threading
import time
from pathlib import Path

import pytest
from PIL import Image, ImageColor
from playwright.sync_api import TimeoutError as PlaywrightTimeoutError

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests" / "rendered_rust"))
from rs_targets import LOCAL_ONLY  # noqa: E402 - every host but the test's own fails to resolve (Chromium's rules)

# loaded under its own name: test_android_build.py imports packaging/android/build.py as `build`
_SPEC = importlib.util.spec_from_file_location("web_build", ROOT / "packaging" / "web" / "build.py")
web_build = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(web_build)

DARK, LIGHT = web_build.DARK, web_build.LIGHT
pytestmark = pytest.mark.rust_web
_log = logging.getLogger("packaging.tests.web_release")

SITE = ROOT / "target" / "web-site"
DX_SITE = web_build.unstaged()  # dx's output for /timtapper/, kept apart from the root build's
PREFIX = "/timtapper/"
MBIT_18 = 18_000_000 / 8  # bytes a second
SLICE_FIRST_VISIT = 1.47  # seconds, docs/development.md's start-up table
SLICE_REPEAT_VISIT = 1.34
READY = "[data-testid=nav-events]"
# notes in the page, on its own clock from the start of the visit, the frame that first shows READY: Playwright's
# wait_for_selector looks at growing intervals of up to 0.5 s, so a screen ready at 1.0 s could be read as 1.46 s
NOTE_READY = """{
  const look = () => {
    const box = document.querySelector("READY")?.getBoundingClientRect();
    if (box?.width && box.height) window.__readyAt = performance.now();
    else requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
}""".replace("READY", READY)
# the worker's install copies the whole build into its cache; a bound for a slow runner, never a fixed pause
WORKER_TIMEOUT = 120_000  # ms
# listen backlog of the test's server: a worker's install opens a burst of connections at once, and socketserver's
# default of 5 let some wait for a SYN retry (1 s, then 3 s), so an install on a loaded runner took over 30 s
LISTEN_BACKLOG = 128


class _Httpd(http.server.ThreadingHTTPServer):
    request_queue_size = LISTEN_BACKLOG


class PagesServer:
    """A Pages host for one site folder, which `serve` swaps (a new release): precompressed copies, ten-minute
    caching, 404 outside the site."""

    def __init__(self, site: Path) -> None:
        self.site = site
        self.httpd = _Httpd(("127.0.0.1", 0), _handler(self))
        self.url = f"http://127.0.0.1:{self.httpd.server_address[1]}{PREFIX}"
        self.thread = threading.Thread(target=self.httpd.serve_forever, name="pages", daemon=True)
        self.thread.start()

    def file(self, path: str) -> Path | None:
        name = path.split("?", 1)[0].removeprefix(PREFIX)
        if not path.startswith(PREFIX) or ".." in name:
            return None
        file = self.site / (name or "index.html")
        return file if file.is_file() else None

    def close(self) -> None:
        self.httpd.shutdown()
        self.httpd.server_close()
        self.thread.join(5)


TYPES = {".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css"}


def _handler(server: PagesServer):
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:  # http.server's name
            file = server.file(self.path)
            if file is None:
                self.send_error(404)
                return
            body, encoding = file.read_bytes(), None
            accepted = self.headers.get("Accept-Encoding", "")
            for name, suffix in (("br", ".br"), ("gzip", ".gz")):
                packed = file.with_name(file.name + suffix)
                if name in accepted and packed.is_file():
                    body, encoding = packed.read_bytes(), name
                    break
            self.send_response(200)
            self.send_header("Content-Type", TYPES.get(file.suffix, "application/octet-stream"))
            self.send_header("Cache-Control", "max-age=600")
            if encoding:
                self.send_header("Content-Encoding", encoding)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            try:
                self.wfile.write(body)
            except ConnectionError as dropped:
                # the browser drops a request when the new release's worker takes over and reloads the page
                _log.debug("%s dropped by the browser: %s", self.path, dropped)

        def log_message(self, *args) -> None:
            pass

    return Handler


@pytest.fixture(scope="module")
def browser():
    if not (SITE / "sw.js").is_file() or not DX_SITE.is_dir():
        pytest.fail(f"no built site in {SITE} and {DX_SITE}: run python packaging/web/build.py --unsigned")
    built = (SITE / "index.html").read_text(encoding="utf-8")
    if f'<meta name="timtapper-version" content="{web_build.workspace_version()}">' not in built:
        pytest.fail(f"the site in {SITE} is from another version: run python packaging/web/build.py --unsigned")
    from playwright.sync_api import sync_playwright

    with sync_playwright() as pw:
        browser = pw.chromium.launch(args=[LOCAL_ONLY])
        yield browser
        browser.close()


@pytest.fixture
def server():
    pages = PagesServer(SITE)
    yield pages
    pages.close()


def local_context(browser, server: PagesServer):
    """A new browser profile, which reaches only the test's own server (LOCAL_ONLY): checked, since the app's daily
    leader check would otherwise ask optcgapi.com and Limitless TCG from this machine's address."""
    context = browser.new_context(locale="en-US")
    page = context.new_page()
    page.goto(server.url + "sw.js")
    # no-cors: any answer, even a refusal of the page's origin, counts as reached; only a failed connection does not
    reached = page.evaluate(
        "fetch('https://optcgapi.com/api/allSets/', {mode: 'no-cors'}).then(() => true, () => false)"
    )
    assert not reached, "the browser reached a third-party site"
    page.close()
    return context


@pytest.mark.regression
@pytest.mark.parametrize(("scheme", "colour"), [("light", LIGHT), ("dark", DARK)])
def test_the_page_has_the_start_screens_colour_before_the_app_is_drawn(browser, server, scheme, colour):
    """A first visit showed plain white until the app was drawn, in dark mode too. The wasm never arrives here, so
    the page stays as it is before the app; read past the 2 s that hide the unstyled body too."""
    context = browser.new_context(color_scheme=scheme)
    try:
        page = context.new_page()
        page.route("**/*.wasm", lambda route: None)  # never answered
        page.goto(server.url, wait_until="commit")
        page.wait_for_selector("body", state="attached")
        for wait in (0, 2_500):
            page.wait_for_timeout(wait)
            shot = Image.open(io.BytesIO(page.screenshot())).convert("RGB")
            assert shot.getcolors() == [(shot.width * shot.height, ImageColor.getrgb(colour))], f"after {wait} ms"
    finally:
        context.close()


@pytest.mark.parametrize(("system", "mode"), [("light", "dark"), ("dark", "light")])
def test_the_start_colour_is_gone_once_the_app_is_drawn(browser, server, system, mode):
    """The start colour follows the system, the app its own mode: left on `html`, it showed past the end of a page."""
    context = browser.new_context(color_scheme=system, locale="en-US")
    try:
        page = open_ready(context, server.url)
        page.locator("[data-testid=nav-settings]").click()
        page.locator(f"[data-testid=mode-{mode}]").click()
        colours = "[document.documentElement, document.body].map(e => getComputedStyle(e).backgroundColor)"
        root, body = page.evaluate(colours)
        assert root == "rgba(0, 0, 0, 0)", "the page's own colour, the app's, is what the window shows"
        assert ImageColor.getrgb(body) == ImageColor.getrgb({"light": LIGHT, "dark": DARK}[mode])
    finally:
        context.close()


def throttled_visit_seconds(context, server: PagesServer) -> float:
    """A visit in a new tab at 18 Mbit/s: from the start of the page's navigation to the app's first screen."""
    page = context.new_page()
    page.add_init_script(NOTE_READY)
    cdp = context.new_cdp_session(page)
    cdp.send("Network.enable")
    conditions = {"offline": False, "latency": 0, "downloadThroughput": MBIT_18, "uploadThroughput": MBIT_18}
    cdp.send("Network.emulateNetworkConditions", conditions)
    page.goto(server.url)
    return page.wait_for_function("window.__readyAt", timeout=30_000).json_value() / 1000


def first_visit_seconds(browser, server: PagesServer) -> float:
    """From asking for the page to the app's first screen, in a new profile at 18 Mbit/s."""
    context = local_context(browser, server)
    try:
        return throttled_visit_seconds(context, server)
    finally:
        context.close()


def test_a_first_visit_at_18_mbits_is_no_slower_than_the_slice(browser, server):
    times = [first_visit_seconds(browser, server) for _ in range(5)]
    median = statistics.median(times)
    _log.info("first visit at 18 Mbit/s: median %.2f s of %s", median, [round(t, 2) for t in times])
    assert median <= SLICE_FIRST_VISIT, times


def repeat_visit_seconds(browser, server: PagesServer) -> float:
    """From asking for the page to the app's first screen at 18 Mbit/s, in a profile that has visited once: the build
    comes from the worker's cache."""
    context = local_context(browser, server)
    try:
        page = context.new_page()
        page.goto(server.url)
        page.wait_for_selector(READY)
        controlled(page)
        page.close()
        return throttled_visit_seconds(context, server)
    finally:
        context.close()


def test_a_repeat_visit_is_no_slower_than_the_first(browser, server):
    times = [repeat_visit_seconds(browser, server) for _ in range(5)]
    median = statistics.median(times)
    _log.info("repeat visit at 18 Mbit/s: median %.2f s of %s", median, [round(t, 2) for t in times])
    assert median <= SLICE_REPEAT_VISIT, times


# the worker's own state, for a failure: a worker whose install failed is "redundant", and one never installed is absent
WORKER_STATE = """async () => {
  const registration = await navigator.serviceWorker.getRegistration();
  if (!registration) return 'no registration';
  const state = (worker) => (worker ? worker.state : null);
  return { installing: state(registration.installing), waiting: state(registration.waiting),
    active: state(registration.active), controlled: navigator.serviceWorker.controller !== null };
}"""


def controlled(page) -> None:
    """Until the build's worker controls the page (it registers once the first screen is drawn). The wait is for that
    state, up to WORKER_TIMEOUT; a timeout says the worker's states (an install that failed shows as "redundant")."""
    try:
        page.wait_for_function(
            "navigator.serviceWorker && navigator.serviceWorker.controller !== null", timeout=WORKER_TIMEOUT
        )
    except PlaywrightTimeoutError as error:
        raise AssertionError(f"the worker never controlled the page: {page.evaluate(WORKER_STATE)}") from error


def test_after_one_visit_the_app_opens_offline(browser, server):
    context = local_context(browser, server)
    try:
        page = context.new_page()
        page.goto(server.url)
        page.wait_for_selector(READY)
        controlled(page)
        context.set_offline(True)
        page.reload()
        page.wait_for_selector(READY)
        page.locator("[data-testid=nav-stats]").click()
        page.wait_for_selector(".stat-tile, [data-testid=stats-empty], .empty")
    finally:
        context.close()


def next_release(tmp_path: Path) -> Path:
    """The same build staged as release 9.9.9: a new page, so a new worker and cache, as a real release brings."""
    site = tmp_path / "next"
    shutil.copytree(DX_SITE, site)
    for file in site.rglob("*"):
        if file.suffix in {".wasm", ".js"}:
            web_build.release_env.scrub(file)
    web_build.add_worker(site, "9.9.9")
    web_build.compress(site)
    return site


def version(page) -> str:
    return page.locator("meta[name=timtapper-version]").get_attribute("content")


# the start line saying another tab has the data, not "Opening…" nor a failed opening (they share the test id)
SECOND_TAB = "[data-testid=start-line]:has-text('open in another tab')"
WAITING = "async () => { const r = await navigator.serviceWorker.getRegistration(); return !!(r && r.waiting); }"


def until_waiting(page, timeout: float = 30) -> None:
    """Until a new build's worker has installed and waits. Asked with `evaluate`, which awaits the answer:
    `wait_for_function` takes the promise itself as true."""
    deadline = time.monotonic() + timeout
    while not page.evaluate(WAITING):
        if time.monotonic() > deadline:
            raise AssertionError("the new build's worker never finished installing")
        time.sleep(0.25)


def becomes(page, wanted: str, timeout: float = 30) -> None:
    """Until the page is release `wanted`, through the reload the take-over makes (a page mid-navigation is asked
    again)."""
    deadline = time.monotonic() + timeout
    while True:
        try:
            if version(page) == wanted:
                return
        except Exception:  # the page reloading itself; asked again below
            pass
        if time.monotonic() > deadline:
            raise AssertionError(f"the page never became {wanted}")
        time.sleep(0.25)


def open_ready(context, url: str):
    page = context.new_page()
    page.goto(url)
    page.wait_for_selector(READY)
    return page


def open_second(context, url: str):
    """A second tab of the app: it says the first has the data instead of opening it (one tab writes at a time)."""
    page = context.new_page()
    page.goto(url)
    page.wait_for_selector(SECOND_TAB)
    return page


def add_event(page, name: str) -> None:
    page.locator("[data-testid=new-event]").click()
    page.locator("[data-testid=name] input").fill(name)
    page.locator("[data-testid=back]").click()
    page.locator(".event-tile", has_text=name).wait_for()


def test_without_tab_locks_the_tab_left_behind_says_it_stopped_saving_and_reloads(browser, server):
    """A browser with no Web Locks can't keep the second tab out: the tab whose data another tab saved past must say
    so for as long as it is open, and its Reload button shows the other tab's data."""
    context = local_context(browser, server)
    context.add_init_script("Object.defineProperty(Navigator.prototype, 'locks', { get: () => undefined });")
    try:
        behind = open_ready(context, server.url)
        ahead = open_ready(context, server.url)
        add_event(ahead, "Saved by the other tab")
        add_event(behind, "Made in the tab behind")
        banner = behind.locator("[data-testid=stale-banner]")
        banner.wait_for()
        behind.wait_for_timeout(5_000)  # longer than a notice stays
        assert banner.is_visible(), "the banner stays, unlike a notice"
        behind.locator("[data-testid=stale-reload]").click()
        behind.wait_for_selector(READY)
        behind.locator(".event-tile", has_text="Saved by the other tab").wait_for()
        assert behind.locator("[data-testid=stale-banner]").count() == 0
    finally:
        context.close()


def test_a_reloaded_page_never_takes_itself_for_another_tab(browser, server):
    """The reloaded page can ask for the data before its old self has let go of it: it said the app was open in
    another tab, with no other tab there."""
    context = local_context(browser, server)
    try:
        page = open_ready(context, server.url)
        controlled(page)  # the hosts answer /timtapper/events with 404.html; here only the worker does
        for _ in range(8):
            page.reload(wait_until="commit")
            page.wait_for_selector(f"{READY}, {SECOND_TAB}")
            assert page.locator(SECOND_TAB).count() == 0, "a page reloaded alone found itself in another tab"
    finally:
        context.close()


def test_a_new_release_takes_over_on_the_next_visit_and_keeps_the_data(browser, server, tmp_path):
    newer = next_release(tmp_path)
    context = local_context(browser, server)
    try:
        page = open_ready(context, server.url)
        before = version(page)
        add_event(page, "Kept across the update")
        controlled(page)
        other = open_second(context, server.url)  # a second tab, on the old build while the new one takes over
        server.site = newer  # the release is published
        page.reload()  # the old build answers, from its cache
        assert version(page) == before, "a visit is served by the build that was there"
        # the check the browser makes on a visit (it picks the moment itself): the new worker installs and waits
        page.evaluate("navigator.serviceWorker.getRegistration().then(r => r.update())")
        until_waiting(page)
        assert version(other) == before, "the second tab is on the old build"
        page.reload()  # the next visit: the new build takes over, and the page reloads once from it
        becomes(page, "9.9.9")
        page.wait_for_selector(READY)
        page.locator(".event-tile", has_text="Kept across the update").wait_for()
        becomes(other, "9.9.9")  # it reloads too: the old build's cache it read from is gone
        other.wait_for_selector(SECOND_TAB)  # and still leaves the data to the first tab
    finally:
        context.close()
