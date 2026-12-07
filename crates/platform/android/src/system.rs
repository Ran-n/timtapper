/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 17:17:19.284113
+ Revised: 	2026/12/06 17:17:19.284113
*/

//! The phone's dark-mode setting, asked of the activity's `systemDark` (`packaging/android/MainActivity.kt`): the
//! web view takes `prefers-color-scheme` from the app's light theme, not the phone, so the page learns it this way.

use crate::bridge::{JniError, with_activity};

/// Whether the phone is in dark mode.
///
/// # Errors
/// [`JniError`] when the activity couldn't be asked.
pub fn system_dark() -> Result<bool, JniError> {
    with_activity(|env, activity| Ok(env.call_method(activity, "systemDark", "()Z", &[])?.z()?))
}
