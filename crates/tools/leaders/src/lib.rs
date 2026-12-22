/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:23.333424
+ Revised: 	2026/12/22 20:00:23.271197
*/

//! The leader catalogue builder: refreshes `assets/data/leaders.json` and the bundled portraits before a release, so
//! fresh installs start current. Installed apps pick up new sets on their own. It fetches only through a
//! `socks5h://` proxy ([`proxy`]).

pub mod bandai;
pub mod build;
pub mod official;
pub mod official_job;
pub mod official_update;
pub mod overlay;
pub mod placements;
pub mod proxy;
