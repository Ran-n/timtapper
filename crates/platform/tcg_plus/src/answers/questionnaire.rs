/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 06:00:00.000000
+ Revised: 	2026/12/23 06:00:00.000000
*/

//! The questions TCG+ asks before an entry (`before_application_questionnaire`), read into typed questions, and the
//! answers sent back as TCG+'s site sends them. A question the app can't answer (an unknown type, follow-up
//! questions) marks the questionnaire `unsupported`: the entry is then left to TCG+'s own page.

use serde::de::Error as _;
use serde_json::Value;

/// How a question is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionKind {
    /// One of the options (radio buttons, a pulldown).
    Single,
    /// Any number of the options (checkboxes).
    Multiple,
    /// Free text (a text area).
    Text,
    /// A number.
    Number,
}

/// The kind of TCG+'s question `type` number (2 checkbox, 3 text area, 4 radio, 5 number, 6 pulldown); `None` for a
/// number the app doesn't know.
#[must_use]
pub const fn kind_of(number: i64) -> Option<QuestionKind> {
    match number {
        2 => Some(QuestionKind::Multiple),
        3 => Some(QuestionKind::Text),
        4 | 6 => Some(QuestionKind::Single),
        5 => Some(QuestionKind::Number),
        _ => None,
    }
}

/// One question TCG+ asks before entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// TCG+'s question id (the answers are sent by it).
    pub id: i64,
    /// How it is answered.
    pub kind: QuestionKind,
    /// The question's text.
    pub title: String,
    /// The choices, for a choice question (empty otherwise).
    pub options: Vec<String>,
    /// Whether TCG+ wants an answer.
    pub required: bool,
}

/// The questions of an event, in TCG+'s order, with its intro text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Questionnaire {
    /// The text TCG+ shows above the questions (may be empty).
    pub intro: String,
    /// The questions the app can answer.
    pub questions: Vec<Question>,
    /// Whether some question can't be answered in the app: the entry is then left to TCG+'s page.
    pub unsupported: bool,
}

impl Questionnaire {
    /// The questionnaire read from TCG+'s `success` part.
    pub(crate) fn from_answer(value: &Value) -> Result<Self, serde_json::Error> {
        let intro = text_of(value.get("questionnaire_summary")).trim().to_owned();
        let mut items: Vec<&Value> = match value.get("items") {
            Some(Value::Array(items)) => items.iter().collect(),
            _ => Vec::new(),
        };
        items.sort_by_key(|item| item.get("order").and_then(number).unwrap_or(0));
        let mut questionnaire = Self {
            intro,
            ..Self::default()
        };
        for item in items {
            match question(item)? {
                Some(question) => questionnaire.questions.push(question),
                None => questionnaire.unsupported = true,
            }
        }
        Ok(questionnaire)
    }
}

/// One item of the questionnaire; `None` when the app can't answer it (an unknown type, follow-up questions, or no
/// choices for a choice question).
fn question(item: &Value) -> Result<Option<Question>, serde_json::Error> {
    let id = item
        .get("id")
        .and_then(number)
        .ok_or_else(|| serde_json::Error::custom("a question without an id"))?;
    let title = text_of(item.get("title")).trim().to_owned();
    if title.is_empty() {
        return Err(serde_json::Error::custom("a question without a title"));
    }
    let Some(kind) = item.get("type").and_then(number).and_then(kind_of) else {
        return Ok(None);
    };
    if item.get("sub_questions").is_some_and(truthy) {
        return Ok(None);
    }
    let options: Vec<String> = match item.get("answer_list") {
        Some(Value::Array(list)) => list
            .iter()
            .map(|choice| text_of(Some(choice)))
            .filter(|text| !text.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    let choice = matches!(kind, QuestionKind::Single | QuestionKind::Multiple);
    if choice && options.is_empty() {
        return Ok(None);
    }
    Ok(Some(Question {
        id,
        kind,
        title,
        options,
        required: item.get("required").is_some_and(truthy),
    }))
}

/// A JSON whole number, or a number in text.
fn number(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number.as_i64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

/// A JSON value as text: a string as it is, a number or boolean as its text, anything else empty.
fn text_of(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => number.to_string(),
        Some(Value::Bool(flag)) => flag.to_string(),
        _ => String::new(),
    }
}

/// Whether a JSON value is truthy the way the site's script reads it (not null, false, zero, empty).
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(fields) => !fields.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{QuestionKind, Questionnaire, kind_of};

    #[test]
    fn each_question_type_has_its_kind() {
        assert_eq!(kind_of(2), Some(QuestionKind::Multiple));
        assert_eq!(kind_of(3), Some(QuestionKind::Text));
        assert_eq!(kind_of(4), Some(QuestionKind::Single));
        assert_eq!(kind_of(5), Some(QuestionKind::Number));
        assert_eq!(kind_of(6), Some(QuestionKind::Single));
        assert_eq!(kind_of(9), None);
    }

    #[test]
    fn questions_come_in_their_order_with_choices_and_intro() {
        let read = Questionnaire::from_answer(&json!({
            "questionnaire_summary": "  Answer before entering.  ",
            "items": [
                {"id": 12, "type": 4, "title": "Heard of us?", "order": 2, "required": true,
                 "answer_list": ["Friend", "Web"]},
                {"id": "11", "type": 3, "title": "Anything else?", "order": 1, "answer_list": null},
            ]
        }))
        .expect("a questionnaire");
        assert_eq!(read.intro, "Answer before entering.");
        assert!(!read.unsupported);
        let ids: Vec<i64> = read.questions.iter().map(|q| q.id).collect();
        assert_eq!(ids, [11, 12]);
        assert!(read.questions[1].required);
        assert_eq!(read.questions[1].options, ["Friend", "Web"]);
    }

    #[test]
    fn follow_up_questions_and_unknown_types_leave_the_entry_to_the_site() {
        let read = Questionnaire::from_answer(&json!({"items": [
            {"id": 1, "type": 3, "title": "Name a deck?", "sub_questions": [{"id": 2}]},
            {"id": 3, "type": 7, "title": "Odd?"},
            {"id": 4, "type": 3, "title": "Plain?"},
        ]}))
        .expect("a questionnaire");
        assert!(read.unsupported);
        assert_eq!(read.questions.len(), 1);
        assert_eq!(read.questions[0].id, 4);
    }

    #[test]
    fn no_items_means_no_questions() {
        let read = Questionnaire::from_answer(&json!({})).expect("a questionnaire");
        assert_eq!(read, Questionnaire::default());
    }
}
