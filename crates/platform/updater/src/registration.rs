/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:29.304246
+ Revised: 	2026/12/14 20:47:51.896200
*/

//! Keeping Windows' installed-app record at the running version. An in-app update only swaps the program, so at
//! the next start the new version brings the installer's record (Settings › Apps) up to date, but only when the
//! record's folder is the folder this program runs from: a portable copy elsewhere never touches it.

use std::path::Path;

/// The installer's app id (`AppId` in `packaging/windows/timtapper.iss`, kept from the Python app's installer so
/// an install upgrades in place); Inno Setup names the record after it with `_is1`.
pub const APP_ID: &str = "{C05E84E0-BC94-4C61-91D8-AFDD3726A92E}";
/// The record's key under `HKCU` (a per-user install) or `HKLM` (an all-users one).
pub const UNINSTALL_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{C05E84E0-BC94-4C61-91D8-AFDD3726A92E}_is1";

/// What became of the record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Registration {
    /// No record: not installed (or installed for all users, which only the elevated helper changes).
    NotInstalled,
    /// The record is for another folder: this is a portable copy.
    Elsewhere,
    /// Already at this version.
    Current,
    /// Brought to this version.
    Updated,
}

/// The values the record keeps, by name.
pub trait Record {
    /// The value `name`, if set.
    fn get(&self, name: &str) -> Option<String>;
    /// Sets the text value `name`.
    ///
    /// # Errors
    /// A sentence saying why it couldn't.
    fn set_text(&self, name: &str, value: &str) -> Result<(), String>;
    /// Sets the number value `name`.
    ///
    /// # Errors
    /// A sentence saying why it couldn't.
    fn set_number(&self, name: &str, value: u32) -> Result<(), String>;
}

/// Brings `record` (if there is one) to `version` when it is for `exe`'s folder; `DisplayVersion` goes last, so a
/// partial failure is tried again at the next start.
///
/// # Errors
/// A sentence naming the value that couldn't be written.
pub fn update(record: Option<&dyn Record>, exe: &Path, version: &semver::Version) -> Result<Registration, String> {
    let Some(record) = record else {
        return Ok(Registration::NotInstalled);
    };
    let Some(installed) = record.get("InstallLocation") else {
        tracing::warn!(target: "timtapper::update", "the installed-app record names no folder: left as it is");
        return Ok(Registration::Elsewhere);
    };
    if !same_folder(Path::new(&installed), exe.parent().unwrap_or(exe)) {
        return Ok(Registration::Elsewhere);
    }
    let shown = version.to_string();
    if record.get("DisplayVersion").as_deref() == Some(shown.as_str()) {
        return Ok(Registration::Current);
    }
    let (major, minor) = (
        u32::try_from(version.major).unwrap_or(u32::MAX),
        u32::try_from(version.minor).unwrap_or(u32::MAX),
    );
    record.set_text("DisplayName", "Timtapper")?; // the plain name: a version in it would go stale
    for (name, value) in [
        ("VersionMajor", major),
        ("MajorVersion", major),
        ("VersionMinor", minor),
        ("MinorVersion", minor),
    ] {
        record.set_number(name, value)?;
    }
    record.set_text("DisplayVersion", &shown)?;
    Ok(Registration::Updated)
}

/// Whether two folders are the same, ignoring case and trailing separators (as Windows does).
#[must_use]
pub fn same_folder(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| {
        p.to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .replace('/', "\\")
            .to_lowercase()
    };
    !a.as_os_str().is_empty() && norm(a) == norm(b)
}

/// The real record in the registry (Windows only).
#[cfg(windows)]
pub mod windows;
