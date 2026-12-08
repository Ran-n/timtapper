/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:21.541532
+ Revised: 	2026/12/08 12:40:20.462373
*/

//! The catalogue's downloads against a local test server, the update and daily check against a fake source and
//! store, and the portrait folder. No test touches the network.

#![cfg(not(target_arch = "wasm32"))]

mod check;
mod fakes;
mod http;
mod portraits;
mod proxy;
mod server;
mod update;
