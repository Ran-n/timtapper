/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.412544
+ Revised: 	2026/12/20 12:27:07.183911
*/

//! Remembered settings for this install: a JSON file in the data folder, or the browser's local storage on the web.
//! A broken settings file is logged, moved aside (`settings.unreadable.json`, named in the start's notice) and started
//! over with the defaults, so the app still opens. A file that can't be read right now (locked, no permission) is
//! never moved: the app starts with the defaults, says so in the notice, and its saves re-read the file, so nothing on
//! disk is overwritten. On the first start after the upgrade from the Python app, the language, theme and mode it kept
//! are carried over (`timtapper_prefs::legacy`), unless the file couldn't be read.

use std::cell::RefCell;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::OnceLock;

use timtapper_prefs::Prefs;
use timtapper_prefs::legacy::{self, CarryOver};
#[cfg(not(target_arch = "wasm32"))]
use timtapper_prefs::{OpenError, keep_aside};
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_shared::{Mode, themes};

/// The app's [`SettingsStore`].
pub struct AppSettings(RefCell<Prefs>);

#[cfg(not(target_arch = "wasm32"))]
/// What the start had to do with the settings file, for the start's notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsProblem {
    /// A broken file was moved aside to this path; the defaults apply.
    Kept(PathBuf),
    /// The file can't be read (and wasn't moved); the defaults apply for now.
    Unreadable,
}

#[cfg(not(target_arch = "wasm32"))]
/// The start's settings problem, if any (set once, when the settings are first opened).
static PROBLEM: OnceLock<Option<SettingsProblem>> = OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
/// The settings problem the start met, if any.
pub fn start_problem() -> Option<&'static SettingsProblem> {
    PROBLEM.get().and_then(Option::as_ref)
}

thread_local! {
    /// The settings the desktop launch opened before the app starts, for the app to take instead of reading the file
    /// again. Both run on the UI thread.
    static OPENED_AT_LAUNCH: RefCell<Option<AppSettings>> = const { RefCell::new(None) };
}

/// Keeps `settings` for the app's first screen to take ([`take_or_open`]); the desktop launch does so.
#[cfg(all(feature = "desktop", not(target_os = "android")))]
pub fn keep_for_app(settings: AppSettings) {
    OPENED_AT_LAUNCH.with(|slot| *slot.borrow_mut() = Some(settings));
}

/// The settings the launch kept, else the settings opened now (a launch that opened none, as on Android).
pub fn take_or_open() -> AppSettings {
    OPENED_AT_LAUNCH
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_else(AppSettings::open)
}

impl AppSettings {
    /// This install's settings.
    pub fn open() -> Self {
        let mut prefs = open_prefs();
        if carry_over_wanted(&prefs) {
            log_carry_over(&legacy::carry_over(&mut prefs, settings_to_carry(), &known));
        }
        Self(RefCell::new(prefs))
    }
}

/// Whether the Python app's settings are still to be carried over. Not when the file couldn't be read at this start:
/// the carry-over would then save over values chosen since.
#[cfg(not(target_arch = "wasm32"))]
fn carry_over_wanted(prefs: &Prefs) -> bool {
    start_problem() != Some(&SettingsProblem::Unreadable) && legacy::wanted(prefs)
}

/// The Python app's settings to carry over at this start.
#[cfg(not(target_arch = "wasm32"))]
fn settings_to_carry() -> legacy::Found {
    unless_kept_aside(start_problem(), python_settings)
}

#[cfg(target_arch = "wasm32")]
fn settings_to_carry() -> legacy::Found {
    python_settings()
}

/// `python`'s settings, or none after a broken file was moved aside: the carry-over's marker went with that file, the
/// notice says the defaults apply, and finding none marks the carry-over done again.
#[cfg(not(target_arch = "wasm32"))]
fn unless_kept_aside(problem: Option<&SettingsProblem>, python: impl FnOnce() -> legacy::Found) -> legacy::Found {
    match problem {
        Some(SettingsProblem::Kept(_)) => Ok(None),
        _ => python(),
    }
}

#[cfg(target_arch = "wasm32")]
fn carry_over_wanted(prefs: &Prefs) -> bool {
    legacy::wanted(prefs)
}

impl SettingsStore for AppSettings {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.0.borrow_mut().set(key, value)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn open_prefs() -> Prefs {
    let path = match timtapper_paths::data_dir() {
        Ok(dir) => dir.path().join("settings.json"),
        Err(e) => {
            tracing::error!(error = %e, "no data folder: settings kept in the temporary folder");
            std::env::temp_dir().join("timtapper-settings.json")
        }
    };
    let (prefs, problem) = open_at(&path);
    PROBLEM.get_or_init(|| problem);
    prefs
}

/// Opens the settings at `path`. A broken file is moved aside and the defaults apply; one that can't be read right
/// now is tried again a few times, then the defaults apply without touching it (its saves re-read it).
#[cfg(not(target_arch = "wasm32"))]
fn open_at(path: &std::path::Path) -> (Prefs, Option<SettingsProblem>) {
    match open_retrying(path) {
        Ok(prefs) => (prefs, None),
        Err(OpenError::Corrupt(why)) => {
            tracing::warn!(error = %why, "settings unreadable, starting over");
            match keep_aside(path) {
                Ok(kept) => (Prefs::empty(path), Some(SettingsProblem::Kept(kept))),
                Err(err) => {
                    tracing::error!(error = %err, "the unreadable settings couldn't be moved: the next save tries again");
                    (Prefs::empty(path), Some(SettingsProblem::Unreadable))
                }
            }
        }
        Err(OpenError::Unreadable(why)) => {
            tracing::error!(error = %why, "settings can't be read: the defaults apply until the next start");
            (Prefs::empty(path), Some(SettingsProblem::Unreadable))
        }
    }
}

/// How many times a settings file that can't be read is tried at the start, and the wait between two tries (a file
/// another program holds for a moment is then read).
#[cfg(not(target_arch = "wasm32"))]
const READ_TRIES: u32 = 3;
#[cfg(not(target_arch = "wasm32"))]
const READ_WAIT: std::time::Duration = std::time::Duration::from_millis(100);

#[cfg(not(target_arch = "wasm32"))]
fn open_retrying(path: &std::path::Path) -> Result<Prefs, OpenError> {
    let mut attempt = Prefs::open(path);
    for _ in 1..READ_TRIES {
        if !matches!(attempt, Err(OpenError::Unreadable(_))) {
            break;
        }
        std::thread::sleep(READ_WAIT);
        attempt = Prefs::open(path);
    }
    attempt
}

#[cfg(target_arch = "wasm32")]
fn open_prefs() -> Prefs {
    Prefs::open().unwrap_or_else(|e| {
        tracing::warn!(error = %e, "browser storage unavailable: settings last only for this visit");
        Prefs
    })
}

/// Whether this app knows `value` for the setting `key`: a language, theme or mode it offers.
fn known(key: &str, value: &str) -> bool {
    match key {
        timtapper_prefs::LANGUAGE => timtapper_i18n::Lang::from_code(value).is_some(),
        timtapper_prefs::THEME => themes().iter().any(|theme| theme.key == value),
        timtapper_prefs::THEME_MODE => Mode::ALL.iter().any(|mode| mode.key() == value),
        _ => false,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn python_settings() -> legacy::Found {
    timtapper_paths::python_settings().map_or(Ok(None), |path| legacy::read_file(&path))
}

#[cfg(target_arch = "wasm32")]
fn python_settings() -> legacy::Found {
    legacy::read_web()
}

fn log_carry_over(outcome: &CarryOver) {
    match outcome {
        CarryOver::AlreadyDone => {}
        CarryOver::NoStore => tracing::info!("no settings from the Python app to carry over"),
        CarryOver::Unreadable(why) => {
            tracing::info!(error = %why, "the Python app's settings could not be read: none carried over");
        }
        CarryOver::Carried { saved, skipped } => {
            for (key, value) in skipped {
                tracing::warn!(
                    key,
                    value,
                    "a setting from the Python app this version doesn't know: skipped"
                );
            }
            tracing::info!(?saved, "settings carried over from the Python app");
        }
        CarryOver::SaveFailed(why) => {
            tracing::error!(error = %why, "the Python app's settings could not be saved: tried again next start");
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::{SettingsProblem, open_at, unless_kept_aside};

    #[test]
    fn a_broken_settings_file_is_moved_aside_and_named() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("settings.json");
        std::fs::write(&path, b"{ not json").expect("write");
        let (prefs, problem) = open_at(&path);
        let kept = dir.path().join("settings.unreadable.json");
        assert_eq!(problem, Some(SettingsProblem::Kept(kept.clone())));
        assert_eq!(std::fs::read(&kept).expect("kept"), b"{ not json");
        assert!(
            !path.exists(),
            "moved, not copied: the next save can't find it broken again"
        );
        assert_eq!(prefs.get("theme"), None);
    }

    #[test]
    fn a_settings_file_that_cannot_be_read_is_not_moved() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("settings.json");
        // a folder where the file should be: it can't be read as settings, and it is not broken
        std::fs::create_dir(&path).expect("folder");
        let (_, problem) = open_at(&path);
        assert_eq!(problem, Some(SettingsProblem::Unreadable));
        assert!(path.is_dir());
        assert!(!dir.path().join("settings.unreadable.json").exists());
    }

    #[test]
    fn the_python_settings_do_not_come_back_after_a_broken_file_was_kept() {
        let python = || Ok(Some(std::collections::BTreeMap::new()));
        let kept = SettingsProblem::Kept("settings.unreadable.json".into());
        assert_eq!(unless_kept_aside(Some(&kept), python), Ok(None));
        assert_eq!(unless_kept_aside(None, python), python());
    }

    #[test]
    fn nothing_to_keep_when_there_is_no_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (_, problem) = open_at(&dir.path().join("settings.json"));
        assert_eq!(problem, None);
    }
}
