/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:01:10.567935
+ Revised: 	2026/12/22 17:46:53.984678
*/

//! Bandai TCG+ answers, as the importer reads them, mapped into timtapper's events: the event with its rounds, the
//! standings table, the event type from the series title and the games from the counts. Pure: no network and no
//! storage; the platform importer gathers the answers and writes what this crate returns.

mod games;
mod input;
mod map;
mod reason;
mod rounds;
mod short_name;
mod standings;
mod title;

pub use input::{Games, Outcome, Stages, TcgEvent, TcgOpponent, TcgRound, TcgRow};
pub use map::{MapError, Mapped, map_event};
pub use reason::ImportReason;
pub use short_name::short_name;
pub use standings::standings_of;
pub use title::event_type_of;
