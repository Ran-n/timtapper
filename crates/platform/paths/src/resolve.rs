/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.675616
+ Revised: 	2026/12/08 06:35:36.988187
*/

//! Resolving the data folder from the environment, per target.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::migrate::{self, Files, MigrateError, Migration};

/// Reads one environment variable: the process environment in the app, a fixed table in tests.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

/// The database's file name in the data folder.
pub const DB_FILENAME: &str = "timtapper.db";
/// The variable that overrides the data folder.
pub const OVERRIDE_ENV: &str = "TIMTAPPER_DATA_DIR";

/// The data folder couldn't be found or made.
#[derive(Debug, thiserror::Error)]
pub enum PathError {
    /// The platform didn't say where its app folders are.
    #[error("no data folder on this system: {0}")]
    Unknown(String),
    /// The folder couldn't be created.
    #[error("could not create the data folder {0}: {1}")]
    Create(PathBuf, std::io::Error),
}

/// Where the data folder comes from, for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataDir {
    /// [`OVERRIDE_ENV`] named it.
    Override(PathBuf),
    /// The platform's app folder.
    Platform(PathBuf),
    /// The old Windows folder, used this run because [`prepare`] couldn't move it (it tries again next start).
    Legacy(PathBuf),
}

impl DataDir {
    /// The folder itself.
    #[must_use]
    pub fn path(&self) -> &PathBuf {
        match self {
            Self::Override(p) | Self::Platform(p) | Self::Legacy(p) => p,
        }
    }
}

/// The data folder, created when missing.
///
/// # Errors
/// [`PathError`] when the platform names no folder or it can't be created.
pub fn data_dir() -> Result<DataDir, PathError> {
    data_dir_from(&|name| std::env::var_os(name))
}

/// [`data_dir`], reading the environment through `env`.
///
/// # Errors
/// As [`data_dir`].
pub fn data_dir_from(env: Env) -> Result<DataDir, PathError> {
    let dir = match (env(OVERRIDE_ENV).filter(|v| !v.is_empty()), FALLBACK.get()) {
        (Some(dir), _) => DataDir::Override(PathBuf::from(dir)),
        (None, Some(old)) => DataDir::Legacy(old.clone()),
        (None, None) => DataDir::Platform(platform_dir(env)?),
    };
    std::fs::create_dir_all(dir.path()).map_err(|e| PathError::Create(dir.path().clone(), e))?;
    Ok(dir)
}

/// The database file in the data folder.
///
/// # Errors
/// As [`data_dir`].
pub fn db_path() -> Result<PathBuf, PathError> {
    Ok(data_dir()?.path().join(DB_FILENAME))
}

/// The folder this run uses instead of the platform's, after a failed move.
static FALLBACK: OnceLock<PathBuf> = OnceLock::new();

/// Moves the old Windows data folder to the new one, once, before anything opens it: call it first thing at start.
/// After a failed move, [`data_dir`] answers the old folder for the rest of the run.
///
/// # Errors
/// [`MigrateError`] when the move failed (the old folder is whole and stays in use).
pub fn prepare() -> Result<Migration, MigrateError> {
    let outcome = prepare_from(&|name| std::env::var_os(name), &migrate::RealFiles);
    if let Err(err) = &outcome {
        let _ = FALLBACK.set(err.from.clone());
    }
    outcome
}

/// [`prepare`], reading the environment through `env` and touching files through `files`, without the fallback.
///
/// # Errors
/// As [`prepare`].
pub fn prepare_from(env: Env, files: &dyn Files) -> Result<Migration, MigrateError> {
    if env(OVERRIDE_ENV).is_some_and(|v| !v.is_empty()) {
        return Ok(Migration::Nothing);
    }
    match (legacy_dir(env), platform_dir(env)) {
        (Some(old), Ok(new)) => migrate::migrate(&old, &new, files),
        _ => Ok(Migration::Nothing),
    }
}

/// Windows: `%APPDATA%\Breren\timtapper\data`, Breren being the publisher (the About section's rule).
#[cfg(target_os = "windows")]
fn platform_dir(env: Env) -> Result<PathBuf, PathError> {
    let roaming = env("APPDATA").ok_or_else(|| PathError::Unknown("APPDATA is not set".into()))?;
    Ok(PathBuf::from(roaming).join("Breren").join("timtapper").join("data"))
}

/// Where the Python app and the first Rust builds kept the data on Windows: Flet's runner named no company, so
/// Flutter's template default stuck.
#[must_use]
pub fn legacy_dir(env: Env) -> Option<PathBuf> {
    if !cfg!(target_os = "windows") {
        return None;
    }
    let roaming = env("APPDATA")?;
    Some(
        PathBuf::from(roaming)
            .join("Your Company")
            .join("Timtapper")
            .join("data"),
    )
}

/// Where the Python app kept its settings (the language, theme and mode; `timtapper_prefs::legacy` reads them):
/// Windows, `shared_preferences.json` beside the old data folder; Android, `FlutterSharedPreferences.xml` in
/// `shared_prefs`, beside the files folder. `None` where there is no such place.
#[must_use]
pub fn python_settings() -> Option<PathBuf> {
    python_settings_from(&|name| std::env::var_os(name))
}

/// [`python_settings`], reading the environment through `env`.
#[cfg(target_os = "android")]
#[must_use]
pub fn python_settings_from(_env: Env) -> Option<PathBuf> {
    let files = crate::android::files_dir().ok()?;
    Some(
        files
            .parent()?
            .join("shared_prefs")
            .join("FlutterSharedPreferences.xml"),
    )
}

/// [`python_settings`], reading the environment through `env`: none when [`OVERRIDE_ENV`] names the data folder (a
/// test or a portable copy keeps to its own folder, as [`prepare_from`] does).
#[cfg(not(target_os = "android"))]
#[must_use]
pub fn python_settings_from(env: Env) -> Option<PathBuf> {
    if env(OVERRIDE_ENV).is_some_and(|v| !v.is_empty()) {
        return None;
    }
    Some(legacy_dir(env)?.parent()?.join("shared_preferences.json"))
}

#[cfg(target_os = "android")]
fn platform_dir(_env: Env) -> Result<PathBuf, PathError> {
    Ok(crate::android::files_dir().map_err(PathError::Unknown)?.join("data"))
}

#[cfg(not(any(target_os = "windows", target_os = "android")))]
fn platform_dir(env: Env) -> Result<PathBuf, PathError> {
    let home = env("HOME").ok_or_else(|| PathError::Unknown("HOME is not set".into()))?;
    Ok(PathBuf::from(home).join(".timtapper"))
}
