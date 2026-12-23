/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:42.608327
+ Revised: 	2026/12/23 03:08:16.297379
*/

//! What TCG+ answers, as its website's script reads it (TODO 46). Each answer is read into typed values here; a field
//! TCG+ drops, renames or sends as `null` leaves a gap (an `Option`, or a default) rather than refusing the whole
//! answer, except where the field is what the answer is about.

mod decks;
mod event;
mod event_list;
mod events;
mod fields;
mod history;
mod pairing;
mod player;
mod profile;
mod results;
mod standings;
mod token;

pub use decks::RegisteredDeck;
pub use event::EventDetail;
pub use event_list::{EventListPage, EventSearch, Fee, ListedEvent, Place};
pub use events::{EventPage, EventSummary, EventTab, Page};
pub use history::HistoryRound;
pub use pairing::Pairing;
pub use player::{Opponent, Player};
pub use profile::Profile;
pub use results::{Placing, ResultPlayer};
pub use standings::{EventRules, Standing, Standings};

pub(crate) use decks::leader_card;
pub(crate) use history::History;
pub(crate) use token::token_of;
