/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 01:46:20.867213
+ Revised: 	2026/12/27 06:08:11.188967
*/

//! The past events read again by themselves: one per step, the one just opened first, and put off when
//! TCG+ can't be reached.

use super::fakes::{START, rig};
use crate::hold::Hold;
use timtapper_tcg_import::ImportReason;

#[test]
fn past_events_are_read_one_per_step() {
    let mut rig = rig();
    *rig.screen.stale.borrow_mut() = vec![3, 4];
    rig.run_for(20);
    assert_eq!(*rig.port.read_at.borrow(), vec![(3, START), (4, START + 5)]);
    assert_eq!(rig.screen.refreshes.get(), 2, "the screens show what came in");
}

#[test]
fn the_event_just_opened_is_read_first() {
    let mut rig = rig();
    *rig.screen.stale.borrow_mut() = vec![3, 4];
    rig.follower.opened(9);
    rig.follower_step();
    assert_eq!(*rig.port.read_at.borrow(), vec![(9, START)]);
}

#[test]
fn an_unreachable_tcg_plus_puts_the_reads_off_and_a_refused_event_does_not() {
    let mut rig = rig();
    *rig.screen.stale.borrow_mut() = vec![3, 4];
    rig.port
        .reads
        .borrow_mut()
        .extend([Err(ImportReason::Other), Err(ImportReason::Network)]);
    rig.run_for(10);
    assert_eq!(*rig.port.read_at.borrow(), vec![(3, START), (4, START + 5)]);
    rig.run_for(10);
    assert_eq!(
        rig.port.read_at.borrow().len(),
        3,
        "event 4 is tried again fifteen minutes later"
    );
    assert_eq!(rig.port.read_at.borrow()[2].0, 4);
    rig.run_for(23 * 60);
    assert!(
        rig.port.read_at.borrow().iter().filter(|read| read.0 == 3).count() == 1,
        "a refused event rests a day"
    );
}

#[test]
fn nothing_is_read_while_signed_out() {
    let mut rig = rig();
    rig.port.signed.set(false);
    *rig.screen.stale.borrow_mut() = vec![3];
    rig.run_for(5);
    assert!(rig.port.read_at.borrow().is_empty());
}

#[test]
fn an_event_of_tonight_holds_the_app_only_from_an_hour_before() {
    let mut rig = rig();
    let start = timtapper_clock::unix_of_utc_stamp("2026-12-23 18:00:00").expect("a time");
    rig.clock.now.set(start - 9 * 3600);
    let tonight = crate::port::TcgRow {
        stored: Some(7),
        start: Some("2026-12-23 18:00:00".to_owned()),
        ..super::fakes::row(11)
    };
    rig.port.entered.borrow_mut().push_back(Ok(vec![tonight]));
    *rig.screen.running.borrow_mut() = vec![7];
    rig.follower_step();
    assert_eq!(*rig.screen.held.borrow(), vec![Hold::Rest], "nine hours early");
    rig.clock.now.set(start - 1800);
    rig.follower_step();
    assert_eq!(*rig.screen.held.borrow(), vec![Hold::Rest, Hold::Keep]);
}
