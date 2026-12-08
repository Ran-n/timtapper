/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:22.335326
+ Revised: 	2026/12/08 12:37:39.723337
*/

//! The Events tab (`ui/events_view.py`, `ui/filters.py`): every event newest first behind a search field and the
//! leader, type and set filters, one tile each, and the button that starts a new event. Sharing a card lives with
//! the event screen; this crate only lists and creates.

mod list;
mod new_event;
mod tab;
mod tile;

pub use list::EventList;
pub use new_event::create_new_event;
pub use tab::{EVENTS_CSS, EventsTab, make_new_event};
pub use tile::EventTile;
