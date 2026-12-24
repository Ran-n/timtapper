/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 16:48:39.250705
+ Revised: 	2026/12/24 10:49:10.282546
*/

//! The `updates` command: puts the updater's state, as the screens see it, into a named case, so the rendered tests
//! can show Settings › Updates and the banner in states a driven build (a build from source, which never checks)
//! can't reach. Only the state changes; nothing is checked or downloaded.
//!
//! `updates {status, task?, error?}`: `status` is `source`, `google_play`, `not_checked`, `checking`, `up_to_date`, `available`,
//! `no_build`, `skipped` or `failed`; `task` is `idle` (the default), `downloading` (42 %), `installed` or
//! `handed_over`; `error` is `download`, `signature` or `check`. The offered version is always 1.6.0, checked at 14:02.
//! Replies `false` on a build without an updater (the web).

use dioxus::prelude::*;
use serde_json::Value;
use timtapper_ui_shared::{UpdateError, UpdateStatus, UpdateTask, Updates};

const VERSION: &str = "1.6.0";
const AT: &str = "14:02";
const PAGE: &str = "https://github.com/Ran-n/timtapper/releases/latest";

/// Sets the state `command` names; whether this build has an updater.
pub fn set(updates: Option<&Updates>, command: &Value) -> Result<Value, String> {
    let text = |key: &str| command.get(key).and_then(Value::as_str);
    let status = status(text("status").ok_or("updates needs a status")?)?;
    let task = task(text("task").unwrap_or("idle"))?;
    let error = text("error").map(error).transpose()?;
    let Some(updates) = updates else {
        return Ok(Value::Bool(false));
    };
    let mut state = updates.state;
    let mut state = state.write();
    state.status = status;
    state.task = task;
    state.error = error;
    state.hidden = None;
    Ok(Value::Bool(true))
}

fn status(name: &str) -> Result<UpdateStatus, String> {
    let (version, at) = (VERSION.to_owned(), AT.to_owned());
    Ok(match name {
        "source" => UpdateStatus::SourceBuild,
        "google_play" => UpdateStatus::GooglePlay,
        "not_checked" => UpdateStatus::NotChecked,
        "checking" => UpdateStatus::Checking,
        "up_to_date" => UpdateStatus::UpToDate { at },
        "available" => UpdateStatus::Available { version, at },
        "no_build" => UpdateStatus::NoBuild { version },
        "skipped" => UpdateStatus::Skipped { version, at },
        "failed" => UpdateStatus::Failed { reasons: reasons() },
        other => return Err(format!("no update status {other:?}")),
    })
}

fn task(name: &str) -> Result<UpdateTask, String> {
    let version = VERSION.to_owned();
    Ok(match name {
        "idle" => UpdateTask::Idle,
        "downloading" => UpdateTask::Downloading {
            version,
            done: 42,
            total: Some(100),
        },
        "installing" => UpdateTask::Installing { version },
        "installed" => UpdateTask::Installed { version },
        "handed_over" => UpdateTask::HandedOver { version },
        other => return Err(format!("no update task {other:?}")),
    })
}

fn error(name: &str) -> Result<UpdateError, String> {
    let version = VERSION.to_owned();
    Ok(match name {
        "download" => UpdateError::Download {
            version,
            reason: "the download was too slow".into(),
            page: PAGE.into(),
        },
        "signature" => UpdateError::Signature { version },
        "check" => UpdateError::Check { reasons: reasons() },
        other => return Err(format!("no update error {other:?}")),
    })
}

fn reasons() -> Vec<(String, String)> {
    vec![
        ("GitHub".into(), "the request timed out".into()),
        ("GitLab".into(), "the server answered 503".into()),
    ]
}
