/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:42.608327
+ Revised: 	2026/12/23 04:24:34.684866
*/

//! What TCG+ answers, as its website's script reads it (TODO 46). Each answer is read into typed values here; a field
//! TCG+ drops, renames or sends as `null` leaves a gap (an `Option`, or a default) rather than refusing the whole
//! answer, except where the field is what the answer is about.

mod answering;
mod decks;
mod entering;
mod event;
mod event_list;
mod events;
mod fields;
mod history;
mod pairing;
mod player;
mod profile;
mod questionnaire;
mod results;
mod standings;
mod token;

pub use answering::{Answer, answer_items};
pub use decks::RegisteredDeck;
pub use entering::{Entry, WAITING_LIST, withdraw_targets};
pub use event::EventDetail;
pub use event_list::{EventListPage, EventSearch, Fee, ListedEvent, Place};
pub use events::{EventPage, EventSummary, EventTab, Page};
pub use history::HistoryRound;
pub use pairing::Pairing;
pub use player::{Opponent, Player};
pub use profile::Profile;
pub use questionnaire::{Question, QuestionKind, Questionnaire, kind_of};
pub use results::{Placing, ResultPlayer};
pub use standings::{EventRules, Standing, Standings};

pub(crate) use decks::leader_card;
pub(crate) use history::History;
pub(crate) use token::token_of;
