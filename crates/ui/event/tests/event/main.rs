/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.771594
+ Revised: 	2026/12/08 12:37:39.777968
*/

//! The event screen and the leader picker rendered to HTML (dioxus-ssr), ported from `tests/ui/test_event_view.py`
//! and `tests/ui/test_leader_picker.py`. Each test acts through the screen's own edits, dialog and picker, then reads
//! the database and the page; what only real taps and layout prove (a badge tap not toggling its row, rows on one
//! line, touch sizes) is in the rendered tests.

mod cuts;
mod failures;
mod harness;
mod header;
mod picker;
mod rounds;
mod standing;
