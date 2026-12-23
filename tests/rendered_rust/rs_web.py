#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.778359
Revised: 2026/12/23 15:00:28.386444

The driven web build, served from this machine under /timtapper (as the published site), in headless Edge.
"""

import functools
import http.server
import os
import threading

from rs_targets import CLIENT_HEIGHT, DX_OUT, LOCAL_ONLY, DriverError, Target, client_width

PUBLIC = DX_OUT / "web" / "public"
BASE = "/timtapper"


class Handler(http.server.SimpleHTTPRequestHandler):
    """The build's files; any other path gets index.html, as the published site's 404 page does."""

    def translate_path(self, path):
        path = path.split("?", 1)[0]
        if path.startswith(BASE):
            path = path[len(BASE) :] or "/"
        full = super().translate_path(path)
        if not os.path.isfile(full):
            return super().translate_path("/index.html")
        return full

    def log_message(self, *args):
        pass


class Server(http.server.ThreadingHTTPServer):
    """The page asks for all its files at once: socketserver's queue of 5 dropped one on a busy machine (a stylesheet,
    so every later screen was drawn without it)."""

    request_queue_size = 128


class WebTarget(Target):
    name = "web"

    def __init__(self, playwright) -> None:
        if not (PUBLIC / "index.html").exists():
            raise DriverError(f"{PUBLIC} is missing: run python tests/rendered_rust/build_driven.py web")
        handler = functools.partial(Handler, directory=str(PUBLIC))
        self.server = Server(("127.0.0.1", 0), handler)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.console: list[str] = []
        # the driven build's own logs (what it asked, and where) reach the browser's console
        self.browser = playwright.chromium.launch(channel="msedge", args=[LOCAL_ONLY])
        try:
            context = self.browser.new_context(
                viewport={"width": client_width(0), "height": CLIENT_HEIGHT}, locale="en-GB", color_scheme="light"
            )
            self.page = context.new_page()
            self.page.on("console", lambda message: self.console.append(message.text))
            self.page.goto(f"http://127.0.0.1:{self.server.server_address[1]}{BASE}/")
            self.wait_ready()
        except Exception:
            self.quit()
            raise

    def restart(self) -> None:
        """The page loaded again: the browser keeps its database and settings, as a person's does."""
        self.page.reload()
        self.wait_ready()

    def log_text(self) -> str:
        return "\n".join(self.console)

    def quit(self) -> None:
        self.browser.close()
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(5)
