/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:44:24.359659
+ Revised: 	2026/12/24 10:49:10.251346
*/

//! Every sentence the updater shows, translated: the Settings status line, the download's progress, the errors and
//! the short network reasons (passed through [`reason_text`], so the reasons the updater crate gives in English are
//! translated too).

use timtapper_i18n::{Translate, fill, to_translate};

use super::{UpdateError, UpdateStatus};

/// The Settings line for `status`.
#[must_use]
pub fn status_line(status: &UpdateStatus, tr: Translate<'_>) -> String {
    match status {
        UpdateStatus::SourceBuild => tr("This copy was built from source. Update it with git pull and a new build."),
        UpdateStatus::GooglePlay => tr("Google Play updates this copy of Timtapper."),
        UpdateStatus::NotChecked => tr("Not checked yet"),
        UpdateStatus::Checking => tr("Checking for updates…"),
        UpdateStatus::UpToDate { at } => fill(&tr("Timtapper is up to date (checked {time})."), &[("time", at)]),
        UpdateStatus::Available { version, at } => fill(
            &tr("Timtapper {version} is available (checked {time})."),
            &[("version", version), ("time", at)],
        ),
        UpdateStatus::NoBuild { version } => fill(
            &tr("Timtapper {version} is out, but has no build for this system yet."),
            &[("version", version)],
        ),
        UpdateStatus::Skipped { version, at } => fill(
            &tr("Timtapper {version} is available; you chose to skip it (checked {time})."),
            &[("version", version), ("time", at)],
        ),
        UpdateStatus::Failed { reasons } => failed(reasons, tr),
    }
}

fn failed(reasons: &[(String, String)], tr: Translate<'_>) -> String {
    let joined = reasons
        .iter()
        .map(|(source, reason)| format!("{source}: {}", reason_text(reason, tr)))
        .collect::<Vec<_>>()
        .join("; ");
    fill(&tr("Couldn't check for updates: {reasons}"), &[("reasons", &joined)])
}

/// A short reason from the updater, translated. One it doesn't know is a technical one (a path, a system error): it is
/// in the log already (`timtapper::update`), and the person reads that it is there instead of the raw text.
#[must_use]
pub fn reason_text(reason: &str, tr: Translate<'_>) -> String {
    if let Some(status) = reason.strip_prefix("the server answered ") {
        return fill(&tr("the server answered {status}"), &[("status", status)]);
    }
    match known_reason(reason) {
        Some(english) => tr(english),
        None => tr("this device reported an error (the details are in the log)"),
    }
}

/// The English wording of a short reason the screen has a sentence for, or `None` for one it doesn't know. A reason with
/// a detail after its wording (a path, a system error, a field's name) is that wording alone: the detail is in the log.
fn known_reason(reason: &str) -> Option<&'static str> {
    if reason.starts_with("the file couldn't be saved") {
        return Some(to_translate("the file couldn't be saved"));
    }
    if reason.starts_with("the answer couldn't be read")
        || reason.starts_with("the answer has no ")
        || (reason.starts_with("the tag ") && reason.ends_with(" isn't a version"))
    {
        return Some(to_translate("the release's answer couldn't be read"));
    }
    if reason.starts_with("no cache folder") {
        return Some(to_translate("the system names no cache folder"));
    }
    if reason.starts_with("no thread for the check") {
        return Some(to_translate("the update check couldn't start"));
    }
    if reason.starts_with("allow timtapper to install apps") {
        return Some(to_translate("allow Timtapper to install apps, then try again"));
    }
    exact_reason(reason)
}

/// The English wording of a reason the updater sends as it is, or `None`.
fn exact_reason(reason: &str) -> Option<&'static str> {
    let known = match reason {
        "the check crashed" => to_translate("the check crashed"),
        "the download stopped" => to_translate("the download stopped"),
        "no permission" => to_translate("no permission"),
        "the update failed with administrator rights" => to_translate("the update failed with administrator rights"),
        "the update with administrator rights took too long, and may still finish on its own: restart timtapper later" => {
            to_translate(
                "the update with administrator rights took too long, and may still finish on its own: restart timtapper later",
            )
        }
        "the folder isn't writable" => to_translate("the folder isn't writable"),
        "the update changed after it was checked" => to_translate("the update changed after it was checked"),
        "the request timed out" => to_translate("the request timed out"),
        "the server couldn't be found" => to_translate("the server couldn't be found"),
        "the connection failed" => to_translate("the connection failed"),
        "the answer was too large" => to_translate("the answer was too large"),
        "the server didn't use HTTPS" => to_translate("the server didn't use HTTPS"),
        "the secure connection failed" => to_translate("the secure connection failed"),
        "the download was too slow" => to_translate("the download was too slow"),
        "the file was too large" => to_translate("the file was too large"),
        "the checksum file is too short" => to_translate("the checksum file is too short"),
        "the checksum file holds no BLAKE3 hash" => to_translate("the checksum file holds no BLAKE3 hash"),
        "the system names no cache folder" => to_translate("the system names no cache folder"),
        "a key is 64 hex digits; this one isn't" | "not an Ed25519 public key" => {
            to_translate("the built-in key is malformed")
        }
        _ => return None,
    };
    Some(known)
}

/// The sentence for an update that didn't happen.
#[must_use]
pub fn error_sentence(error: &UpdateError, tr: Translate<'_>) -> String {
    match error {
        UpdateError::Checksum { version } => fill(
            &tr("The download of Timtapper {version} didn't match its checksum, so it wasn't installed."),
            &[("version", version)],
        ),
        UpdateError::Signature { version } => fill(
            &tr(
                "The download of Timtapper {version} isn't signed with Timtapper's release key, so it wasn't installed.",
            ),
            &[("version", version)],
        ),
        UpdateError::Replace { path, reason, page } => fill(
            &tr(
                "Timtapper couldn't replace itself at {path}: {reason}. Download it from the release page instead: {page}",
            ),
            &[("path", path), ("reason", &reason_text(reason, tr)), ("page", page)],
        ),
        UpdateError::Restart { version, reason } => fill(
            &tr(
                "Timtapper {version} is installed, but it couldn't start: {reason}. Close Timtapper, then start it yourself.",
            ),
            &[("version", version), ("reason", &reason_text(reason, tr))],
        ),
        UpdateError::Download { version, reason, page } => fill(
            &tr("Timtapper {version} couldn't be downloaded: {reason}. Try again, or download it from {page}"),
            &[
                ("version", version),
                ("reason", &reason_text(reason, tr)),
                ("page", page),
            ],
        ),
        UpdateError::Check { reasons } => failed(reasons, tr),
    }
}

/// "42 %", or "3.1 MiB" (the unit translated) when the size is unknown.
#[must_use]
pub fn progress_text(done: u64, total: Option<u64>, tr: Translate<'_>) -> String {
    match total {
        Some(total) if total > 0 => format!("{} %", done.saturating_mul(100) / total),
        _ => {
            #[expect(clippy::cast_precision_loss, reason = "a size shown to one decimal")]
            let mib = done as f64 / f64::from(1 << 20);
            format!("{mib:.1} {}", tr("MiB"))
        }
    }
}
