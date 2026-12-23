/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:10:00.000000
+ Revised: 	2026/12/23 07:10:00.000000
*/

//! The platform's entry types mapped to the model's (the panel's questions, the answers sent back, the outcome). Pure:
//! the owner sends and reads; this only translates.

use timtapper_tcg_import::{EntryAnswer, EntryForm, EntryReason, FormAnswer, FormKind, FormQuestion, entry_reason};
use timtapper_tcg_plus::{Answer, Declined, Entry, Question, QuestionKind, Questionnaire};

/// The questionnaire as the panel shows it.
#[must_use]
pub fn form_of(questionnaire: Questionnaire) -> EntryForm {
    EntryForm {
        intro: questionnaire.intro,
        questions: questionnaire.questions.into_iter().map(question_of).collect(),
        unsupported: questionnaire.unsupported,
    }
}

fn question_of(question: Question) -> FormQuestion {
    FormQuestion {
        id: question.id,
        kind: kind_of(question.kind),
        title: question.title,
        options: question.options,
        required: question.required,
    }
}

const fn kind_of(kind: QuestionKind) -> FormKind {
    match kind {
        QuestionKind::Single => FormKind::Single,
        QuestionKind::Multiple => FormKind::Multiple,
        QuestionKind::Text => FormKind::Text,
        QuestionKind::Number => FormKind::Number,
    }
}

/// The panel's answer as the platform sends it.
#[must_use]
pub fn answer_of(answer: &FormAnswer) -> Answer {
    Answer {
        question: answer.question,
        title: answer.title.clone(),
        values: answer.values.clone(),
    }
}

/// The entry's outcome as the screen words it.
#[must_use]
pub const fn outcome_of(entry: Entry) -> EntryAnswer {
    match entry {
        Entry::Entered => EntryAnswer::Entered,
        Entry::Waitlisted => EntryAnswer::Waitlisted,
        Entry::NeedsAddress => EntryAnswer::NeedsAddress,
    }
}

/// Why TCG+ turned the entry down, in the model's words.
#[must_use]
pub fn refusal_of(declined: &Declined) -> EntryReason {
    entry_reason(declined.status, &declined.codes, &declined.fields)
}

#[cfg(test)]
mod tests {
    use super::{answer_of, outcome_of, refusal_of};
    use timtapper_tcg_import::{EntryAnswer, EntryReason, FormAnswer};
    use timtapper_tcg_plus::{Declined, Entry};

    #[test]
    fn an_answer_goes_back_as_the_platform_takes_it() {
        let form = FormAnswer {
            question: 4,
            title: "Heard of us?".into(),
            values: vec!["Friend".into(), "Web".into()],
        };
        let sent = answer_of(&form);
        assert_eq!((sent.question, sent.title.as_str()), (4, "Heard of us?"));
        assert_eq!(sent.values, ["Friend", "Web"]);
    }

    #[test]
    fn every_entry_outcome_has_its_screen_outcome() {
        assert_eq!(outcome_of(Entry::Entered), EntryAnswer::Entered);
        assert_eq!(outcome_of(Entry::Waitlisted), EntryAnswer::Waitlisted);
        assert_eq!(outcome_of(Entry::NeedsAddress), EntryAnswer::NeedsAddress);
    }

    #[test]
    fn a_refusal_reads_its_codes_into_a_reason() {
        let declined = Declined {
            status: 400,
            codes: vec!["ECEventApply011".into()],
            fields: Vec::new(),
        };
        assert_eq!(refusal_of(&declined), EntryReason::Full);
    }
}
