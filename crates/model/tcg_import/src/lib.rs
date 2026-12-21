/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:01:10.567935
+ Revised: 	2026/12/21 15:24:53.373347
*/

//! Bandai TCG+ answers, as the importer reads them, mapped into timtapper's events: the event with its rounds, the
//! standings table, the event type from the series title and the games from the counts. Pure: no network and no
//! storage; the platform importer gathers the answers and writes what this crate returns.

mod games;
mod input;
mod map;
mod reason;
mod rounds;
mod standings;
mod title;

pub use input::{Games, Outcome, Stages, TcgEvent, TcgOpponent, TcgRound, TcgRow};
pub use map::{MapError, Mapped, map_event};
pub use reason::ImportReason;
pub use standings::standings_of;
pub use title::event_type_of;
