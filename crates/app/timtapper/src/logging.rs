/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 00:59:02.944470
+ Revised: 	2026/12/15 19:31:01.598459
*/

//! Logging, as the Python app does it (`core/logging.py`): the level from `LOG_LEVEL` (`trace` to `error`, or
//! `warning`, any case; unset means INFO, a misspelt one INFO and a warning naming it), the timtapper crates at that
//! level and every other crate at WARNING and above, and lines such as
//! `2026-12-02 10:15:00 [INFO    ] timtapper.storage.write_round: round added event_id=3`.
//!
//! Lines go to standard output (a console, when there is one) and, on Windows and Android, to
//! `<data folder>/logs/timtapper.<date>.log`, a new file each day and the last seven kept, which a person can attach
//! to a bug report. The file opens only once the data folder is settled ([`open_file`], after its one-time move: an
//! open log file in the old folder would stop the move); lines before that wait in memory and go first. The web logs
//! to the browser's console.

/// The variable that sets the level.
pub const LEVEL_ENV: &str = "LOG_LEVEL";

/// The level `value` names, with a warning to log when it names none.
pub fn parse_level(value: Option<&str>) -> (tracing::Level, Option<String>) {
    use tracing::Level;
    let Some(raw) = value.map(str::trim).filter(|v| !v.is_empty()) else {
        return (Level::INFO, None);
    };
    let level = match raw.to_ascii_lowercase().as_str() {
        "trace" => Level::TRACE,
        "debug" => Level::DEBUG,
        "info" => Level::INFO,
        "warn" | "warning" => Level::WARN,
        "error" => Level::ERROR,
        _ => {
            return (
                Level::INFO,
                Some(format!("{LEVEL_ENV}={raw:?} names no level: logging at INFO")),
            );
        }
    };
    (level, None)
}

/// `LOG_LEVEL` from the environment; a debug build falls back to the value it was compiled with (an Android app
/// and a web page get no environment). A release ignores the build machine's.
fn wanted_level() -> Option<String> {
    let at_run = std::env::var(LEVEL_ENV).ok();
    if cfg!(debug_assertions) {
        at_run.or_else(|| option_env!("LOG_LEVEL").map(str::to_owned))
    } else {
        at_run
    }
}

/// Starts logging; call it first thing.
pub fn init() {
    let (level, warning) = parse_level(wanted_level().as_deref());
    install(level);
    tracing::debug!(%level, "log level");
    if let Some(warning) = warning {
        tracing::warn!("{warning}");
    }
}

#[cfg(target_arch = "wasm32")]
fn install(level: tracing::Level) {
    // it fails only when a logger is in place already, which then carries this line
    if let Err(err) = dioxus::logger::init(level) {
        tracing::warn!(%err, "the console logger was set up already");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn install(level: tracing::Level) {
    native::install(level);
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::{no_file, open_file};

#[cfg(not(target_arch = "wasm32"))]
mod format;
#[cfg(not(target_arch = "wasm32"))]
mod native;
// the elevated helper's log, Windows only (the helper runs there)
#[cfg(windows)]
pub mod helper;

mod panics;
pub use panics::install_panic_hook;

#[cfg(test)]
mod tests {
    use tracing::Level;

    use super::parse_level;

    #[test]
    fn every_level_is_named_in_any_case() {
        for (value, level) in [
            ("trace", Level::TRACE),
            ("DEBUG", Level::DEBUG),
            ("Info", Level::INFO),
            ("warn", Level::WARN),
            ("WARNING", Level::WARN),
            (" error ", Level::ERROR),
        ] {
            assert_eq!(parse_level(Some(value)), (level, None), "{value}");
        }
    }

    #[test]
    fn unset_or_empty_means_info_quietly() {
        assert_eq!(parse_level(None), (Level::INFO, None));
        assert_eq!(parse_level(Some("  ")), (Level::INFO, None));
    }

    #[test]
    fn a_misspelt_level_means_info_and_a_warning_naming_it() {
        let (level, warning) = parse_level(Some("verbose"));
        assert_eq!(level, Level::INFO);
        assert_eq!(
            warning.as_deref(),
            Some("LOG_LEVEL=\"verbose\" names no level: logging at INFO")
        );
    }
}
