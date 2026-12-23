/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 06:40:00.000000
+ Revised: 	2026/12/23 06:40:00.000000
*/

//! What an entry or a withdrawal answered, in the app's words: TCG+'s message codes and fields are read into one
//! reason, and each reason has the app's own sentence in every language (TCG+'s own text is never shown). Pure: the
//! platform client sends the write, and the screen shows what this returns.

use timtapper_i18n::{Translate, fill};

/// Why TCG+ turned an entry down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryReason {
    /// The player is already entered in the event.
    AlreadyEntered,
    /// The player is entered in another event within two hours of this one.
    TimeClash,
    /// Entries for the event are closed.
    Closed,
    /// The event is full (and its waiting list is closed).
    Full,
    /// TCG+ asks the player to accept its new terms on its page first.
    NewTerms,
    /// The player's answers to the questions are missing or not accepted.
    AnswersMissing,
    /// TCG+ doesn't let the player's account enter events right now.
    Suspended,
    /// Any other refusal, with the HTTP status it came with.
    Other(u16),
}

/// What an entry answered, as the screen words it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryAnswer {
    /// The player is in.
    Entered,
    /// The player is on the event's waiting list.
    Waitlisted,
    /// TCG+ has no address for the player: it must be added on TCG+'s page.
    NeedsAddress,
    /// TCG+ turned the entry down.
    Declined(EntryReason),
}

/// The reason a refusal (its status, message codes and fields) means.
#[must_use]
pub fn entry_reason(status: u16, codes: &[String], fields: &[String]) -> EntryReason {
    let has = |code: &str| codes.iter().any(|known| known == code);
    if fields
        .iter()
        .any(|field| field == "term_of_use" || field == "privacy_policy")
    {
        return EntryReason::NewTerms;
    }
    if has("ESUserAgree001") || has("ESUserAgree002") {
        EntryReason::NewTerms
    } else if has("EVEventAppliedUser002") {
        EntryReason::TimeClash
    } else if ["EVEventAppliedUser001", "ECEventApply002", "ECEventApply003"]
        .iter()
        .any(|c| has(c))
    {
        EntryReason::AlreadyEntered
    } else if ["EVAppliableEvent001", "ECEventApply006", "ECEventApply019"]
        .iter()
        .any(|c| has(c))
    {
        EntryReason::Closed
    } else if has("ECEventApply011") {
        EntryReason::Full
    } else if ["EVPreQuestionnaire001", "EVQuestionnaireFilledIn004", "ECEventApply034"]
        .iter()
        .any(|c| has(c))
    {
        EntryReason::AnswersMissing
    } else if has("penaltyUserMessage") || has("ECEventApply024") {
        EntryReason::Suspended
    } else {
        EntryReason::Other(status)
    }
}

impl EntryAnswer {
    /// The sentence the screen shows for this answer, in the reader's language.
    #[must_use]
    pub fn label(self, tr: Translate<'_>) -> String {
        match self {
            Self::Entered => tr("You're in."),
            Self::Waitlisted => tr("You're on the waiting list."),
            Self::NeedsAddress => tr("TCG+ has no address for you yet. Add it on TCG+'s page, then enter again."),
            Self::Declined(reason) => reason.label(tr),
        }
    }
}

impl EntryReason {
    /// The sentence for this refusal, in the reader's language; it names the fix where there is one.
    #[must_use]
    pub fn label(self, tr: Translate<'_>) -> String {
        match self {
            Self::AlreadyEntered => tr("You're already entered in this event."),
            Self::TimeClash => tr("You're entered in another event at this time (within two hours)."),
            Self::Closed => tr("Entries for this event are closed."),
            Self::Full => tr("This event is full."),
            Self::NewTerms => tr("Accept TCG+'s new terms on the TCG+ page, then enter again."),
            Self::AnswersMissing => tr("Answer every question before you enter."),
            Self::Suspended => tr("TCG+ doesn't let your account enter events right now."),
            Self::Other(status) => fill(
                &tr("TCG+ turned the entry down (HTTP {status})."),
                &[("status", &status.to_string())],
            ),
        }
    }
}

/// The TCG+ page of an event, where a player can finish an entry or a withdrawal the app can't make.
#[must_use]
pub fn event_page(event: i64) -> String {
    format!("https://www.bandai-tcg-plus.com/event/{event}")
}

#[cfg(test)]
mod tests {
    use super::{EntryReason, entry_reason, event_page};

    fn codes(list: &[&str]) -> Vec<String> {
        list.iter().map(|code| (*code).to_owned()).collect()
    }

    #[test]
    fn refusal_codes_become_one_reason() {
        assert_eq!(
            entry_reason(400, &codes(&["EVEventAppliedUser001"]), &[]),
            EntryReason::AlreadyEntered
        );
        assert_eq!(
            entry_reason(400, &codes(&["EVEventAppliedUser002"]), &[]),
            EntryReason::TimeClash
        );
        assert_eq!(entry_reason(400, &codes(&["ECEventApply011"]), &[]), EntryReason::Full);
        assert_eq!(
            entry_reason(400, &codes(&["penaltyUserMessage"]), &[]),
            EntryReason::Suspended
        );
    }

    #[test]
    fn new_terms_are_named_by_their_field_or_code() {
        assert_eq!(
            entry_reason(400, &[], &["term_of_use".to_owned()]),
            EntryReason::NewTerms
        );
        assert_eq!(
            entry_reason(400, &codes(&["ESUserAgree002"]), &[]),
            EntryReason::NewTerms
        );
    }

    #[test]
    fn an_unknown_code_keeps_its_status_and_no_text_of_tcg_plus() {
        assert_eq!(
            entry_reason(500, &codes(&["SomethingNew"]), &[]),
            EntryReason::Other(500)
        );
    }

    #[test]
    fn an_event_page_is_the_tcg_plus_event_address() {
        assert_eq!(event_page(42), "https://www.bandai-tcg-plus.com/event/42");
    }
}
