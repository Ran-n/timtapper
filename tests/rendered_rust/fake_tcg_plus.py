#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 17:00:00.000000
Revised: 2026/12/23 03:08:17.556525

A local fake of Bandai TCG+'s player API for the driven builds' rendered tests. It serves anonymised answers (the client
crate's fixtures: fake names such as "Player A", fake member numbers, fixed past dates), in the shapes TCG+ sends them,
with the rules flags beside `event` as the live standings answer does. It checks what TCG+ checks: every call carries a
browser-style User-Agent (`Mozilla/5.0 …`, else a plain 403 page) and the session token (else 401). Scripted blocks
answer the firewall's 403 page; `problems` lists every call that a real TCG+ would have refused or that asked for a path
the fake doesn't know. It never listens on anything but 127.0.0.1, and nothing in the app's driven build reaches TCG+.

Usage in a test: `with fake_tcg_plus() as tcg:` gives `tcg.base` (`http://127.0.0.1:<port>`) for `tcg_plus_driven.txt`.
"""

import json
import re
import threading
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlsplit

from fake_tcg_plus_answers import default_answer, event_of, fixture

# the session token the driven build's fake sign-in saves (the app's `FAKE_TOKEN`)
FAKE_SESSION = "driven-sign-in" + "-token"
# the public event search, which TCG+ answers without a sign-in (item 55)
PUBLIC_SEARCH = "/api/user/event/list"


class TcgPlusFake:
    """The fake's scripted state: answers per path (overrides), 403 blocks per path, and what it saw."""

    def __init__(self) -> None:
        self.base = ""
        self.overrides: dict[str, dict] = {}
        self.blocks: dict[str, int] = {}
        self.starts: dict[int, str] = {}
        self.pairings: dict[int, dict] = {}
        self.held: set[str] = set()
        self.calls: list[str] = []
        self.problems: list[str] = []
        self._lock = threading.Lock()
        self._server: ThreadingHTTPServer | None = None

    def answer_with(self, path: str, body: dict) -> None:
        self.overrides[path] = body

    def start_on(self, event_id: int, start: str) -> None:
        """The event `event_id` starts at `start` (`YYYY-MM-DD HH:MM:SS`), whatever its fixture says."""
        self.starts[event_id] = start

    def set_pairing(self, event_id: int, round_no: int, *, opponent: str, table: int) -> None:
        """The round being played for `event_id` (the live pairing): `round_no`, its table and the opponent's name."""
        self.pairings[event_id] = {
            "success": {
                "match": {"round_no": round_no, "table_no": str(table), "has_result": False},
                "opponent_name": opponent,
                "your_win_count": 0,
                "opponent_win_count": 0,
            }
        }

    def hold(self, path: str) -> None:
        """The path answers TCG+'s "not played" refusal until `release`: a running event has no final results yet."""
        self.held.add(path)

    def release(self, path: str) -> None:
        self.held.discard(path)

    def block(self, path: str, times: int = 1) -> None:
        """The next `times` calls to `path` get TCG+'s firewall page (a plain 403), then answers return."""
        self.blocks[path] = times

    def reply(self, target: str, user_agent: str, token: str) -> tuple[int, str]:
        url = urlsplit(target)
        with self._lock:
            self.calls.append(url.path)
            refused = self._refusal(url.path, user_agent, token)
            return refused or self._answer(url.path, parse_qs(url.query))

    def _refusal(self, path: str, user_agent: str, token: str) -> tuple[int, str] | None:
        """What TCG+ refuses before it answers: no browser User-Agent (403 page), no session (401), a scripted block."""
        if not user_agent.startswith("Mozilla/5.0"):
            self.problems.append(f"{path}: no browser User-Agent")
            return 403, fixture("forbidden.html")
        if token != FAKE_SESSION and path != PUBLIC_SEARCH:
            return 401, json.dumps({"error": {"code": "unauthorized"}})
        if self.blocks.get(path, 0) > 0:
            self.blocks[path] -= 1
            return 403, fixture("forbidden.html")
        return None

    def _answer(self, path: str, query: dict) -> tuple[int, str]:
        if path in self.held:
            # a path held back (a running event's final results): TCG+'s "not played" answer
            return 400, fixture("match_not_found.json")
        pairing = re.fullmatch(r"/api/user/pairing/(\d+)", path)
        if pairing:
            # no round being played (or none set for this event): the same "not played" answer a finished event gives
            live = self.pairings.get(int(pairing.group(1)))
            return (200, json.dumps(live, ensure_ascii=False)) if live else (400, fixture("match_not_found.json"))
        body = self.overrides.get(path) or default_answer(path, query)
        if body is None:
            self.problems.append(f"{path}: a path the fake doesn't know")
            return 404, json.dumps({"error": {"code": "not_found"}})
        event_id = event_of(path)
        if event_id in self.starts:
            body["success"]["event"]["start_datetime"] = self.starts[event_id]
        for played in body["success"].get("events", []):  # the player's history lists the same events, dated alike
            if played["id"] in self.starts:
                played["start_datetime"] = self.starts[played["id"]]
        return 200, json.dumps(body, ensure_ascii=False)

    def start(self) -> str:
        fake = self

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self) -> None:
                status, text = fake.reply(
                    self.path, self.headers.get("User-Agent", ""), self.headers.get("X-Authentication", "")
                )
                body = text.encode("utf-8")
                kind = "text/html" if text.startswith("<") else "application/json"
                self.send_response(status)
                self.send_header("Content-Type", kind)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args) -> None:  # the tests' log is the app's, not this server's
                pass

        self._server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.base = f"http://127.0.0.1:{self._server.server_address[1]}"
        threading.Thread(target=self._server.serve_forever, daemon=True).start()
        return self.base

    def stop(self) -> None:
        if self._server is not None:
            self._server.shutdown()
            self._server.server_close()
            self._server = None


@contextmanager
def fake_tcg_plus():
    """A fake running for the `with` block; stopped on the way out, even after a failure."""
    fake = TcgPlusFake()
    fake.start()
    try:
        yield fake
    finally:
        fake.stop()
