/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:28:46.012275
+ Revised: 	2026/12/06 02:32:20.859905
*/

//! Android's document picker, opened through the activity's `pickFile` (`packaging/android/MainActivity.kt`):
//! Dioxus 0.7.10's mobile build answers every file input with no file, so the page asks this way, and the activity
//! hands the picked file back to the page through `window.timtapperPicked`.

use jni::objects::JValue;

use crate::bridge::{JniError, with_activity};

/// Opens the picker for the comma-separated MIME types `mimes`.
///
/// # Errors
/// [`JniError`] when the activity couldn't be asked.
pub fn open_picker(mimes: &str) -> Result<(), JniError> {
    with_activity(|env, activity| {
        let mimes = env.new_string(mimes)?;
        env.call_method(activity, "pickFile", "(Ljava/lang/String;)V", &[JValue::Object(&mimes)])?;
        Ok(())
    })
}
