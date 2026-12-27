/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.366145
+ Revised: 	2026/12/27 14:04:00.048150
*/

//! The in-app updater, wired into the app: it keeps the screens' [`UpdateState`] current and does what Settings
//! and the banner ask, over `timtapper-updater`. The network and disk work runs on its own named threads
//! ([`work`]); this module holds the state, the schedule and the remembered settings.
//!
//! Schedule: a check two seconds after every start, then every hour while the app stays open, a quarter of an hour after
//! a failed one ([`schedule`]); turning the automatic check off or on starts it again. Data written by a newer version
//! ([`data_not_opened`]), or that won't open for another reason, makes it check at once, whatever the setting, the skipped version or a hidden banner.
//! Under the test driver nothing runs on its own.

mod actions;
mod fetch;
mod place;
mod schedule;
mod shown;
#[cfg(test)]
mod tests;
mod tidy;
mod watch;
mod work;

use std::cell::{Cell, RefCell};
use std::fmt::Display;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_lifecycle::Wakeup;
use timtapper_ui_shared::{SettingsStore, UpdateActions, UpdateError, UpdateState, UpdateStatus, UpdateTask, Updates};
use timtapper_updater::check::{Offer, Status};
use timtapper_updater::target::{self, Target, VERSION};

use self::schedule::Ended;
use self::work::Installed;

const AUTOMATIC: &str = "update_check_automatically";
const LAST_CHECK: &str = "update_last_check";
const SKIPPED: &str = "update_skipped_version";

static NEWER_DATA: AtomicBool = AtomicBool::new(false);
static NEWER_DATA_WAKE: OnceLock<Arc<Wakeup>> = OnceLock::new();

/// Says this copy can't open the data, most often because a newer version wrote it: the updater checks at once, since
/// Settings can't be reached and an update may be what opens it. The watch thread
/// is woken, so it looks at the flag now, not on a poll.
pub fn data_not_opened() {
    NEWER_DATA.store(true, Ordering::SeqCst);
    newer_data_wakeup().wake();
}

/// The wake-up the newer-data watch sleeps on, shared by the store's ring and the watch.
fn newer_data_wakeup() -> Arc<Wakeup> {
    Arc::clone(NEWER_DATA_WAKE.get_or_init(Wakeup::new))
}

/// The updater's state and actions, provided to every screen.
pub fn use_updater(settings: Rc<dyn SettingsStore>) -> Updates {
    let updates = use_hook(|| {
        let target = target::release_target();
        let state = Signal::new(initial_state(target, settings.as_ref()));
        let inner = Rc::new(Inner {
            state,
            settings,
            target,
            offers: RefCell::default(),
            cancel: RefCell::default(),
            exe: RefCell::default(),
            watching: Cell::new(false),
            timer: RefCell::default(),
            failures: Cell::new(0),
            running: Cell::new(None),
            started: Cell::new(0),
        });
        if updates_itself(target) {
            tidy::tidy_in_background();
            schedule::start(&Handle(Rc::clone(&inner)));
            shown::watch(Handle(Rc::clone(&inner)));
        }
        Updates {
            state,
            actions: Rc::new(Handle(inner)),
        }
    });
    use_context_provider(|| updates.clone());
    updates
}

/// Whether this copy looks for updates and installs them: not a build from source, nor one something else updates
/// (Google Play's). Without this nothing starts: no tidy-up, no schedule and no watch for newer data.
fn updates_itself(target: Option<Target>) -> bool {
    target.is_some_and(|target| target.update_asset().is_some())
}

fn initial_state(target: Option<Target>, settings: &dyn SettingsStore) -> UpdateState {
    UpdateState {
        version: VERSION.into(),
        status: match target {
            None => UpdateStatus::SourceBuild,
            Some(Target::AndroidPlay) => UpdateStatus::GooglePlay,
            Some(_) => UpdateStatus::NotChecked,
        },
        task: UpdateTask::Idle,
        automatic: automatic(settings),
        hidden: None,
        newer_data: false,
        error: None,
    }
}

/// The version the person skipped, unless this copy met data it can't open: then no version is skipped.
fn skipped_version(state: &UpdateState, settings: &dyn SettingsStore) -> Option<semver::Version> {
    if state.newer_data {
        return None;
    }
    remembered(settings, SKIPPED)
}

/// The automatic check's setting: on unless turned off; always off under the test driver.
fn automatic(settings: &dyn SettingsStore) -> bool {
    !cfg!(feature = "test-driver") && settings.get(AUTOMATIC).as_deref() != Some("0")
}

struct Inner {
    state: Signal<UpdateState>,
    settings: Rc<dyn SettingsStore>,
    target: Option<Target>,
    /// The offers of the last check that verify, newest first: the first is offered, the rest are the fallbacks.
    offers: RefCell<Vec<Offer>>,
    cancel: RefCell<Option<Arc<AtomicBool>>>,
    /// The program as it was found before an update replaced it, to start again.
    exe: RefCell<Option<std::path::PathBuf>>,
    /// Whether the watch for newer data has started (it starts once, with the first schedule).
    watching: Cell<bool>,
    /// The one timer waiting for the next check; replacing it ends the older timer.
    timer: RefCell<Option<schedule::Timer>>,
    /// How many checks in a row have failed.
    failures: Cell<u32>,
    /// The check that is running: its number and why. Only the newest one's answer counts.
    running: Cell<Option<(u64, Why)>>,
    /// How many checks have started.
    started: Cell<u64>,
}

/// The actions' handle: cheap to clone into tasks.
#[derive(Clone)]
pub(crate) struct Handle(Rc<Inner>);

/// Why a check runs: a person asked, the schedule, or newer data (skips nothing). Only the schedule's failure isn't
/// shown: nobody waits for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Why {
    Asked,
    Scheduled,
    NewerData,
}

/// Whether the check that is `running` answers one asked for as `why`: the schedule takes any answer, and a second press
/// takes the first one's. Newer data met, or a press while the schedule's check runs, asks again: what may be skipped,
/// or whether a failure is shown, is no longer the same.
fn answered_by(running: Option<Why>, why: Why) -> bool {
    running.is_some_and(|running| why == Why::Scheduled || running == why)
}

/// The state after a check that failed: an offer already known stays, and the failure is shown unless only the schedule
/// asked.
fn check_failed(state: &mut UpdateState, reasons: Vec<(String, String)>, why: Why) {
    if !matches!(state.status, UpdateStatus::Available { .. }) {
        state.status = UpdateStatus::Failed {
            reasons: reasons.clone(),
        };
    }
    if why != Why::Scheduled {
        state.error = Some(UpdateError::Check { reasons });
    }
}

impl Handle {
    fn remember(&self, key: &str, value: &str) {
        if let Err(err) = self.0.settings.set(key, value) {
            tracing::warn!(target: "timtapper::update", %err, key, "an update setting wasn't saved");
        }
    }

    /// Changes the shared state. The signal belongs to the app's root, so a write fails only if the app is closing: it
    /// is then logged, not a panic in a task still finishing.
    fn set_state(&self, change: impl FnOnce(&mut UpdateState)) {
        let mut state = self.0.state;
        match state.try_write() {
            Ok(mut current) => change(&mut current),
            Err(err) => tracing::error!(target: "timtapper::update", %err, "the update state couldn't be changed"),
        }
    }

    /// Asks the forges and shows what they said, unless a check already running answers this one.
    pub(crate) fn check(&self, why: Why) {
        if !answered_by(self.0.running.get().map(|(_, running)| running), why) {
            self.start_check(why);
        }
    }

    /// Asks the forges now; a check still running no longer counts.
    fn start_check(&self, why: Why) {
        let Some(target) = self.0.target.filter(|target| updates_itself(Some(*target))) else {
            return;
        };
        self.set_state(|s| {
            s.newer_data |= why == Why::NewerData;
            if !matches!(s.status, UpdateStatus::Available { .. }) {
                s.status = UpdateStatus::Checking;
            }
            if why != Why::Scheduled {
                s.error = None;
            }
        });
        let skipped = skipped_version(&self.0.state.peek(), self.0.settings.as_ref());
        let number = self.0.started.get().wrapping_add(1);
        self.0.started.set(number);
        self.0.running.set(Some((number, why)));
        let handle = self.clone();
        // spawn_forever, not spawn: the check Settings asked for must still land when Settings is left
        spawn_forever(async move {
            let status = work::check(target, skipped).await;
            if handle.0.running.get().is_some_and(|(newest, _)| newest == number) {
                handle.0.running.set(None);
                handle.checked(status, why);
            }
        });
    }

    fn checked(&self, status: Status, why: Why) {
        let now = timtapper_clock::now_unix();
        let at = timtapper_clock::local_time_hm(now);
        if let Status::Failed(reasons) = status {
            tracing::warn!(target: "timtapper::update", ?reasons, "the update check failed");
            self.set_state(|s| check_failed(s, reasons, why));
            let failures = self.0.failures.get().saturating_add(1);
            self.0.failures.set(failures);
            schedule::after(self, Ended::Failed(failures));
            return;
        }
        self.0.failures.set(0);
        let ended = if matches!(status, Status::NoBuild(_)) {
            Ended::NoBuild
        } else {
            Ended::Answered
        };
        self.remember(LAST_CHECK, &now.to_string());
        tracing::info!(target: "timtapper::update", ?status, "the update check finished");
        let shown = self.shown_status(status, at);
        self.set_state(|s| {
            if why == Why::NewerData {
                s.hidden = None;
            }
            s.status = shown;
            if matches!(s.error, Some(UpdateError::Check { .. })) {
                s.error = None;
            }
        });
        schedule::after(self, ended);
    }

    fn shown_status(&self, status: Status, at: String) -> UpdateStatus {
        self.0.offers.borrow_mut().clear();
        match status {
            Status::SourceBuild => UpdateStatus::SourceBuild,
            // `check` never asks for such a copy: the state it opened with stays
            Status::UpdatedElsewhere => initial_state(self.0.target, self.0.settings.as_ref()).status,
            Status::UpToDate => UpdateStatus::UpToDate { at },
            Status::NoBuild(version) => UpdateStatus::NoBuild {
                version: version.to_string(),
            },
            // newer data asks with nothing skipped, so this is a skip the person chose
            Status::Skipped(version) => UpdateStatus::Skipped {
                version: version.to_string(),
                at,
            },
            Status::Available(offers) => {
                let version = offers
                    .first()
                    .map_or_else(String::new, |offer| offer.release.version.to_string());
                *self.0.offers.borrow_mut() = offers;
                UpdateStatus::Available { version, at }
            }
            Status::Failed(reasons) => UpdateStatus::Failed { reasons },
        }
    }

    fn installed(&self, outcome: Result<Option<Installed>, UpdateError>, version: String) {
        *self.0.cancel.borrow_mut() = None;
        match outcome {
            Ok(None) => {
                // cancelled by the person: back to the offer, with nothing to say
                tracing::info!(target: "timtapper::update", version, "update download cancelled");
                self.set_state(|s| s.task = UpdateTask::Idle);
            }
            Ok(Some(Installed::Replaced(exe))) => {
                tracing::info!(target: "timtapper::update", version, "update installed");
                *self.0.exe.borrow_mut() = Some(exe);
                self.set_state(|s| s.task = UpdateTask::Installed { version });
                self.restart_now(); // nothing in the app is ever mid-way: edits are saved as they are made
            }
            Ok(Some(Installed::HandedOver)) => self.set_state(|s| s.task = UpdateTask::HandedOver { version }),
            Err(error) => {
                tracing::error!(target: "timtapper::update", ?error, "update not installed");
                self.set_state(|s| {
                    s.task = UpdateTask::Idle;
                    s.error = Some(error);
                });
            }
        }
    }
}

/// Whether newer data was met since the last look (and forgets it).
pub(crate) fn take_newer_data() -> bool {
    NEWER_DATA.swap(false, Ordering::SeqCst)
}

/// A remembered update setting read as `T`. Nothing saved (or the empty value a cleared setting holds) is `None`
/// without a word; a value that doesn't parse is logged and read as `None`, so the default applies.
pub(crate) fn remembered<T>(settings: &dyn SettingsStore, key: &str) -> Option<T>
where
    T: FromStr,
    T::Err: Display,
{
    let text = settings.get(key).filter(|text| !text.is_empty())?;
    match text.parse() {
        Ok(value) => Some(value),
        Err(err) => {
            tracing::warn!(target: "timtapper::update", %err, key, "a remembered update setting isn't readable: ignored");
            None
        }
    }
}
