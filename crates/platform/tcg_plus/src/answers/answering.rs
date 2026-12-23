/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 06:20:00.000000
+ Revised: 	2026/12/23 06:20:00.000000
*/

//! The answers the player gives before an entry, as TCG+'s site sends them (`questionnaire_items`): sorted by question
//! id, each with the question's id and title as text and its values joined by commas.

use serde_json::{Value, json};

/// One answer: the question's id and title, and the chosen values (one for a text or a single choice).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The question's id.
    pub question: i64,
    /// The question's title, as TCG+ sends it back.
    pub title: String,
    /// The chosen values, in order.
    pub values: Vec<String>,
}

/// The answers as the JSON array TCG+'s site sends, sorted by question id.
#[must_use]
pub fn answer_items(answers: &[Answer]) -> Value {
    let mut sorted: Vec<&Answer> = answers.iter().collect();
    sorted.sort_by_key(|answer| answer.question);
    Value::Array(
        sorted
            .into_iter()
            .map(|answer| {
                json!({
                    "id": answer.question.to_string(),
                    "answer": answer.values.join(","),
                    "title": answer.title,
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Answer, answer_items};

    #[test]
    fn answers_are_sent_sorted_by_id_as_the_site_sends_them() {
        let items = answer_items(&[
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
        ]);
        assert_eq!(
            items,
            json!([
                {"id": "4", "answer": "Friend,Web", "title": "Heard of us?"},
                {"id": "12", "answer": "Yes", "title": "Played before?"},
            ])
        );
    }
}
