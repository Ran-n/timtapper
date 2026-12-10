#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 23:40:57.861517
Revised: 2026/12/10 22:06:57.014109

A relay between Playwright and an Android WebView's developer tools. The WebView serves a browser endpoint but
refuses the one browser-wide call Playwright makes on connecting (`Browser.setDownloadBehavior`: "Browser context
management is not supported"); the relay answers that call itself and passes everything else through untouched.
It serves Playwright's `/json/version` too, naming itself as the browser.
"""

import asyncio
import json
import logging
import threading
import urllib.request
from http import HTTPStatus

from websockets.asyncio.client import connect
from websockets.asyncio.server import serve
from websockets.datastructures import Headers
from websockets.exceptions import ConnectionClosed
from websockets.http11 import Response

_log = logging.getLogger("tests.rendered_rust.cdp_relay")

# browser-wide calls the WebView refuses and the tests never need: answered with an empty result
ANSWERED_HERE = {"Browser.setDownloadBehavior"}


class CdpRelay:
    """Relays `127.0.0.1:<port>` to the WebView's endpoint at `127.0.0.1:<upstream_port>` until close()."""

    def __init__(self, upstream_port: int) -> None:
        self.upstream_port = upstream_port
        self.port = 0
        self._loop = asyncio.new_event_loop()
        self._ready = threading.Event()
        self._stop = None
        self._thread = threading.Thread(target=self._run, daemon=True)
        self._thread.start()
        if not self._ready.wait(10):
            raise RuntimeError("the CDP relay did not start")

    def _run(self) -> None:
        asyncio.set_event_loop(self._loop)
        self._loop.run_until_complete(self._serve())

    async def _serve(self) -> None:
        self._stop = asyncio.Event()
        async with serve(self._relay, "127.0.0.1", 0, process_request=self._http, max_size=None) as server:
            self.port = server.sockets[0].getsockname()[1]
            self._ready.set()
            await self._stop.wait()

    def _http(self, connection, request):
        """Playwright asks `/json/version` over plain HTTP first; the WebView's own answer, pointing at the relay."""
        if request.headers.get("Upgrade", "").lower() == "websocket":
            return None
        version = self._upstream_version()
        version["webSocketDebuggerUrl"] = f"ws://127.0.0.1:{self.port}/devtools/browser"
        body = json.dumps(version).encode()
        headers = Headers([("Content-Type", "application/json"), ("Content-Length", str(len(body)))])
        return Response(HTTPStatus.OK, "OK", headers, body)

    def _upstream_version(self) -> dict:
        upstream = f"http://127.0.0.1:{self.upstream_port}/json/version"
        return json.loads(urllib.request.urlopen(upstream, timeout=10).read())

    async def _relay(self, client) -> None:
        # the browser's own socket path (a WebView's is /devtools/browser, a browser's carries an id)
        path = self._upstream_version()["webSocketDebuggerUrl"].split("/devtools/", 1)[1]
        url = f"ws://127.0.0.1:{self.upstream_port}/devtools/{path}"
        async with connect(url, max_size=None) as upstream:
            tasks = [asyncio.create_task(_down(upstream, client)), asyncio.create_task(_up(client, upstream))]
            done, pending = await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)
            for task in pending:
                task.cancel()
            for task in done:
                _ended(task.exception())

    def close(self) -> None:
        self._loop.call_soon_threadsafe(self._stop.set)
        self._thread.join(10)
        self._loop.close()


async def _down(upstream, client) -> None:
    """The WebView's messages, passed to Playwright."""
    async for message in upstream:
        await client.send(message)


async def _up(client, upstream) -> None:
    """Playwright's calls, passed to the WebView, but the browser-wide ones it refuses, answered here."""
    async for message in client:
        call = json.loads(message)
        if call.get("method") not in ANSWERED_HERE:
            await upstream.send(message)
            continue
        reply = {"id": call["id"], "result": {}}
        if "sessionId" in call:
            reply["sessionId"] = call["sessionId"]
        await client.send(json.dumps(reply))


def _ended(error: BaseException | None) -> None:
    """A side of the relay ended: a closed socket is logged, any other error raised."""
    if isinstance(error, ConnectionClosed):
        # the app's process ended (Android destroyed its activity), or Playwright let go
        _log.info("a side of the relay closed: %s", error)
    elif error is not None:
        raise error
