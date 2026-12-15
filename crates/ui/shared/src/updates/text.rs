/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:44:24.359659
+ Revised: 	2026/12/15 13:58:25.331905
*/

//! Every sentence the updater shows, translated: the Settings status line, the download's progress, the errors and
//! the short network reasons (passed through [`reason_text`], so the reasons the updater crate gives in English are
//! translated too).

use timtapper_i18n::{Translate, fill};

use super::{UpdateError, UpdateStatus};

/// The Settings line for `status`.
#[must_use]
pub fn status_line(status: &UpdateStatus, tr: Translate<'_>) -> String {
    match status {
        UpdateStatus::SourceBuild => tr("This copy was built from source. Update it with git pull and a new build."),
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
    if reason.starts_with("the file couldn't be saved") {
        return tr("the file couldn't be saved");
    }
    match reason {
        "the check crashed" => tr("the check crashed"),
        "the download stopped" => tr("the download stopped"),
        "the download was cancelled" => tr("the download was cancelled"),
        "no permission" => tr("no permission"),
        "the update failed with administrator rights" => tr("the update failed with administrator rights"),
        "the update with administrator rights took too long, and may still finish on its own: restart timtapper later" => {
            tr(
                "the update with administrator rights took too long, and may still finish on its own: restart timtapper later",
            )
        }
        "the folder isn't writable" => tr("the folder isn't writable"),
        "allow timtapper to install apps, then try again" => tr("allow Timtapper to install apps, then try again"),
        "the update changed after it was checked" => tr("the update changed after it was checked"),
        "the request timed out" => tr("the request timed out"),
        "the server couldn't be found" => tr("the server couldn't be found"),
        "the connection failed" => tr("the connection failed"),
        "the answer was too large" => tr("the answer was too large"),
        "the server didn't use HTTPS" => tr("the server didn't use HTTPS"),
        "the secure connection failed" => tr("the secure connection failed"),
        "the download was too slow" => tr("the download was too slow"),
        "the file was too large" => tr("the file was too large"),
        _ => tr("this device reported an error (the details are in the log)"),
    }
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
