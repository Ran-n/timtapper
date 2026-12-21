/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 19:51:10.363134
+ Revised: 	2026/12/21 22:27:01.508298
*/

//! Driven builds (feature `test-driver`, never in a release): system notices are recorded instead of shown, and the
//! notification permission requests are counted, so a rendered test can read what the app would have posted. A test
//! can turn the real platform path back on (`set_delivery`), to see the Windows toast or the Android notification.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// One system notice as the app posted it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The channel it was posted on (Android's "Live events").
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its text.
    pub body: String,
}

// process-wide atomics, so a switch a test sets holds wherever the notice is sent
static NOTICES: Mutex<Vec<Notice>> = Mutex::new(Vec::new());
static REAL: AtomicBool = AtomicBool::new(false);
static ASKS: AtomicU32 = AtomicU32::new(0);

/// Whether a notice is recorded now (not sent to the platform).
#[must_use]
pub fn recording() -> bool {
    !REAL.load(Ordering::SeqCst)
}

/// Records a notice.
pub fn record(channel: &str, title: &str, body: &str) {
    let notice = Notice {
        channel: channel.to_owned(),
        title: title.to_owned(),
        body: body.to_owned(),
    };
    lock().push(notice);
}

/// Every notice recorded so far, oldest first.
#[must_use]
pub fn notices() -> Vec<Notice> {
    lock().clone()
}

/// Counts one request for the notification permission.
pub fn count_ask() {
    ASKS.fetch_add(1, Ordering::SeqCst);
}

/// How many times the notification permission was asked for.
#[must_use]
pub fn asks() -> u32 {
    ASKS.load(Ordering::SeqCst)
}

/// Where notices go from now on: recorded (the default) or sent to the platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// Recorded for the tests to read (the default).
    Recorded,
    /// Sent to the platform: the Windows toast or the Android notification.
    Real,
}

/// Sends notices to the platform or records them from now on.
pub fn set_delivery(delivery: Delivery) {
    REAL.store(delivery == Delivery::Real, Ordering::SeqCst);
}

/// Forgets the recorded notices and the permission requests, and records again.
pub fn forget() {
    lock().clear();
    ASKS.store(0, Ordering::SeqCst);
    set_delivery(Delivery::Recorded);
}

/// The recorded notices, whatever a panicking holder left behind (a test's record is still read then).
fn lock() -> std::sync::MutexGuard<'static, Vec<Notice>> {
    NOTICES.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
