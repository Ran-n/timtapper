/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:12:00.000000
+ Revised: 	2026/12/25 00:04:26.509934
*/

//! The owner's entry work (item 56): the questions before an entry, the entry, and the withdrawal. Each write is sent
//! once through the importer and never repeated here; a refusal by TCG+ is an answer in words, and any other failure
//! goes to the screen as its reason. The entered events are read again when the Upcoming tab
//! reloads.

use timtapper_tcg_import::{EntryAnswer, EntryForm, FormAnswer, ImportReason, WithdrawAnswer};
use timtapper_tcg_importer::ImportError;
use timtapper_tcg_plus::TcgPlusError;

use super::entry_map::{answer_of, form_of, outcome_of, refusal_of};
use super::owner::{Owner, Reply, answer};

impl Owner {
    /// Serves the questions of an event.
    pub(super) async fn answer_questionnaire(&mut self, event: i64, reply: Reply<EntryForm>) {
        let result = self.questionnaire(event).await;
        answer(reply, self.settle(result));
    }

    /// Serves an entry with the player's answers.
    pub(super) async fn answer_enter(&mut self, event: i64, answers: Vec<FormAnswer>, reply: Reply<EntryAnswer>) {
        self.entered_stale = true;
        let result = self.enter(event, &answers).await;
        answer(reply, self.settle_write(result));
    }

    /// Serves a withdrawal.
    pub(super) async fn answer_withdraw(&mut self, event: i64, reply: Reply<WithdrawAnswer>) {
        self.entered_stale = true;
        let result = self.withdraw(event).await;
        answer(reply, self.settle_write(result));
    }

    /// Reads a write's answer. A write is never renewed and sent again, so one refused for an expired sign-in doesn't
    /// say the sign-in is lost: the next read renews it, or sets the flag that stops the live checks.
    fn settle_write<T>(&self, result: Result<T, ImportError>) -> Result<T, ImportReason> {
        match result {
            Err(error) if error.reason() == ImportReason::SignedOut => Err(ImportReason::SignedOut),
            other => self.settle(other),
        }
    }

    async fn questionnaire(&mut self, event: i64) -> Result<EntryForm, ImportError> {
        let questionnaire = self.importer()?.questionnaire(event).await?;
        Ok(form_of(questionnaire))
    }

    async fn enter(&mut self, event: i64, answers: &[FormAnswer]) -> Result<EntryAnswer, ImportError> {
        let sent: Vec<_> = answers.iter().map(answer_of).collect();
        match self.importer()?.enter(event, &sent).await {
            Ok(entry) => {
                tracing::info!(event, ?entry, "TCG+ entry answered");
                Ok(outcome_of(entry))
            }
            // a server error with a body doesn't say whether the entry was taken; a refusal does
            Err(ImportError::Tcg(TcgPlusError::Declined(declined))) if declined.status < 500 => {
                tracing::info!(event, status = declined.status, "TCG+ turned the entry down");
                Ok(EntryAnswer::Declined(refusal_of(&declined)))
            }
            Err(error) => Err(error),
        }
    }

    async fn withdraw(&mut self, event: i64) -> Result<WithdrawAnswer, ImportError> {
        match self.importer()?.withdraw(event).await {
            Ok(()) => {
                tracing::info!(event, "TCG+ entry withdrawn");
                Ok(WithdrawAnswer::Withdrawn)
            }
            Err(ImportError::Tcg(TcgPlusError::Declined(declined))) if declined.no_route() => {
                tracing::info!(event, "TCG+ has no withdrawal route here: done on its page");
                Ok(WithdrawAnswer::OnSite)
            }
            // a server error with a body says nothing about the entry; a refusal does
            Err(ImportError::Tcg(TcgPlusError::Declined(declined))) if declined.status < 500 => {
                tracing::info!(event, status = declined.status, "TCG+ turned the withdrawal down");
                Ok(WithdrawAnswer::Declined)
            }
            Err(error) => Err(error),
        }
    }
}
