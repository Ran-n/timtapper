/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:47.363238
+ Revised: 	2026/12/22 19:45:40.746153
*/

//! Android: the sign-in window is a full-screen web view over the activity (`packaging/android/TcgPlusSignIn.kt`). It
//! is started and polled through JNI, and answers with the same JSON line as the Windows window. The secret store
//! is in `android/vault.rs`.

pub(crate) mod vault;

use std::thread;
use std::time::{Duration, Instant};

use jni::objects::{JString, JValue};
use serde::Serialize;
use timtapper_android::{JniError, with_activity};

use crate::TARGET;
use crate::answer::Answer;
use crate::error::SignInError;
use crate::host::REFUSED_HOSTS;
use crate::page::{fill_email_script, observe_script};
use crate::request::SignInRequest;
use crate::token::Session;

/// How often the answer is asked for while the window is open.
const POLL: Duration = Duration::from_millis(300);

/// What the Kotlin side opens: the window's title, its page, the host to read on, the script that observes the page
/// (the token, the login button, the e-mail), the script that fills a remembered e-mail (none when not remembered), and
/// the hosts whose navigation ends the sign-in.
#[derive(Serialize)]
struct Start<'a> {
    title: &'a str,
    help: &'a str,
    url: &'a str,
    host: &'a str,
    observe: String,
    fill: Option<String>,
    refused: &'a [&'a str],
}

/// Opens the sign-in window and waits for its answer, stopping the window at the request's timeout.
pub(crate) fn sign_in(request: &SignInRequest) -> Result<Session, SignInError> {
    let start = Start {
        title: &request.title,
        help: &request.help,
        url: &request.site.url,
        host: &request.site.host,
        observe: observe_script(&request.site.host),
        fill: request
            .remembered_email
            .as_deref()
            .map(|email| fill_email_script(&request.site.host, email)),
        refused: REFUSED_HOSTS,
    };
    let config = serde_json::to_string(&start)
        .map_err(|error| SignInError::Failed(format!("could not encode the sign-in window: {error}")))?;
    start_window(&config)?;
    tracing::info!(target: TARGET, "opened the TCG+ sign-in window");
    let deadline = Instant::now() + request.timeout;
    loop {
        if let Some(line) = poll_answer()? {
            return Answer::parse(&line).map_err(SignInError::Failed)?.into_result();
        }
        if Instant::now() >= deadline {
            tracing::warn!(target: TARGET, "sign-in timed out; closing the window");
            cancel_window();
            return Err(SignInError::TimedOut);
        }
        thread::sleep(POLL);
    }
}

fn start_window(config: &str) -> Result<(), SignInError> {
    with_activity(|env, activity| {
        let config = env.new_string(config)?;
        env.call_method(
            activity,
            "tcgPlusStart",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&config)],
        )?;
        Ok::<_, JniError>(())
    })
    .map_err(|error| SignInError::Failed(format!("the sign-in window didn't open: {error}")))
}

/// The window's answer as its JSON line, once it has one.
fn poll_answer() -> Result<Option<String>, SignInError> {
    with_activity(|env, activity| {
        let answer = env
            .call_method(activity, "tcgPlusPoll", "()Ljava/lang/String;", &[])?
            .l()?;
        if answer.is_null() {
            return Ok(None);
        }
        let text: String = env.get_string(&JString::from(answer))?.into();
        Ok::<_, JniError>(Some(text))
    })
    .map_err(|error| SignInError::Failed(format!("the sign-in window couldn't be asked: {error}")))
}

fn cancel_window() {
    let closed = with_activity(|env, activity| {
        env.call_method(activity, "tcgPlusCancel", "()V", &[])?;
        Ok::<_, JniError>(())
    });
    if let Err(error) = closed {
        tracing::warn!(target: TARGET, %error, "the sign-in window couldn't be closed");
    }
}
