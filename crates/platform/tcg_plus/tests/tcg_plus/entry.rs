/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:24:32.080219
+ Revised: 	2026/12/23 04:24:32.080219
*/

//! The questionnaire read and the entry (its body, its outcomes, its refusals), against the local server. The answers
//! are hand-made with fake names; no write ever reaches TCG+ from a test.

use std::collections::HashMap;

use serde_json::json;
use timtapper_tcg_plus::{Answer, Declined, Entry, TcgPlusError};

use crate::{
    client,
    server::{Reply, body_of, ok, sent, serve},
};

const MASTER: &str = r#"{"success":{"master":{"app_version":[{"value":"2.64.1"}]}}}"#;
const APPLY: &str = "/api/user/event/apply/42";
const QUESTIONS: &str = "/api/user/event/42/before_application_questionnaire";

fn answers() -> Vec<Answer> {
    vec![
        Answer {
            question: 12,
            title: "Played before?".into(),
            values: vec!["Yes".into()],
        },
        Answer {
            question: 4,
            title: "Heard of us?".into(),
            values: vec!["Friend".into(), "Web".into()],
        },
    ]
}

#[tokio::test(flavor = "current_thread")]
async fn the_questionnaire_is_read_with_its_choices() {
    let body = json!({"success": {
    "questionnaire_summary": "Answer before you enter.",
    "items": [
        {"id": 4, "type": 2, "title": "Heard of us?", "order": 1, "required": true,
         "answer_list": ["Friend", "Web"]},
        {"id": 12, "type": 3, "title": "Played before?", "order": 2, "answer_list": null},
    ]}});
    let (base, seen) = serve(HashMap::from([(QUESTIONS, ok(&body.to_string()))])).await;
    let read = client(&base).questionnaire(42).await.expect("a questionnaire");
    assert_eq!(read.intro, "Answer before you enter.");
    assert_eq!(read.questions.len(), 2);
    assert!(read.questions[0].required);
    assert!(!read.unsupported);
    assert!(sent(&seen, "GET")[0].starts_with("GET /api/user/event/42/before_application_questionnaire"));
}

#[tokio::test(flavor = "current_thread")]
async fn an_event_with_no_questionnaire_has_no_questions() {
    let refusal = Reply {
        status: 404,
        body: r#"{"error":{"code":404}}"#.into(),
    };
    let (base, _) = serve(HashMap::from([(QUESTIONS, refusal)])).await;
    let read = client(&base)
        .questionnaire(42)
        .await
        .expect("no questionnaire, not an error");
    assert!(read.questions.is_empty());
}

#[tokio::test(flavor = "current_thread")]
async fn an_entry_sends_the_answers_the_site_way_and_reads_entered() {
    let (base, seen) = serve(HashMap::from([
        ("/masterdata", ok(MASTER)),
        (APPLY, ok(r#"{"success":{"team_status":"applied"}}"#)),
    ]))
    .await;
    let entry = client(&base).enter(42, &answers()).await.expect("an entry");
    assert_eq!(entry, Entry::Entered);
    let (line, body) = body_of(&seen, "POST", 0);
    assert_eq!(line, format!("POST {APPLY} HTTP/1.1"));
    assert_eq!(
        body,
        json!({
            "questionnaire_items": [
                {"id": "4", "answer": "Friend,Web", "title": "Heard of us?"},
                {"id": "12", "answer": "Yes", "title": "Played before?"},
            ],
            "pref_code_for_add_points": null,
            "app_version": "2.64.1",
        })
    );
    assert_eq!(sent(&seen, "POST").len(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn a_full_event_puts_the_player_on_the_waiting_list() {
    let answer = r#"{"success":{"team_status":"alternate winning"}}"#;
    let (base, _) = serve(HashMap::from([("/masterdata", ok(MASTER)), (APPLY, ok(answer))])).await;
    assert_eq!(
        client(&base).enter(42, &answers()).await.expect("an entry"),
        Entry::Waitlisted
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_entry_without_an_address_says_so() {
    let answer = r#"{"success":{"not_registered_address":true}}"#;
    let (base, _) = serve(HashMap::from([("/masterdata", ok(MASTER)), (APPLY, ok(answer))])).await;
    assert_eq!(
        client(&base).enter(42, &[]).await.expect("an entry"),
        Entry::NeedsAddress
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_refused_entry_keeps_its_codes_and_fields_and_is_sent_once() {
    let refusal = json!({"error": {"code": 400, "validations": {
        "term_of_use": ["ESUserAgree001|{\"term\":\"Terms\"}"],
        "answer_list": ["EVQuestionnaireFilledIn004"],
    }}});
    let reply = Reply {
        status: 400,
        body: refusal.to_string(),
    };
    let (base, seen) = serve(HashMap::from([("/masterdata", ok(MASTER)), (APPLY, reply)])).await;
    let error = client(&base).enter(42, &answers()).await.expect_err("a refusal");
    let TcgPlusError::Declined(Declined {
        status,
        mut codes,
        fields,
    }) = error
    else {
        panic!("a declined entry, not {error:?}");
    };
    codes.sort();
    assert_eq!(status, 400);
    assert_eq!(codes, ["ESUserAgree001", "EVQuestionnaireFilledIn004"]);
    assert_eq!(fields, ["answer_list", "term_of_use"]);
    assert_eq!(sent(&seen, "POST").len(), 1, "a refused write is never sent again");
}

#[tokio::test(flavor = "current_thread")]
async fn a_failed_write_is_never_sent_twice() {
    let reply = Reply {
        status: 500,
        body: "{}".into(),
    };
    let (base, seen) = serve(HashMap::from([("/masterdata", ok(MASTER)), (APPLY, reply)])).await;
    assert!(client(&base).enter(42, &answers()).await.is_err());
    assert_eq!(sent(&seen, "POST").len(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn a_firewall_page_on_an_entry_is_a_block_and_sent_once() {
    let reply = Reply {
        status: 403,
        body: "<html>forbidden</html>".into(),
    };
    let (base, seen) = serve(HashMap::from([("/masterdata", ok(MASTER)), (APPLY, reply)])).await;
    let error = client(&base).enter(42, &answers()).await.expect_err("a block");
    assert_eq!(error, TcgPlusError::Blocked);
    assert_eq!(sent(&seen, "POST").len(), 1);
}
