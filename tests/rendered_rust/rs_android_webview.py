#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/22 08:27:30.563684
Revised: 2026/12/22 09:31:20.172929

The Android WebView's developer tools, as the Android driver connects Playwright to them: the socket the app's WebView
serves on (found in /proc/net/unix), its target list through the adb forward, and the page Playwright gets from the
relay (tests/rendered_rust/rs_cdp_relay.py). Playwright learns of a browser endpoint's pages only as they are when it
connects, so the driver waits for the page to be listed before it connects."""

import json
import time
import urllib.request

from rs_targets import BOOT_TIMEOUT, DriverError


def devtools_socket(phone, package: str) -> str:
    """The socket the app's WebView serves its developer tools on, once the app runs."""
    deadline = time.monotonic() + BOOT_TIMEOUT
    while time.monotonic() < deadline:
        pid = phone.shell("pidof", package, check=False).strip()
        if pid:
            sockets = phone.shell("cat", "/proc/net/unix")
            if f"webview_devtools_remote_{pid}" in sockets:
                return f"webview_devtools_remote_{pid}"
        time.sleep(0.5)
    raise DriverError(f"{package} never opened its WebView developer tools")


def list_targets(port: int) -> list[dict]:
    """The WebView's own target list (its developer tools' `/json/list`, through the forward on `port`)."""
    listing = urllib.request.urlopen(f"http://127.0.0.1:{port}/json/list", timeout=10).read()
    return json.loads(listing)


def wait_for_page(phone, package: str, port: int) -> None:
    """Until the WebView lists its page: a page created after Playwright connects is never reported to it, and the
    connection then shows no page at all (measured: the page listed, Playwright's list empty, on cold starts)."""
    deadline = time.monotonic() + BOOT_TIMEOUT
    while not any(target.get("type") == "page" for target in list_targets(port)):
        if time.monotonic() > deadline:
            pid = phone.shell("pidof", package, check=False).strip()
            raise DriverError(
                f"the WebView lists no page (the app's process: {pid or 'none'}; the screen: {phone.top_activity()})"
            )
        time.sleep(0.5)


def connect(playwright, relay_port: int):
    """Playwright on the relay, once the WebView's endpoint answers (it opens before it serves)."""
    deadline = time.monotonic() + BOOT_TIMEOUT
    while True:
        try:
            return playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{relay_port}", timeout=20_000)
        except Exception:
            if time.monotonic() > deadline:
                raise
            time.sleep(1)


def page_of(browser, port: int):
    """The app's page as Playwright sees it; fails with the WebView's own targets when Playwright lists none."""
    deadline = time.monotonic() + BOOT_TIMEOUT
    while time.monotonic() < deadline:
        pages = [p for c in browser.contexts for p in c.pages]
        if pages:
            return pages[0]
        time.sleep(0.5)
    raise DriverError(f"the WebView shows no page to Playwright (its targets: {list_targets(port)})")
