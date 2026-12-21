/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 19:51:10.524267
+ Revised: 	2026/12/21 21:22:29.550312
*/

//! Whether the app counts as in front, as a driven build's tests say it is (feature `test-driver`), instead of the
//! page's own answer: a rendered test has no way to put another window in front of the app.

#[cfg(feature = "test-driver")]
use std::sync::atomic::{AtomicU8, Ordering};

// process-wide, so the answer a test sets holds wherever the live check asks
#[cfg(feature = "test-driver")]
static FRONT: AtomicU8 = AtomicU8::new(NO_ANSWER);
#[cfg(feature = "test-driver")]
const NO_ANSWER: u8 = 0;
#[cfg(feature = "test-driver")]
const NOT_FRONT: u8 = 1;
#[cfg(feature = "test-driver")]
const FRONT_ANSWER: u8 = 2;

/// The answer a test gave, if it gave one.
#[cfg(feature = "test-driver")]
#[must_use]
pub fn forced() -> Option<bool> {
    match FRONT.load(Ordering::SeqCst) {
        NOT_FRONT => Some(false),
        FRONT_ANSWER => Some(true),
        _ => None,
    }
}

/// Makes the app count as in front (`true`) or not (`false`), or asks the page again (`None`).
#[cfg(feature = "test-driver")]
pub fn set_front(front: Option<bool>) {
    let value = match front {
        Some(false) => NOT_FRONT,
        Some(true) => FRONT_ANSWER,
        None => NO_ANSWER,
    };
    FRONT.store(value, Ordering::SeqCst);
}

/// Without the driver there is never an answer from the test.
#[cfg(not(feature = "test-driver"))]
#[must_use]
pub fn forced() -> Option<bool> {
    None
}
