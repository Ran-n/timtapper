/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.833804
+ Revised: 	2026/12/15 15:01:53.528984
*/

//! The event screen (the Python app's (1.5.0) `ui/event_view.py`): everything edited in place. The header holds the
//! name, type, date, standing, set, your leader and notes; each round is an expandable tile (Swiss, top cut or a bye, a
//! best of 1 or 3 whose games note who chose the turn order, the turn order and the result). Rounds start collapsed,
//! the row's badges cycle their values with a tap, and a change that would drop noted games asks first. Leaders are
//! chosen in the shared leader picker.

mod badges;
mod cycles;
mod edits;
mod header;
mod notes;
mod open_rounds;
mod page;
mod round_editors;
mod round_tile;
mod share;

pub use badges::{RESULT_CYCLE, TRISTATE_CYCLE};
pub use cycles::{next_in, next_kind};
pub use edits::Edits;
pub use page::{EVENT_CSS, EventPage};
pub use share::slug;
