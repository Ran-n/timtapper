/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:31:33.825325
+ Revised: 	2026/12/13 19:48:11.123680
*/

//! timtapper's languages, as the Python app's `i18n` package: every text is keyed by its English wording, so a text
//! missing from a table shows in English rather than as a raw key, and a test catches it. The labels that need logic
//! (event types, new event names, standings, brackets, card colours) give the Python app's texts.

mod labels;
mod lang;
mod locales;

pub use labels::{
    BRACKETS, UNRANKED_EVENT_TYPES, bracket_label, color_label, event_name_template, event_type_label,
    projection_label, ranks_label, simulated_top, standing_label,
};
pub use lang::{Lang, fill, pick};

/// Looks a text up in the reader's language by its English wording.
pub type Translate<'a> = &'a dyn Fn(&str) -> String;

/// Marks an English text that reaches a translation through a variable (a label in a list, a theme's name): it
/// returns `english` as it is, and the i18n test reads the literal given to it as a text the code looks up, as it
/// reads the literals given to `tr`. Without it, a text passed by name would never be checked against the tables.
#[must_use]
pub const fn to_translate(english: &'static str) -> &'static str {
    english
}
