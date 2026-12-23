/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 03:25:37.635285
+ Revised: 	2026/12/23 15:00:25.207380
*/

//! The live follower's decisions (item 52), as plain steps: what is read and when, and what is posted. The component
//! only runs `Follower::step` and waits for the wait it returns. The clock, the port and the screens' side effects
//! come in as values, so the timing is tested with a fake clock and a fake port (`driver/tests.rs`).

use std::rc::Rc;

use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::LocalFuture;

use crate::port::{ImportAnswer, LiveNotices, LiveUpdate, TcgPlusPort, TcgRow};
use crate::schedule::{IDLE, Schedule};

#[cfg(test)]
mod cadence_tests;
#[cfg(test)]
mod fake_port;
#[cfg(test)]
mod fakes;
#[cfg(test)]
mod read_tests;

/// The time and the date, as the follower reads them.
pub(crate) trait Clock {
    /// The time now, in unix seconds.
    fn now(&self) -> i64;
    /// Today's date, local (`YYYY-MM-DD`).
    fn today(&self) -> String;
}

/// A live update as the person sees it: the in-app line, and the system notice's channel and title.
pub(crate) struct Note {
    /// The line in the app.
    pub(crate) text: String,
    /// The notification channel's name.
    pub(crate) channel: String,
    /// The notification's title.
    pub(crate) title: String,
}

/// What the follower changes on screen and in the store, and what it shows the person.
pub(crate) trait Surface {
    /// The stored events being followed on `today` (their stored ids).
    fn running(&self, today: &str) -> Vec<i64>;
    /// Publishes the events being followed (the event screens show it).
    fn publish(&self, following: Vec<i64>);
    /// The stored events changed: the screens read them again.
    fn refresh(&self);
    /// Says that event `title` was imported.
    fn imported(&self, title: &str);
    /// Says that a hand-made event of the day may be the imported one, and asks.
    fn asked(&self);
    /// The in-app and system sentences of a live update.
    fn note(&self, update: &LiveUpdate) -> Note;
    /// Shows an in-app line.
    fn show(&self, text: &str);
    /// Whether the person is looking at the app.
    fn in_front(&self) -> LocalFuture<bool>;
}

/// The follower's state between steps: the port it reads, the surface it changes, the clock it reads, and what it has
/// checked so far.
pub(crate) struct Follower<S, C> {
    port: Rc<dyn TcgPlusPort>,
    surface: S,
    clock: C,
    schedule: Schedule,
    permitted: bool,
}

impl<S: Surface, C: Clock> Follower<S, C> {
    /// A follower that has checked nothing yet: its first step reads the entered events at once.
    pub(crate) fn new(port: Rc<dyn TcgPlusPort>, surface: S, clock: C) -> Self {
        Self {
            port,
            surface,
            clock,
            schedule: Schedule::default(),
            permitted: false,
        }
    }

    /// An event screen was opened: the followed events are checked again now, or as soon as the floor between two checks
    /// allows.
    pub(crate) fn hurry(&mut self) {
        self.schedule.hurry();
    }

    /// One step: the checks due now, then the wait until the next one is due. Nothing is read while signed out.
    pub(crate) async fn step(&mut self) -> std::time::Duration {
        if !self.port.signed_in() {
            self.surface.publish(Vec::new());
            return IDLE;
        }
        let now = self.clock.now();
        let running = self.tick(now).await;
        self.permit(&running);
        let wait = self.schedule.next_wait(now, &running);
        self.surface.publish(running);
        wait
    }

    /// The entered events when due, then every running event that is due. Returns the events running today.
    async fn tick(&mut self, now: i64) -> Vec<i64> {
        if self.schedule.entered_due(now) {
            self.entered_check().await;
            self.schedule.entered_checked(now);
        }
        let running = self.surface.running(&self.clock.today());
        for event in running.iter().copied() {
            if self.schedule.live_due(event, now) {
                self.live_check(event).await;
            }
        }
        running
    }

    /// Asks for the system's notice permission once, when an event is first followed.
    fn permit(&mut self, running: &[i64]) {
        if !self.permitted && !running.is_empty() && self.port.live_notices() {
            self.port.set_live_notices(LiveNotices::On);
            self.permitted = true;
        }
    }

    /// Reads the entered events and imports those starting today that aren't stored yet (once each per session when
    /// asked). A refused read is logged and read again when it is next due.
    async fn entered_check(&mut self) {
        let rows = match self.port.entered_today().await {
            Ok(rows) => rows,
            Err(reason) => {
                tracing::warn!(?reason, "TCG+ entered events not read; trying again later");
                return;
            }
        };
        let fresh: Vec<TcgRow> = rows
            .into_iter()
            .filter(|row| row.stored.is_none() && !self.schedule.was_asked(row.tcg_id))
            .collect();
        for row in &fresh {
            self.import_found(row).await;
        }
    }

    /// Imports one event of today: stored (noted), or asked about (noted once) when a hand-made event may be it.
    async fn import_found(&mut self, row: &TcgRow) {
        match self.port.import_one(row.tcg_id).await {
            Ok(ImportAnswer::Stored(_)) => {
                self.surface.refresh();
                self.surface.imported(&row.title);
            }
            Ok(ImportAnswer::Ask(_)) => {
                self.schedule.asked(row.tcg_id);
                self.surface.asked();
            }
            Err(reason) => tracing::warn!(?reason, "TCG+ event of today not imported"),
        }
    }

    /// One live check of a running event: its new rounds and end are posted; a failed check is tried again at the next
    /// due time (the owner paces every call).
    async fn live_check(&mut self, event: i64) {
        match self.port.live_check(event).await {
            Ok(updates) => {
                self.surface.refresh();
                let ended = updates.iter().any(|update| matches!(update, LiveUpdate::Ended { .. }));
                self.post(&updates).await;
                if ended {
                    self.schedule.live_ended(event);
                } else {
                    self.schedule.live_checked(event, self.clock.now());
                }
            }
            // the sign-in is gone: the next step sees it, and nothing is called
            Err(ImportReason::SignedOut) => {}
            Err(reason) => {
                tracing::warn!(?reason, "TCG+ live check failed; trying again");
                self.schedule.live_checked(event, self.clock.now());
            }
        }
    }

    /// Posts the updates when the live notices are on: always in the app, and as a system notification only when the
    /// person isn't looking at the app (in another app, or another window in front), so a notice never shows twice.
    async fn post(&self, updates: &[LiveUpdate]) {
        if !self.port.live_notices() || updates.is_empty() {
            return;
        }
        let looking = self.surface.in_front().await;
        for update in updates {
            let note = self.surface.note(update);
            if !looking {
                self.port.system_notice(&note.channel, &note.title, &note.text);
            }
            self.surface.show(&note.text);
        }
    }
}
