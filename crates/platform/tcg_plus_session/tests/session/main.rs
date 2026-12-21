/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:58:05.167607
+ Revised: 	2026/12/21 14:43:18.324673
*/

//! Integration tests of the sign-in window and the secret store (Windows). The window runs as the test host's child
//! process against a page this test serves on localhost, so no test reaches TCG+. Windows are hidden unless
//! `TIMTAPPER_SHOW_TEST_WINDOW=1`, and no test takes the mouse or keyboard.

#![cfg(windows)]

mod sign_in;
mod site;
mod vault;
