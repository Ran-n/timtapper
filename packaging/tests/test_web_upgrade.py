#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/10 21:25:38.669288
Revised: 2026/12/20 17:15:21.325774

A visitor of the Python web app (1.5.0, its release zip) meets the Rust release, in headless Edge: the Python site
makes an event and is set to Nord, Dark and Español through its own screens; then the Rust site is published in its
place, the browser's update check installs the Rust worker, and the next visit opens the Rust app with that event
listed and in those settings. Both layouts the hosts serve: under /timtapper/ (GitLab, Codeberg; target/web-site) and
at the domain root (GitHub; the Python site rebased as its publish step did, target/web-site-root).

The Python site loads Pyodide from cdn.jsdelivr.net and CanvasKit and its fonts from gstatic.com; the browser reaches
those through Tor (socks5 on 127.0.0.1:9050, which must be running) and nothing else: a proxy script sends every other
host to a closed port, so the apps' leader checks never leave the machine. It drives the Python site through
Flutter's accessibility tree, switched on as a screen reader would.

Marker `rust_web` (never in a default run). Needs both Rust sites (`python packaging/web/build.py --unsigned` and
`... --root`) and the Python 1.5.0 web zip (TIMTAPPER_PYTHON_WEB, default the main checkout's
dist/timtapper-1.5.0-web.zip).
"""

import base64
import os
import socket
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
EVENT = "Local #1"  # the Python app's name for a first locals event
PAC = (
    "function FindProxyForURL(url, host) {\n"
    '  if (host == "127.0.0.1") return "DIRECT";\n'
    f"  if ({' || '.join(f'host == {cdn!r}' for cdn in CDNS)}) return 'SOCKS5 {TOR[0]}:{TOR[1]}';\n"
    '  return "PROXY 127.0.0.1:9";\n'
    "}\n"
)

pytestmark = pytest.mark.rust_web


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

    pac = "data:application/x-ns-proxy-autoconfig;base64," + base64.b64encode(PAC.encode()).decode()
    with sync_playwright() as pw:
        edge = pw.chromium.launch(channel="msedge", args=[f"--proxy-pac-url={pac}"])
        yield edge
        edge.close()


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
    page.mouse.click(640, 149)  # the language menu (it has no accessible name) at the top of Settings
    page.get_by_role("button", name="Español").click()
    page.get_by_role("tab", name="Eventos").click()
    page.wait_for_function("() => document.documentElement.innerHTML.includes('Local #1')", timeout=60_000)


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
        server.site = RUST_SITES[base]  # the Rust release is published
        page.reload()  # served by the Python worker, from its cache
        page.evaluate("navigator.serviceWorker.getRegistration().then(r => r.update())")  # the browser's check
        until(page, "navigator.serviceWorker.getRegistration().then(r => !!(r && r.waiting))", "no new worker")
        page.reload()  # the next visit: the Rust worker takes over and the page reloads once from it
        page.wait_for_selector("[data-testid=nav-events]", timeout=60_000)
        page.locator(".event-tile", has_text=EVENT).wait_for(timeout=20_000)
        root = page.evaluate("[document.documentElement.lang, document.documentElement.className]")
        assert root == ["es", "mode-dark"], "the Python app's language and mode"
        page.locator("[data-testid=nav-settings]").click()
        assert page.locator("[data-testid=theme-nord]").get_attribute("aria-pressed") == "true"
    finally:
        context.close()
        server.close()
