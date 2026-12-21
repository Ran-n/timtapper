#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 17:00:00.000000
Revised: 2026/12/21 18:53:03.201728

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
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "crates" / "platform" / "tcg_plus" / "tests" / "tcg_plus" / "fixtures"
# the session token the driven build's fake sign-in saves (the app's `FAKE_TOKEN`)
FAKE_SESSION = "driven-sign-in" + "-token"
RULES = ("is_best_of_one", "only_swiss", "only_bracket_single", "is_battle_royale", "use_percentage")
# the three events the fake's player entered (2001) or played (1001, 1002): fixed past dates, fake titles
EVENTS = {
    1001: ("Store Tournament", "2026-12-20 10:00:00", "Store A"),
    1002: ("Regionals", "2026-12-13 14:00:00", "Store B"),
}
ENTERED = {2001: ("Team Event", "2026-12-28 09:30:00", "Store C")}


def fixture(name: str) -> str:
    return (FIXTURES / name).read_text(encoding="utf-8")


def fixture_json(name: str) -> dict:
    return json.loads(fixture(name))


def event_detail(event_id: int) -> dict:
    """The fixture's event with this event's title, date and store."""
    body = fixture_json("event_detail.json")
    title, start, store = {**EVENTS, **ENTERED}.get(event_id, ("Regionals", "2026-12-13 14:00:00", "Store B"))
    body["success"]["event"].update(event_series_title=title, start_datetime=start, organizer_name=store)
    return body


# the field's size: the fixture's four players, then more of the same shape (the standings fold past the top ten)
FIELD = 14


def standings() -> dict:
    """The fixture's standings with the rules flags beside `event`, where the live answer keeps them, and a field of
    FIELD players (fake names and numbers) so the table folds the way a real one does."""
    body = fixture_json("standings_swiss.json")
    event = body["success"]["event"]
    body["success"].update({name: event.pop(name) for name in RULES})
    template = event["rankings"][-1]
    for rank in range(len(event["rankings"]) + 1, FIELD + 1):
        name = f"Player {rank}"
        event["rankings"].append({
            **template,
            "rank": rank,
            "display_name": name,
            "users": [{"player_name": name, "membership_number": f"{rank:010d}"}],
            "is_own_team": False,
        })
    return body


def my_events(tab: int) -> dict:
    if tab == 1:
        return {
            "success": {
                "events": [
                    {
                        "id": i,
                        "start_datetime": s,
                        "timezone": "Asia/Tokyo",
                        "event_series_title": t,
                        "organizer_name": o,
                        "team_count": "4",
                        "team_status_id": 2,
                    }
                    for i, (t, s, o) in ENTERED.items()
                ],
                "total": len(ENTERED),
            }
        }
    if tab == 3:
        return fixture_json("my_event_history.json")
    return {"success": {"events": [], "total": 0}}


def event_of(path: str) -> int | None:
    """The event id of an event's details path (`/api/user/event/<id>`), else None."""
    match = re.fullmatch(r"/api/user/event/(\d+)", path)
    return int(match.group(1)) if match else None


def event_history(event_id: int, query: dict) -> dict:
    """The player's rounds of an event (the same fixture for each event)."""
    return fixture_json("history_swiss.json")


# the fake's routes: a path pattern (`\d+` is an event id) and the answer for a call to it
ROUTES = (
    ("/api/user/profile", lambda event_id, query: fixture_json("profile.json")),
    ("/api/user/my/event", lambda event_id, query: my_events(int(query.get("selected_tab", ["1"])[0]))),
    (r"/api/user/event/(\d+)", lambda event_id, query: event_detail(event_id)),
    (r"/api/user/event/(\d+)/history", event_history),
    (r"/api/user/event/(\d+)/standing", lambda event_id, query: standings()),
    (r"/api/user/ranking/event_result/(\d+)", lambda event_id, query: fixture_json("event_result.json")),
    (r"/api/user/event/deck/(\d+)", lambda event_id, query: fixture_json("deck_none.json")),
)


def default_answer(path: str, query: dict) -> dict | None:
    """The answer to a call the fake knows, or None."""
    for pattern, answer in ROUTES:
        match = re.fullmatch(pattern, path)
        if match:
            return answer(int(match.group(1)) if match.groups() else 0, query)
    return None


class TcgPlusFake:
    """The fake's scripted state: answers per path (overrides), 403 blocks per path, and what it saw."""

    def __init__(self) -> None:
        self.base = ""
        self.overrides: dict[str, dict] = {}
        self.blocks: dict[str, int] = {}
        self.starts: dict[int, str] = {}
        self.calls: list[str] = []
        self.problems: list[str] = []
        self._lock = threading.Lock()
        self._server: ThreadingHTTPServer | None = None

    def answer_with(self, path: str, body: dict) -> None:
        self.overrides[path] = body

    def start_on(self, event_id: int, start: str) -> None:
        """The event `event_id` starts at `start` (`YYYY-MM-DD HH:MM:SS`), whatever its fixture says."""
        self.starts[event_id] = start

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
        if token != FAKE_SESSION:
            return 401, json.dumps({"error": {"code": "unauthorized"}})
        if self.blocks.get(path, 0) > 0:
            self.blocks[path] -= 1
            return 403, fixture("forbidden.html")
        return None

    def _answer(self, path: str, query: dict) -> tuple[int, str]:
        if re.fullmatch(r"/api/user/pairing/\d+", path):
            # a player not in the event: TCG+ answers its match_not_found (the live check's "not played")
            return 400, fixture("match_not_found.json")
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
