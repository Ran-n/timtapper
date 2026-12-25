#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/10 21:25:38.669288
Revised: 2026/12/25 01:15:02.321115

A visitor of the Python web app (1.5.0, its release zip) meets the Rust release, in headless Chromium: the Python site
makes an event and is set to Nord, Dark and Español through its own screens; then the Rust site is published in its
place, the browser's update check installs the Rust worker, and the next visit opens the Rust app with that event
listed and in those settings. Both layouts: under /timtapper/ (the release zip's; target/web-site) and
at the domain root (GitHub; the Python site rebased as its publish step did, target/web-site-root).

The Python site loads Pyodide from cdn.jsdelivr.net and CanvasKit and its fonts from gstatic.com; the browser reaches
those through Tor (socks5 on 127.0.0.1:9050, which must be running) and nothing else: its proxy is the test's own
(CdnProxy), which refuses every other host, so the apps' leader checks never leave the machine. A proxy script (PAC)
won't do: Playwright's headless shell ignores it without a word and connects directly. It drives the Python site through
Flutter's accessibility tree, switched on as a screen reader would.

Marker `rust_web` (never in a default run). Needs both Rust sites (`python packaging/web/build.py --unsigned` and
`... --root`) and the Python 1.5.0 web zip (TIMTAPPER_PYTHON_WEB, default the main checkout's
dist/timtapper-1.5.0-web.zip).
"""

import http.server
import os
import select
import socket
import threading
import time
import zipfile
from pathlib import Path

import pytest
from test_web_release import PagesServer

ROOT = Path(__file__).resolve().parents[2]
PYTHON_WEB = Path(
    os.environ.get("TIMTAPPER_PYTHON_WEB") or ROOT.parent / "timtapper" / "dist" / "timtapper-1.5.0-web.zip"
)
RUST_SITES = {"/timtapper/": ROOT / "target" / "web-site", "/": ROOT / "target" / "web-site-root"}
PYTHON_BASE = "/timtapper/"  # where the Python build put its paths; its GitHub copy was rebased from it
BASE_MARKERS = ('<base href="{}">', 'entrypointBaseUrl: "{}"', 'assetBase: "{}"')  # where flet writes it
CDNS = ("cdn.jsdelivr.net", "www.gstatic.com", "fonts.gstatic.com")
TOR = ("127.0.0.1", 9050)
NOWHERE = "nowhere.invalid"  # .invalid never resolves (RFC 2606)
WORKER = "navigator.serviceWorker.getRegistration()"
EVENT = "Local #1"  # the Python app's name for a first locals event
pytestmark = pytest.mark.rust_web


class CdnProxy:
    """The browser's proxy: tunnels to the CDNs' https through Tor, and a refusal for every other address. `asked`
    lists what the browser asked for."""

    def __init__(self) -> None:
        self.asked: list[str] = []
        self.httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), _tunnel_handler(self))
        self.url = f"http://127.0.0.1:{self.httpd.server_address[1]}"
        threading.Thread(target=self.httpd.serve_forever, name="cdn-proxy", daemon=True).start()

    def close(self) -> None:
        self.httpd.shutdown()
        self.httpd.server_close()


def _tunnel_handler(proxy: CdnProxy) -> type[http.server.BaseHTTPRequestHandler]:
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            proxy.asked.append(self.path)
            self.send_error(403)

        do_POST = do_HEAD = do_OPTIONS = do_GET

        def do_CONNECT(self) -> None:
            proxy.asked.append(self.path)
            host, _, port = self.path.rpartition(":")
            if host not in CDNS or port != "443":
                self.send_error(403)
                return
            try:
                upstream = through_tor(host, int(port))
            except OSError:
                self.send_error(502)
                return
            with upstream:
                self.send_response(200)
                self.end_headers()
                relay(self.connection, upstream)
            self.close_connection = True

        def log_message(self, *_args) -> None:
            pass

    return Handler


def through_tor(host: str, port: int) -> socket.socket:
    """A connection through Tor's SOCKS5 port; Tor looks the name up too, so no DNS query leaves this machine."""
    connection = socket.create_connection(TOR, timeout=60)
    try:
        with connection.makefile("rb") as answers:
            connection.sendall(b"\x05\x01\x00")
            if answers.read(2) != b"\x05\x00":
                raise OSError("Tor refused the SOCKS5 greeting")
            name = host.encode()
            connection.sendall(b"\x05\x01\x00\x03" + bytes([len(name)]) + name + port.to_bytes(2, "big"))
            answer = answers.read(10)  # Tor answers with an IPv4 address
            if len(answer) != 10 or answer[1] != 0:
                raise OSError(f"Tor couldn't reach {host}")
    except BaseException:
        connection.close()
        raise
    return connection


def relay(one: socket.socket, other: socket.socket) -> None:
    """Passes bytes both ways until either side closes or nothing moves for two minutes."""
    one.settimeout(120)
    other.settimeout(120)
    peers = {one: other, other: one}

    def pass_on(side: socket.socket) -> bool:
        data = side.recv(65536)
        peers[side].sendall(data)
        return bool(data)

    try:
        while (readable := select.select(list(peers), [], [], 120)[0]) and all(map(pass_on, readable)):
            pass
    except OSError:  # one side broke off, which ends the tunnel
        return


class HostServer(PagesServer):
    """A Pages host serving its site under `prefix` instead of /timtapper/."""

    def __init__(self, site: Path, prefix: str) -> None:
        self.prefix = prefix
        super().__init__(site)
        self.url = f"http://127.0.0.1:{self.httpd.server_address[1]}{prefix}"

    def file(self, path: str) -> Path | None:
        name = path.split("?", 1)[0].removeprefix(self.prefix)
        if not path.startswith(self.prefix) or ".." in name:
            return None
        file = self.site / (name or "index.html")
        return file if file.is_file() else None


def python_site(folder: Path, base: str) -> Path:
    """The Python 1.5.0 release's site, rebased to `base` as its publish step did for GitHub."""
    with zipfile.ZipFile(PYTHON_WEB) as archive:
        archive.extractall(folder)
    if base != PYTHON_BASE:
        index = folder / "index.html"
        html = index.read_text(encoding="utf-8")
        for marker in BASE_MARKERS:
            assert marker.format(PYTHON_BASE) in html, f"the Python page holds no {marker}"
            html = html.replace(marker.format(PYTHON_BASE), marker.format(base))
        index.write_text(html, encoding="utf-8")
    return folder


@pytest.fixture(scope="module")
def browser():
    assert PYTHON_WEB.is_file(), f"{PYTHON_WEB} is missing (see this module's docstring)"
    for base, site in RUST_SITES.items():
        assert (site / "sw.js").is_file(), f"no Rust site for {base} in {site}: run packaging/web/build.py"
    try:
        socket.create_connection(TOR, timeout=5).close()
    except OSError as error:
        pytest.fail(f"Tor isn't listening on {TOR[0]}:{TOR[1]} ({error}); the Python site needs its CDNs")
    from playwright.sync_api import sync_playwright

    proxy = CdnProxy()
    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(args=[f"--proxy-server={proxy.url}"])
            # before any page is opened: a name that exists nowhere must come to the proxy, or nothing here is safe
            page = browser.new_page()
            answer = page.goto(f"http://{NOWHERE}/")
            assert answer is not None and answer.status == 403, "the browser doesn't use the test's proxy"
            assert proxy.asked == [f"http://{NOWHERE}/"], proxy.asked
            page.close()
            yield browser
            browser.close()
    finally:
        proxy.close()


def labels(page) -> list[str]:
    script = "[...document.querySelectorAll('flt-semantics')].map(e => e.getAttribute('aria-label') || '')"
    return [label for label in page.evaluate(script) if label]


def use_python_app(page, url: str) -> None:
    """A Python visit: a new locals event (marked dropped, so the app keeps it), then Nord, Dark and Español."""
    page.goto(url)
    page.wait_for_selector("flt-semantics-placeholder", state="attached", timeout=120_000)
    page.evaluate("document.querySelector('flt-semantics-placeholder').click()")  # a screen reader's switch
    page.get_by_role("button", name="New event").click(timeout=120_000)
    page.get_by_role("switch", name="Dropped").click()
    page.get_by_role("button", name="Back").click()
    page.get_by_role("tab", name="Settings").click()
    page.get_by_role("button", name="Nord").click()
    page.get_by_role("button", name="Dark").click()
    choose_spanish(page)
    page.get_by_role("tab", name="Eventos").click()
    page.wait_for_function("() => document.documentElement.innerHTML.includes('Local #1')", timeout=60_000)


def choose_spanish(page) -> None:
    """The language menu, at the top of Settings, has no accessible name, so it is clicked by its place; a click while
    the theme is still changing opens nothing, so it is made again until the menu is there."""
    spanish = page.get_by_role("button", name="Español")
    for _ in range(12):
        page.mouse.click(640, 149)
        page.wait_for_timeout(5_000)
        if spanish.count():
            return spanish.click()
    raise AssertionError("the Python app's language menu didn't open")


def until(page, script: str, what: str, *, timeout: float = 60) -> None:
    deadline = time.monotonic() + timeout
    while not page.evaluate(script):
        if time.monotonic() > deadline:
            raise AssertionError(f"{what} within {timeout}s")
        time.sleep(0.5)


def test_the_page_proxy_reaches_only_the_cdns(browser):
    context = browser.new_context(locale="en-US")
    try:
        page = context.new_page()
        # no-cors: any answer counts as reached (a CORS refusal too); only a failed connection doesn't
        reached = page.evaluate(
            "fetch('https://optcgapi.com/api/allSets/', {mode: 'no-cors'}).then(() => true, () => false)"
        )
        assert not reached, "the browser reached a third-party site that isn't a CDN of the Python site"
    finally:
        context.close()


@pytest.mark.parametrize("base", list(RUST_SITES))
def test_a_python_visitor_moves_to_the_rust_app_with_their_event_and_settings(browser, base, tmp_path):
    server = HostServer(python_site(tmp_path / "python", base), base)
    context = browser.new_context(locale="en-US")
    try:
        page = context.new_page()
        use_python_app(page, server.url)
        until(page, f"{WORKER}.then(r => r?.active?.state === 'activated')", "the Python site's worker isn't running")
        server.site = RUST_SITES[base]  # the Rust release is published
        page.reload()  # served by the Python worker, from its cache
        page.evaluate(f"{WORKER}.then(r => r.update())")  # the browser's check
        until(page, f"{WORKER}.then(r => !!r?.waiting)", "no new worker")
        # the next visit. A reload of the same tab isn't one: the Python worker is still busy loading its app, so the
        # browser keeps the Rust worker waiting for one more visit (2.6.0's too)
        page.close()
        page = context.new_page()
        page.goto(server.url)
        page.wait_for_selector("[data-testid=nav-events]", timeout=60_000)
        page.locator(".event-tile", has_text=EVENT).wait_for(timeout=20_000)
        root = page.evaluate("[document.documentElement.lang, document.documentElement.className]")
        assert root == ["es", "mode-dark"], "the Python app's language and mode"
        page.locator("[data-testid=nav-settings]").click()
        assert page.locator("[data-testid=theme-nord]").get_attribute("aria-pressed") == "true"
    finally:
        context.close()
        server.close()
