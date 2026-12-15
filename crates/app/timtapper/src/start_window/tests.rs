/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.646314
+ Revised: 	2026/12/15 12:49:58.280273
*/

//! The window's one reveal: the page's signal and the fallback timer both ask, and only the first one uncloaks.

use std::sync::atomic::AtomicBool;

use super::{claim_reveal, retry_once, wait_unless_cancelled};

#[test]
fn the_first_reveal_claims_it_and_later_ones_do_nothing() {
    let cloaked = AtomicBool::new(true);
    assert!(claim_reveal(&cloaked), "the first asker shows the window");
    assert!(!claim_reveal(&cloaked), "the second finds it shown already");
}

#[test]
fn a_window_not_cloaked_is_never_claimed() {
    let cloaked = AtomicBool::new(false);
    assert!(!claim_reveal(&cloaked));
}

#[test]
fn a_cancelled_wait_gives_up_before_sleeping_and_a_finished_one_reports_it_passed() {
    // no wall-clock bound: a cancelled wait returns before its first sleep, so a 60 s wait would only fail by taking
    // a minute, which this test would then show as a hang rather than a failure
    let cancel = AtomicBool::new(true);
    assert!(!wait_unless_cancelled(&cancel, std::time::Duration::from_mins(1)));
    assert!(wait_unless_cancelled(
        &AtomicBool::new(false),
        std::time::Duration::ZERO
    ));
}

#[test]
fn a_refused_uncloak_is_tried_once_more_and_no_more() {
    let mut calls = 0;
    let result = retry_once(|| {
        calls += 1;
        if calls == 1 { Err(-1) } else { Ok(()) }
    });
    assert_eq!((result, calls), (Ok(()), 2), "the second attempt succeeds");
    let mut calls = 0;
    let result: Result<(), i32> = retry_once(|| {
        calls += 1;
        Err(calls)
    });
    assert_eq!(
        (result, calls),
        (Err(2), 2),
        "the last failure is the result, after two attempts"
    );
}
