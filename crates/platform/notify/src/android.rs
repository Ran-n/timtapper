/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:43:45.137113
+ Revised: 	2026/12/27 07:33:39.974937
*/

//! Android: the notification is built and posted by the activity (`packaging/android/LiveNotifier.kt`), reached through
//! JNI like the other activity calls. The permission (Android 13 and later) is asked of the activity too.

use jni::objects::JString;
use timtapper_android::{JniError, with_activity};

use crate::NotifyError;
use crate::policy::{Access, Identity, Permission, Switch, access_from};

const POST: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;";

/// Posts the notification on `channel`; the activity answers with why it wasn't posted, if it wasn't.
pub fn show(_identity: Identity, channel: &str, title: &str, body: &str) -> Result<(), NotifyError> {
    let refusal = with_activity(|env, activity| {
        let (channel, title, body) = (env.new_string(channel)?, env.new_string(title)?, env.new_string(body)?);
        let answer = env
            .call_method(
                activity,
                "notifyPost",
                POST,
                &[(&channel).into(), (&title).into(), (&body).into()],
            )?
            .l()?;
        if answer.is_null() {
            return Ok(None);
        }
        let text: String = env.get_string(&JString::from(answer))?.into();
        Ok::<_, JniError>(Some(text))
    })
    .map_err(|error| NotifyError::Failed(error.0))?;
    refusal.map_or(Ok(()), |why| Err(NotifyError::Failed(why)))
}

/// The access: the permission (none is needed before Android 13, the activity says so) and the app's notifications
/// switch in the system settings.
#[must_use]
pub fn access() -> Access {
    let facts = with_activity(|env, activity| {
        let permitted = env.call_method(activity, "notifyPermitted", "()Z", &[])?.z()?;
        let enabled = env.call_method(activity, "notifyEnabled", "()Z", &[])?.z()?;
        Ok::<_, JniError>((permitted, enabled))
    });
    match facts {
        Ok((granted, on)) => access_from(
            if granted {
                Permission::Granted
            } else {
                Permission::Missing
            },
            if on { Switch::On } else { Switch::Off },
        ),
        Err(error) => {
            tracing::error!(%error, "notification access could not be read");
            Access::Off
        }
    }
}

/// Asks for the permission, when it is not granted yet.
pub fn request_permission() -> Result<(), NotifyError> {
    with_activity(|env, activity| {
        env.call_method(activity, "notifyRequest", "()V", &[])?;
        Ok::<_, JniError>(())
    })
    .map_err(|error| NotifyError::Failed(error.0))
}

/// Whether the activity is on screen; one that can't be asked isn't, so the notice still reaches the person.
pub fn on_screen() -> bool {
    let answer = with_activity(|env, activity| {
        let shown = env.call_method(activity, "isOnScreen", "()Z", &[])?.z()?;
        Ok::<_, JniError>(shown)
    });
    answer.unwrap_or_else(|error| {
        tracing::error!(%error, "whether the app is on screen could not be read");
        false
    })
}
