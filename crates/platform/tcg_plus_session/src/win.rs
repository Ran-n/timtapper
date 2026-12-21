/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:58.019703
+ Revised: 	2026/12/21 14:43:18.260145
*/

//! Windows: the sign-in window (a child process of the app), its parent's side, and the Credential Manager vault.

pub(crate) mod child;
pub(crate) mod parent;
pub(crate) mod vault;
