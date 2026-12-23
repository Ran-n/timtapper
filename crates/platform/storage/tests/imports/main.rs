/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:45.254006
+ Revised: 	2026/12/22 23:52:50.052905
*/

//! Events gathered from Bandai TCG+ in the store: created whole, merged on a refresh without touching what the person
//! changed, marked field by field, their standings saved per round, and carried by a backup.

#![cfg(not(target_arch = "wasm32"))]

mod dice;
mod finished;
mod harness;
mod link;
mod marks;
mod merge;
mod restore;
mod standings;
