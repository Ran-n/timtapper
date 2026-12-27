#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 17:00:00.000000
Revised: 2026/12/27 06:08:13.160057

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
import time
from collections.abc import Callable
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlsplit

from fake_tcg_plus_answers import default_answer, event_of, fixture

# the session token the driven build's fake sign-in saves (the app's `FAKE_TOKEN`)
FAKE_SESSION = "driven-sign-in" + "-token"
# what TCG+ answers without a sign-in: the event search (item 55) and the master data (the app version an entry carries)
PUBLIC = ("/api/user/event/list", "/masterdata")


class TcgPlusFake:
    """The fake's scripted state: answers per path (overrides), 403 blocks per path, and what it saw."""

    def __init__(self) -> None:
        self.base = ""
        self.overrides: dict[str, Callable[[dict], dict] | dict] = {}
        self.blocks: dict[str, int] = {}
        self.starts: dict[int, str] = {}
        self.pairings: dict[int, dict] = {}
        self.held: set[str] = set()
        self.event_delay = 0.0
        self.asked: list[str] = []  # the event reads, noted as they arrive
        self.calls: list[str] = []
        # the writes (item 56): each POST or DELETE as (method, path, body), and the scripted answers per (method, path)
        self.writes: list[tuple[str, str, str]] = []
        self.write_answers: dict[tuple[str, str], tuple[int, str]] = {}
        self.problems: list[str] = []
        self._lock = threading.Lock()
        self._server: ThreadingHTTPServer | None = None

    def answer_with(self, path: str, body: dict | Callable[[dict], dict]) -> None:
        """The path answers `body`; a callable is given the call's query and answers with its body (paged lists)."""
        self.overrides[path] = body

    def _override(self, path: str, query: dict) -> dict | None:
        body = self.overrides.get(path)
        return body(query) if callable(body) else body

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

    def answer_events_in(self, seconds: float) -> None:
        """Each read of an event's details takes `seconds` (the app gives a call up after 20): an import that lasts."""
        self.event_delay = seconds

    def _take_its_time(self, path: str) -> None:
        if re.fullmatch(r"/api/user/event/\d+", path):
            self.asked.append(path)
            time.sleep(self.event_delay)

    def release(self, path: str) -> None:
        self.held.discard(path)

    def block(self, path: str, times: int = 1) -> None:
        """The next `times` calls to `path` get TCG+'s firewall page (a plain 403), then answers return."""
        self.blocks[path] = times

    def answer_write(self, method: str, path: str, *, status: int, body: str) -> None:
        """The next answer to `method` `path` (an entry or a withdrawal), whatever the fake would otherwise say."""
        # path "*" answers every path of that method
        self.write_answers[(method, path)] = (status, body)

    def reply(self, method: str, target: str, *, headers, body: str = "") -> tuple[int, str]:
        """The fake's answer to a call: `headers` carry the browser-style User-Agent and the session token."""
        url = urlsplit(target)
        user_agent = headers.get("User-Agent", "")
        token = headers.get("X-Authentication", "")
        with self._lock:
            self.calls.append(url.path)
            if method != "GET":
                self.writes.append((method, url.path, body))
            refused = self._refusal(url.path, user_agent, token)
            if refused:
                return refused
            if method == "GET":
                return self._answer(url.path, parse_qs(url.query))
            return self._write(method, url.path)

    def _write(self, method: str, path: str) -> tuple[int, str]:
        """An entry or a withdrawal: the scripted answer; else TCG+'s plain success for an entry, and its "no route"
        for a withdrawal id the fake has no route for (not a problem: the app then tries the event's id)."""
        scripted = self.write_answers.get((method, path)) or self.write_answers.get((method, "*"))
        if scripted:
            return scripted
        if method == "POST" and re.fullmatch(r"/api/user/event/apply/\d+", path):
            return 200, json.dumps({"success": {"team_status": "applied"}})
        if method == "DELETE" and re.fullmatch(r"/api/user/\d+/register", path):
            return 404, json.dumps({"exception": [{"message": "No routes found"}]})
        self.problems.append(f"{method} {path}: a write the fake doesn't know")
        return 404, json.dumps({"error": {"code": "not_found"}})

    def _refusal(self, path: str, user_agent: str, token: str) -> tuple[int, str] | None:
        """What TCG+ refuses before it answers: no browser User-Agent (403 page), no session (401), a scripted block."""
        if not user_agent.startswith("Mozilla/5.0"):
            self.problems.append(f"{path}: no browser User-Agent")
            return 403, fixture("forbidden.html")
        if token != FAKE_SESSION and path not in PUBLIC:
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
        body = self._override(path, query) or default_answer(path, query)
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
                self._send("GET", "")

            def do_POST(self) -> None:
                self._send("POST", self._read_body())

            def do_DELETE(self) -> None:
                self._send("DELETE", self._read_body())

            def _read_body(self) -> str:
                length = int(self.headers.get("Content-Length", "0") or 0)
                return self.rfile.read(length).decode("utf-8") if length else ""

            def _send(self, method: str, request_body: str) -> None:
                fake._take_its_time(urlsplit(self.path).path)
                status, text = fake.reply(method, self.path, headers=self.headers, body=request_body)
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
