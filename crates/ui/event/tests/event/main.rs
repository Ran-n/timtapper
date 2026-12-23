/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.771594
+ Revised: 	2026/12/23 00:59:26.207898
*/

//! The event screen and the leader picker rendered to HTML (dioxus-ssr), ported from the Python app's (1.5.0)
//! `tests/ui/test_event_view.py` and the Python app's (1.5.0) `tests/ui/test_leader_picker.py`. Each test acts through
//! the screen's own edits, dialog and picker, then reads the database and the page; what only real taps and layout
//! prove (a badge tap not toggling its row, rows on one line, touch sizes) is in the rendered tests.

mod cuts;
mod failures;
mod finished;
mod harness;
mod header;
mod opponent_head;
mod opponent_name;
mod picker;
mod rounds;
mod set_list;
mod standing;
mod tcg;
