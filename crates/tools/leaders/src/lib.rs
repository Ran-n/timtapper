/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:23.333424
+ Revised: 	2026/12/05 21:44:43.487088
*/

//! The leader catalogue builder: refreshes `assets/data/leaders.json` and the bundled portraits before a release, so
//! fresh installs start current. Installed apps pick up new sets on their own. It fetches only through a
//! `socks5h://` proxy ([`proxy`]).

pub mod build;
pub mod overlay;
pub mod placements;
pub mod proxy;
