/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 01:46:20.414884
+ Revised: 	2026/12/27 06:08:10.014098
*/

//! Keeping the app running while it works out of sight (an import, a live event). On Android a foreground service does it
//! (`packaging/android/KeepRunning.kt`, reached through the activity), with a quiet notification saying what goes on.
//! Elsewhere there is nothing to do: a desktop window keeps running minimised.

use crate::NotifyError;

/// What the notification says while the app works out of sight, in the person's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Work {
    /// The notification channel's name.
    pub channel: String,
    /// What is going on.
    pub text: String,
    /// What to say when Android's daily limit pauses the work.
    pub paused: String,
}

/// Keeps the app running for `work` (or changes what its notification says); `None` lets it rest again.
///
/// # Errors
/// [`NotifyError::Failed`] when the platform couldn't be asked.
#[cfg(target_os = "android")]
pub fn keep_running(work: Option<&Work>) -> Result<(), NotifyError> {
    use timtapper_android::{JniError, with_activity};

    const KEEP: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";
    with_activity(|env, activity| {
        let Some(work) = work else {
            env.call_method(activity, "workDone", "()V", &[])?;
            return Ok::<_, JniError>(());
        };
        let (channel, text) = (env.new_string(&work.channel)?, env.new_string(&work.text)?);
        let paused = env.new_string(&work.paused)?;
        let words = [(&channel).into(), (&text).into(), (&paused).into()];
        env.call_method(activity, "workGoing", KEEP, &words)?;
        Ok(())
    })
    .map_err(|error| NotifyError::Failed(error.0))
}

/// Nothing to do on this platform.
///
/// # Errors
/// None here.
#[cfg(not(target_os = "android"))]
pub const fn keep_running(_work: Option<&Work>) -> Result<(), NotifyError> {
    Ok(())
}
