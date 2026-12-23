/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 06:10:00.000000
+ Revised: 	2026/12/23 06:10:00.000000
*/

//! The writes on the player's own account: the questions before an entry, the entry, and a withdrawal. Each is sent
//! once, through the pacer, and never retried by the client: a failed write is returned as it is, and the caller reads
//! the entered list again before it does anything else. Calls use the same headers as every call (see `transport`).

use serde_json::{Value, json};

use crate::{
    answers::{Answer, Entry, Questionnaire, answer_items},
    client::TcgPlus,
    error::TcgPlusError,
    transport::{Auth, Call, Verb},
};

/// The reason TCG+ is sent with a withdrawal (its site's choice for a player's own withdrawal).
const CANCEL_REASON: i64 = 4;

impl TcgPlus {
    /// The questions TCG+ asks before entering `event`; none when TCG+ has no questionnaire for it (its 404).
    ///
    /// # Errors
    /// Any [`TcgPlusError`] other than a 404 that names no field.
    pub async fn questionnaire(&self, event: i64) -> Result<Questionnaire, TcgPlusError> {
        let path = format!("/api/user/event/{event}/before_application_questionnaire");
        let answer = self
            .pacer
            .turn(self.send(
                Auth::Session,
                Verb::Look,
                Call {
                    path: &path,
                    query: &[],
                },
            ))
            .await;
        match answer {
            Ok(success) => Questionnaire::from_answer(&success).map_err(|e| TcgPlusError::Unexpected(e.to_string())),
            Err(TcgPlusError::Declined(declined)) if declined.no_route() => Ok(Questionnaire::default()),
            Err(error) => Err(error),
        }
    }

    /// Enters `event` with `answers` (one per question asked). The answer is the entry's outcome.
    ///
    /// # Errors
    /// Any [`TcgPlusError`]; [`TcgPlusError::Declined`] when TCG+ turns the entry down (its codes and fields).
    pub async fn enter(&self, event: i64, answers: &[Answer]) -> Result<Entry, TcgPlusError> {
        let version = self.app_version().await?;
        let body = json!({
            "questionnaire_items": answer_items(answers),
            "pref_code_for_add_points": null,
            "app_version": version,
        });
        let success = self
            .write(Verb::Post(&body), &format!("/api/user/event/apply/{event}"), &[])
            .await?;
        Ok(Entry::of(&success))
    }

    /// Withdraws from the first of `targets` (the ids of [`crate::withdraw_targets`]) that TCG+ has a route for. A
    /// refusal that isn't "no route" stops at once.
    ///
    /// # Errors
    /// Any [`TcgPlusError`]; [`TcgPlusError::Declined`] for the last target's "no route" when none has one.
    pub async fn withdraw(&self, targets: &[i64]) -> Result<(), TcgPlusError> {
        let body = json!({"cancel_reason": CANCEL_REASON});
        let mut last = TcgPlusError::Unexpected("no id to withdraw by".into());
        for target in targets {
            match self
                .write(Verb::Delete(&body), &format!("/api/user/{target}/register"), &[])
                .await
            {
                Ok(_) => return Ok(()),
                Err(TcgPlusError::Declined(declined)) if declined.no_route() => {
                    last = TcgPlusError::Declined(declined);
                }
                Err(other) => return Err(other),
            }
        }
        Err(last)
    }

    /// The app version TCG+'s site sends with an entry, from its public master data (read on each entry).
    async fn app_version(&self) -> Result<String, TcgPlusError> {
        let success = self.get_public("/masterdata", &[]).await?;
        let version = success.pointer("/master/app_version/0/value");
        match version {
            Some(Value::String(text)) => Ok(text.clone()),
            Some(Value::Number(number)) => Ok(number.to_string()),
            _ => Err(TcgPlusError::Unexpected("TCG+ master data: no app version".into())),
        }
    }
}
