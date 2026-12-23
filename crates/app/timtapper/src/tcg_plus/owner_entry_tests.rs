/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 12:45:09.805397
+ Revised: 	2026/12/23 13:40:56.369937
*/

//! The owner's entry and withdrawal commands (item 56) against the same fake TCG+ as the owner's other tests: the
//! questions, an entry's outcomes, a refusal in words sent once, and a withdrawal by the entry's own id with its
//! no-route answer. No test touches the network, and no write leaves this machine.

use timtapper_tcg_import::{EntryAnswer, EntryReason, FormAnswer, ImportReason, WithdrawAnswer};

use super::owner::Command;
use super::owner_tests::server::{Reply, Seen, ok, serve, status};
use super::owner_tests::{TOKEN, ask, make_rig, route, runtime, sent};

const QUESTIONS: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/questionnaire.json");
const MASTER: &str = r#"{"success":{"master":{"app_version":[{"value":"2.64.1"}]}}}"#;
const NO_ROUTE: &str = r#"{"exception":[{"message":"No routes found for \"/api/user/900/register\"."}]}"#;
/// The entered list: the entry 900 is the player's own in the event 2001.
const ENTERED: &str = r#"{"success":{"events":[{"id":900,"event_id":2001,"start_datetime":"2026-12-28 09:30:00","event_series_title":"Team Event","organizer_name":"Store C"}],"total":"1"}}"#;

const EVENT: i64 = 2001;
const APPLY: &str = "/api/user/event/apply/2001";

fn answers() -> Vec<FormAnswer> {
    vec![FormAnswer {
        question: 4,
        title: "Where did you hear about the event?".into(),
        values: vec!["Friend".into()],
    }]
}

/// The entry's outcome when TCG+ answers it with `reply`, and the requests it took.
async fn entered_with(reply: Reply) -> (Result<EntryAnswer, ImportReason>, Seen) {
    let (base, seen) = serve(vec![route("/masterdata", ok(MASTER)), route(APPLY, reply)]).await;
    let mut rig = make_rig(base, TOKEN);
    let outcome = ask(&mut rig.owner, |reply| Command::Enter(EVENT, answers(), reply)).await;
    (outcome, seen)
}

#[test]
fn the_questions_reach_the_screen_and_an_event_without_any_has_an_empty_form() {
    runtime().block_on(async {
        let (base, _seen) = serve(vec![
            route("/api/user/event/2001/before_application_questionnaire", ok(QUESTIONS)),
            route(
                "/api/user/event/7/before_application_questionnaire",
                status(404, r#"{"error":{"code":404}}"#),
            ),
        ])
        .await;
        let mut rig = make_rig(base, TOKEN);
        let form = ask(&mut rig.owner, |reply| Command::Questionnaire(EVENT, reply))
            .await
            .expect("the questions");
        assert_eq!(form.questions.len(), 2);
        assert!(!form.unsupported);

        // TCG+ answers 404 for an event that asks nothing
        let form = ask(&mut rig.owner, |reply| Command::Questionnaire(7, reply))
            .await
            .expect("no questions is not an error");
        assert!(form.questions.is_empty());
    });
}

#[test]
fn each_answer_to_an_entry_reaches_the_screen_and_is_posted_once() {
    runtime().block_on(async {
        for (body, expected) in [
            (r#"{"success":{"team_status":"applied"}}"#, EntryAnswer::Entered),
            (
                r#"{"success":{"team_status":"alternate winning"}}"#,
                EntryAnswer::Waitlisted,
            ),
            (
                r#"{"success":{"not_registered_address":true}}"#,
                EntryAnswer::NeedsAddress,
            ),
        ] {
            let (outcome, seen) = entered_with(ok(body)).await;
            assert_eq!(outcome, Ok(expected), "{body}");
            assert_eq!(sent(&seen, "POST ").len(), 1, "{body}");
        }
    });
}

#[test]
fn a_refused_entry_is_an_answer_in_words_and_a_failed_one_an_error_neither_sent_again() {
    runtime().block_on(async {
        let full = r#"{"error":{"code":400,"validations":{"event":["ECEventApply011"]}}}"#;
        let (outcome, seen) = entered_with(status(400, full)).await;
        assert_eq!(outcome, Ok(EntryAnswer::Declined(EntryReason::Full)));
        assert_eq!(sent(&seen, "POST ").len(), 1);

        let (outcome, seen) = entered_with(status(500, "{}")).await;
        assert!(outcome.is_err(), "{outcome:?}");
        assert_eq!(sent(&seen, "POST ").len(), 1, "a failed write is never repeated");
    });
}

#[test]
fn a_signed_out_owner_sends_no_entry() {
    runtime().block_on(async {
        let (base, seen) = serve(vec![route("/masterdata", ok(MASTER))]).await;
        let mut rig = make_rig(base, None);
        let reason = ask(&mut rig.owner, |reply| Command::Enter(EVENT, answers(), reply))
            .await
            .expect_err("no sign-in saved");
        assert_eq!(reason, ImportReason::SignedOut);
        assert!(sent(&seen, "POST ").is_empty());
    });
}

#[test]
fn a_withdrawal_goes_by_the_entrys_own_id() {
    runtime().block_on(async {
        let (base, seen) = serve(vec![
            route("/api/user/my/event?selected_tab=1", ok(ENTERED)),
            route("/api/user/900/register", ok(r#"{"success":{}}"#)),
        ])
        .await;
        let mut rig = make_rig(base, TOKEN);
        let outcome = ask(&mut rig.owner, |reply| Command::Withdraw(EVENT, reply)).await;
        assert_eq!(outcome, Ok(WithdrawAnswer::Withdrawn));
        let deletes = sent(&seen, "DELETE ");
        assert_eq!(deletes.len(), 1, "{deletes:?}");
        assert!(deletes[0].starts_with("DELETE /api/user/900/register "), "{deletes:?}");
    });
}

#[test]
fn a_withdrawal_tcg_plus_has_no_route_for_is_finished_on_its_page() {
    runtime().block_on(async {
        let (base, seen) = serve(vec![
            route("/api/user/my/event?selected_tab=1", ok(ENTERED)),
            route("/api/user/900/register", status(404, NO_ROUTE)),
            route("/api/user/2001/register", status(404, NO_ROUTE)),
        ])
        .await;
        let mut rig = make_rig(base, TOKEN);
        let outcome = ask(&mut rig.owner, |reply| Command::Withdraw(EVENT, reply)).await;
        assert_eq!(outcome, Ok(WithdrawAnswer::OnSite));
        assert_eq!(sent(&seen, "DELETE ").len(), 2, "the entry's id, then the event's");
    });
}

#[test]
fn a_withdrawal_whose_entered_list_cannot_be_read_sends_no_write() {
    runtime().block_on(async {
        let (base, seen) = serve(vec![route("/api/user/my/event?selected_tab=1", status(500, "{}"))]).await;
        let mut rig = make_rig(base, TOKEN);
        assert!(
            ask(&mut rig.owner, |reply| Command::Withdraw(EVENT, reply))
                .await
                .is_err()
        );
        assert!(sent(&seen, "DELETE ").is_empty());
    });
}
