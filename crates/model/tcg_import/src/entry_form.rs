/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:00:00.000000
+ Revised: 	2026/12/25 00:04:27.565236
*/

//! The questions before an entry and the player's answers, as the entry panel shows and sends them, and what a
//! withdrawal answered. Plain data: the platform client's types are mapped to these in the app.

/// How a question is answered on the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormKind {
    /// One of the options (radio buttons).
    Single,
    /// Any number of the options (checkboxes).
    Multiple,
    /// Free text.
    Text,
    /// A number.
    Number,
}

/// One question on the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormQuestion {
    /// TCG+'s question id.
    pub id: i64,
    /// How it is answered.
    pub kind: FormKind,
    /// The question's text.
    pub title: String,
    /// The choices, for a choice question.
    pub options: Vec<String>,
    /// Whether an answer is wanted.
    pub required: bool,
}

/// The questions of an event, with the intro TCG+ shows above them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryForm {
    /// The intro text (may be empty).
    pub intro: String,
    /// The questions the panel can answer.
    pub questions: Vec<FormQuestion>,
    /// Whether some question can't be answered here: the entry is then finished on TCG+'s page.
    pub unsupported: bool,
}

/// The player's answer to one question: the id and title TCG+ sends back, and the chosen values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormAnswer {
    /// The question's id.
    pub question: i64,
    /// The question's title.
    pub title: String,
    /// The chosen values, in order.
    pub values: Vec<String>,
}

/// What a withdrawal came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WithdrawAnswer {
    /// The entry is withdrawn.
    Withdrawn,
    /// TCG+ has no route for the withdrawal from the app: it is done on TCG+'s page.
    OnSite,
    /// TCG+ turned the withdrawal down (such as after its deadline): the player is still entered.
    Declined,
}
