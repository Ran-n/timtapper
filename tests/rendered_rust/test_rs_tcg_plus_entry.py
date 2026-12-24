#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 08:00:00.000000
Revised: 2026/12/25 00:04:32.369113

Entering and withdrawing (item 56), rendered against the local fake of TCG+ (fake_tcg_plus.py), never the real site: the
questions open under an Upcoming row, the answers are sent once and TCG+'s answer shows in words, and a withdrawal asks
first and then says it is done (or opens TCG+'s page when the fake has no route). Every write lands on the fake; the
fake's log of writes is what the tests check.
"""

import json

import pytest
from playwright.sync_api import expect
from tcg_plus_support import PLAYED, check, import_row, open_list, sign_in

pytestmark = pytest.mark.snapshot


def open_upcoming(tcg, mode="dark"):
    tcg.show("/settings", mode=mode)
    sign_in(tcg)
    open_list(tcg)
    import_row(tcg, PLAYED)
    tcg.page.locator("[data-testid=tcg-plus-tab-upcoming]").click()


def sent_writes(fake, method):
    return [(path, body) for sent, path, body in fake.writes if sent == method]


@pytest.mark.parametrize(("mode", "label"), [("dark", "dark"), ("light", "light")])
def test_enter_answers_the_questions_and_says_youre_in(tcg, fake, tmp_path, mode, label):
    open_upcoming(tcg, mode)
    tcg.page.locator("[data-testid=tcg-plus-enter-open]").first.click()
    expect(tcg.page.locator("[data-testid=tcg-plus-entry-question]").first).to_be_visible()
    tcg.page.get_by_label("Friend", exact=True).check()
    answer = tcg.page.locator("[data-testid=tcg-plus-entry-text]")
    answer.fill("Fake answer")
    tcg.leave_field(answer)
    check(tcg, f"tcg-plus-entry-questions-{label}", tmp_path)
    # two clicks at once, before the button can be drawn disabled: one entry
    tcg.page.locator("[data-testid=tcg-plus-enter]").evaluate("button => { button.click(); button.click(); }")
    expect(tcg.page.locator("[data-testid=tcg-plus-entry-result]")).to_have_text("You're in.")
    ((path, body),) = sent_writes(fake, "POST")
    assert path.startswith("/api/user/event/apply/"), path
    items = json.loads(body)["questionnaire_items"]
    assert [item["answer"] for item in items] == ["Friend", "Fake answer"], items


def test_a_full_event_says_the_waiting_list(tcg, fake, tmp_path):
    fake.answer_write("POST", "*", status=200, body=json.dumps({"success": {"team_status": "alternate winning"}}))
    open_upcoming(tcg)
    tcg.page.locator("[data-testid=tcg-plus-enter-open]").first.click()
    expect(tcg.page.locator("[data-testid=tcg-plus-entry-question]").first).to_be_visible()
    tcg.page.locator("[data-testid=tcg-plus-enter]").click()
    result = tcg.page.locator("[data-testid=tcg-plus-entry-result]")
    expect(result).to_have_text("You're on the waiting list.")
    assert len(sent_writes(fake, "POST")) == 1


def test_withdraw_asks_first_and_then_says_withdrawn(tcg, fake, tmp_path):
    fake.answer_write("DELETE", "*", status=200, body=json.dumps({"success": {}}))
    open_upcoming(tcg)
    tcg.page.locator("[data-testid=tcg-plus-withdraw]").first.click()
    expect(tcg.page.locator("[data-testid=tcg-plus-withdraw-confirm]")).to_be_visible()
    check(tcg, "tcg-plus-withdraw-confirm", tmp_path)
    assert sent_writes(fake, "DELETE") == [], "nothing is withdrawn before the confirm"
    # two clicks at once: one withdrawal
    tcg.page.locator("[data-testid=tcg-plus-withdraw-yes]").evaluate("button => { button.click(); button.click(); }")
    result = tcg.page.locator("[data-testid=tcg-plus-withdraw-result]")
    expect(result).to_have_text("You're withdrawn.")
    assert len(sent_writes(fake, "DELETE")) == 1
    assert json.loads(sent_writes(fake, "DELETE")[0][1]) == {"cancel_reason": 4}


def test_a_withdrawal_with_no_route_opens_the_tcg_plus_page(tcg, fake, tmp_path):
    open_upcoming(tcg)
    tcg.page.locator("[data-testid=tcg-plus-withdraw]").first.click()
    tcg.page.locator("[data-testid=tcg-plus-withdraw-yes]").click()
    result = tcg.page.locator("[data-testid=tcg-plus-withdraw-result]")
    expect(result).to_contain_text("TCG+ has no way to withdraw you from here")
    expect(result.locator("a")).to_have_attribute("href", "https://www.bandai-tcg-plus.com/event/" + "2001")
    assert all(path.endswith("/register") for _, path, _ in fake.writes)


def test_an_entry_with_no_readable_answer_is_not_sent_again_until_the_list_says_it_is_open(tcg, fake):
    fake.answer_write("POST", "*", status=200, body="{}")
    open_upcoming(tcg)
    tcg.page.locator("[data-testid=tcg-plus-enter-open]").first.click()
    expect(tcg.page.locator("[data-testid=tcg-plus-entry-question]").first).to_be_visible()
    tcg.page.locator("[data-testid=tcg-plus-enter]").click()
    expect(tcg.page.locator("[data-testid=tcg-plus-unclear]")).to_contain_text("Check the list")
    # read again, the event is still open: the person may send it again, and only then does it go
    expect(tcg.page.locator("[data-testid=tcg-plus-enter]")).to_be_enabled()
    assert len(sent_writes(fake, "POST")) == 1


def test_the_advice_stays_when_the_list_cannot_be_read_again_either(tcg, fake):
    fake.answer_write("POST", "*", status=200, body="{}")
    open_upcoming(tcg)
    tcg.page.locator("[data-testid=tcg-plus-enter-open]").first.click()
    expect(tcg.page.locator("[data-testid=tcg-plus-entry-question]").first).to_be_visible()
    fake.hold("/api/user/event/list")
    tcg.page.locator("[data-testid=tcg-plus-enter]").click()
    expect(tcg.page.locator("[data-testid=tcg-plus-upcoming-error]")).to_be_visible()
    expect(tcg.page.locator("[data-testid=tcg-plus-unclear]")).to_contain_text("Check the list")
    expect(tcg.page.locator("[data-testid=tcg-plus-enter]")).to_be_disabled()
    fake.release("/api/user/event/list")
    tcg.page.locator("[data-testid=tcg-plus-upcoming-again]").click()
    expect(tcg.page.locator("[data-testid=tcg-plus-upcoming-error]")).to_have_count(0)
    expect(tcg.page.locator("[data-testid=tcg-plus-enter]")).to_be_enabled()
