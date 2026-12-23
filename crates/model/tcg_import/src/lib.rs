/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:01:10.567935
+ Revised: 	2026/12/23 02:35:08.880397
*/

//! Bandai TCG+ answers, as the importer reads them, mapped into timtapper's events: the event with its rounds, the
//! standings table, the event type from the series title and the games from the counts. Pure: no network and no
//! storage; the platform importer gathers the answers and writes what this crate returns.

mod duplicates;
mod games;
mod input;
mod link;
mod map;
mod reason;
mod rounds;
mod short_name;
mod standings;
mod title;

pub use duplicates::{decode_pairs, encode_pairs, is_duplicate_half, possible_duplicates};
pub use input::{Games, Outcome, Stages, TcgEvent, TcgOpponent, TcgRound, TcgRow};
pub use link::{LinkChange, link_changes, rank_candidates};
pub use map::{MapError, Mapped, map_event};
pub use reason::ImportReason;
pub use short_name::short_name;
pub use standings::standings_of;
pub use title::event_type_of;
