/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.430583
+ Revised: 	2026/12/06 17:17:19.310633
*/

//! The JNI bridge to the running Android activity. [`with_activity`] attaches this thread to the VM and hands the
//! closure the JNI environment and the activity, so callers never touch raw pointers; [`open_picker`] opens the
//! document picker; [`system_dark`] says whether the phone is in dark mode. Empty on other targets.

#[cfg(target_os = "android")]
mod bridge;
#[cfg(target_os = "android")]
mod picker;

#[cfg(target_os = "android")]
pub use bridge::{JniError, with_activity};
#[cfg(target_os = "android")]
mod system;
#[cfg(target_os = "android")]
pub use picker::open_picker;
#[cfg(target_os = "android")]
pub use system::system_dark;
