/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.374296
+ Revised: 	2026/12/05 21:44:40.684625
*/

//! Attaching to the VM that runs the app and reaching its activity, through the pointers `ndk-context` keeps.

use jni::objects::JObject;
use jni::{JNIEnv, JavaVM};

/// A JNI call failed: the VM refused, or the Java side threw.
#[derive(Debug)]
pub struct JniError(pub String);

impl std::fmt::Display for JniError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Android call failed: {}", self.0)
    }
}

impl std::error::Error for JniError {}

impl From<jni::errors::Error> for JniError {
    fn from(err: jni::errors::Error) -> Self {
        Self(err.to_string())
    }
}

/// Run `f` with the JNI environment and the app's activity. A Java exception `f` leaves pending is described,
/// cleared and returned as the error, so it never crashes the app later.
///
/// # Errors
/// [`JniError`] when the VM can't be reached or `f` fails.
pub fn with_activity<T>(f: impl FnOnce(&mut JNIEnv, &JObject) -> Result<T, JniError>) -> Result<T, JniError> {
    let ctx = ndk_context::android_context();
    #[expect(
        unsafe_code,
        reason = "ndk-context holds the VM and activity pointers the Android runtime registered"
    )]
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }?;
    let mut env = vm.attach_current_thread()?;
    #[expect(
        unsafe_code,
        reason = "the activity pointer stays valid while the app runs; it is only borrowed here"
    )]
    let activity = unsafe { JObject::from_raw(ctx.context().cast()) };
    let outcome = f(&mut env, &activity);
    if env.exception_check().unwrap_or(false) {
        if let Err(err) = env.exception_describe() {
            tracing::warn!(%err, "could not print the Java exception");
        }
        env.exception_clear()?;
        return Err(JniError(
            outcome
                .err()
                .map_or_else(|| "a Java exception was thrown".into(), |e| e.0),
        ));
    }
    outcome
}
