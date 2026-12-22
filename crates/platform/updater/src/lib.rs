/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:07.674513
+ Revised: 	2026/12/22 19:31:15.365478
*/

//! timtapper's in-app updater, UI-free so every rule is testable without a window: which release build this is and
//! every release file's name ([`target`]), the release keys and signatures ([`signature`]), a release as the forges
//! report it ([`release`]), where releases are asked for ([`source`], over [`http`]), the decision ([`check`]), the
//! verified download ([`download`]), putting it in place ([`install`]) and Windows' installed-app record
//! ([`registration`]). The web build has no updater (its service worker updates it): only [`target`] and
//! [`signature`] build there.

pub mod signature;
pub mod target;

#[cfg(not(target_arch = "wasm32"))]
pub mod check;
#[cfg(not(target_arch = "wasm32"))]
pub mod download;
#[cfg(not(target_arch = "wasm32"))]
pub mod fallback;
#[cfg(not(target_arch = "wasm32"))]
pub mod http;
#[cfg(not(target_arch = "wasm32"))]
pub mod install;
#[cfg(not(target_arch = "wasm32"))]
mod lock;
#[cfg(not(target_arch = "wasm32"))]
pub mod registration;
#[cfg(not(target_arch = "wasm32"))]
pub mod release;
#[cfg(not(target_arch = "wasm32"))]
pub mod source;
