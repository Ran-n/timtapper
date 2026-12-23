#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/21 21:22:20.113906
Revised: 2026/12/23 15:00:28.061787

The answers of the local fake of Bandai TCG+ (fake_tcg_plus.py): the client crate's anonymised fixtures (fake names such
as "Player A", fixed past dates), in the shapes TCG+ sends them, with the rules flags beside `event`. The routes a call
is answered from are ROUTES; a path it doesn't know is the server's problem, not this module's.
"""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "crates" / "platform" / "tcg_plus" / "tests" / "tcg_plus" / "fixtures"
# the session token the driven build's fake sign-in saves (the app's `FAKE_TOKEN`)
RULES = ("is_best_of_one", "only_swiss", "only_bracket_single", "is_battle_royale", "use_percentage")
# the three events the fake's player entered (2001) or played (1001, 1002): fixed past dates, fake titles
EVENTS = {
    1001: ("Store Tournament", "2026-12-20 10:00:00", "Store A"),
    1002: ("Regionals", "2026-12-13 14:00:00", "Store B"),
}
# far ahead: on its day the app marks it Today and imports it by itself, and after it, it is no longer entered
ENTERED = {2001: ("ONE PIECE CARD GAME Regional Madrid December 2026", "2036-12-28 09:30:00", "Store C")}
# the place every fake store is at: the one the public list's events are at too (event_list.json's `event_place_geo`)
STORE_PLACE = {"x": 0.0113, "y": 0.0581}


def fixture(name: str) -> str:
    return (FIXTURES / name).read_text(encoding="utf-8")


def fixture_json(name: str) -> dict:
    return json.loads(fixture(name))


def event_detail(event_id: int) -> dict:
    """The fixture's event with this event's title, date and store."""
    body = fixture_json("event_detail.json")
    title, start, store = {**EVENTS, **ENTERED}.get(event_id, ("Regionals", "2026-12-13 14:00:00", "Store B"))
    # the store's place is the public list's (fixture event_list.json): the Upcoming tab measures from it (item 55)
    body["success"]["event"].update(
        event_series_title=title, start_datetime=start, organizer_name=store, event_place_geo=STORE_PLACE
    )
    return body


# the field's size: the fixture's four players, then more of the same shape (the standings fold past the top ten)
FIELD = 14


def standings() -> dict:
    """The fixture's standings with the rules flags beside `event`, where the live answer keeps them, and a field of
    FIELD players (fake names and numbers) so the table folds the way a real one does."""
    body = fixture_json("standings_swiss.json")
    # TCG+ sends an empty team name for a one-player row: the player's name is under users (the live shape, 2026-12-22)
    for row in body["success"]["event"]["rankings"]:
        if len(row.get("users") or []) == 1 and row.get("display_name"):
            row["display_name"] = ""
    event = body["success"]["event"]
    body["success"].update({name: event.pop(name) for name in RULES})
    template = event["rankings"][-1]
    for rank in range(len(event["rankings"]) + 1, FIELD + 1):
        name = f"Player {rank}"
        event["rankings"].append({
            **template,
            "rank": rank,
            "display_name": "",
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


def public_list() -> dict:
    """The public search's answer: the fixture's events, and the one the player is entered in, on a fixed date."""
    body = fixture_json("event_list.json")
    listed = body["success"]["event_list"]
    for event_id, (title, _, store) in ENTERED.items():
        listed.append({
            **listed[0],
            "id": event_id,
            "event_series_title": title,
            "organizer_name": store,
            "start_datetime": "2026-12-28T09:30:00",
        })
    return body


def event_history(event_id: int, query: dict) -> dict:
    """The player's rounds of an event (the same fixture for each event)."""
    return fixture_json("history_swiss.json")


# the fake's routes: a path pattern (`\d+` is an event id) and the answer for a call to it
ROUTES = (
    ("/api/user/profile", lambda event_id, query: fixture_json("profile.json")),
    # the public search (item 55): no sign-in, the anonymised list
    ("/api/user/event/list", lambda event_id, query: public_list()),
    ("/api/user/my/event", lambda event_id, query: my_events(int(query.get("selected_tab", ["1"])[0]))),
    (r"/api/user/event/(\d+)", lambda event_id, query: event_detail(event_id)),
    (r"/api/user/event/(\d+)/history", event_history),
    (r"/api/user/event/(\d+)/standing", lambda event_id, query: standings()),
    (r"/api/user/ranking/event_result/(\d+)", lambda event_id, query: fixture_json("event_result.json")),
    (r"/api/user/event/deck/(\d+)", lambda event_id, query: fixture_json("deck_none.json")),
    # the entry (item 56): the questions before it, and the public master data its app version comes from
    (
        r"/api/user/event/(\d+)/before_application_questionnaire",
        lambda event_id, query: fixture_json("questionnaire.json"),
    ),
    ("/masterdata", lambda event_id, query: fixture_json("masterdata.json")),
)


def default_answer(path: str, query: dict) -> dict | None:
    """The answer to a call the fake knows, or None."""
    for pattern, answer in ROUTES:
        match = re.fullmatch(pattern, path)
        if match:
            return answer(int(match.group(1)) if match.groups() else 0, query)
    return None


def past_listing(total: int, query: dict) -> dict:
    """One page of `total` past events (fake titles, fixed past dates), cut by the call's `limit` and `offset` the way
    TCG+ pages them: a list longer than one page is read page by page as the person scrolls."""
    limit = int(query.get("limit", ["20"])[0])
    offset = int(query.get("offset", ["0"])[0])
    template = fixture_json("my_event_history.json")["success"]["events"][0]
    events = [
        {
            **template,
            "id": 3000 + n,
            "event_series_title": f"Past event {n + 1}",
            "start_datetime": f"2026-10-{n % 28 + 1:02d} 10:00:00",
        }
        for n in range(offset, min(total, offset + limit))
    ]
    return {"success": {"events": events, "total": total}}


def long_history(total: int):
    """The `my/event` answer for `total` past events: the history tab is paged, the other tabs answer as usual."""

    def answer(query: dict) -> dict:
        tab = int(query.get("selected_tab", ["1"])[0])
        return past_listing(total, query) if tab == 3 else my_events(tab)

    return answer
