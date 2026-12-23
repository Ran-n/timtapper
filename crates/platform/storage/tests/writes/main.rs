/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:27.058802
+ Revised: 	2026/12/23 00:59:25.172231
*/

//! Writing events, rounds and games, case for case as `tests/events/test_events_repository.py` checks the Python
//! app; cases about loose types (unknown fields, a string for a flag) can't be written in Rust and are left out.
//! Every test runs on a copy of the Python-made fixture with its events removed, so the leaders and sets are the
//! real catalogue.

#![cfg(not(target_arch = "wasm32"))] // files on disk; the browser's storage has its own test

mod best_of;
mod events;
mod export;
mod games;
mod harness;
mod leaders;
mod opponent_name;
mod queries;
mod restore;
mod rounds;
mod standing;
