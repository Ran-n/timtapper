/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 03:25:38.412289
+ Revised: 	2026/12/23 03:25:38.412289
*/

//! The follower's timing with a fake clock: the fifteen-minute and three-minute cadences, the end of a followed event,
//! and a refused read retried at its next due time.

use super::fakes::{START, rig};
use crate::{live::LIVE_EVERY, port::LiveUpdate, schedule::ENTERED_EVERY};
use timtapper_tcg_import::ImportReason;

#[test]
fn the_entered_events_are_read_at_start_up_and_every_fifteen_minutes() {
    let mut rig = rig();
    rig.run_for(16);
    let fifteen = i64::try_from(ENTERED_EVERY.as_secs()).unwrap_or(0);
    assert_eq!(*rig.port.entered_at.borrow(), vec![START, START + fifteen]);
}

#[test]
fn a_running_event_is_checked_every_three_minutes() {
    let mut rig = rig();
    *rig.screen.running.borrow_mut() = vec![7];
    rig.run_for(10);
    let every = i64::try_from(LIVE_EVERY.as_secs()).unwrap_or(0);
    let times: Vec<(i64, i64)> = (0..4).map(|k| (7, START + k * every)).collect();
    assert_eq!(*rig.port.live_at.borrow(), times);
}

#[test]
fn a_followed_event_stops_being_checked_once_its_end_is_told() {
    let mut rig = rig();
    rig.port.notices.set(true);
    *rig.screen.running.borrow_mut() = vec![7];
    rig.port.live.borrow_mut().push_back(Ok(vec![LiveUpdate::Ended {
        place: 1,
        players: Some(8),
    }]));
    rig.run_for(10);
    assert_eq!(*rig.port.live_at.borrow(), vec![(7, START)], "the end ends the checks");
    assert_eq!(*rig.screen.shown.borrow(), vec!["a notice".to_owned()]);
    assert_eq!(
        rig.port.system.borrow().len(),
        1,
        "outside the app the notice is also a system one"
    );
}

#[test]
fn a_refused_live_check_is_tried_again_three_minutes_later() {
    let mut rig = rig();
    *rig.screen.running.borrow_mut() = vec![7];
    rig.port.live.borrow_mut().push_back(Err(ImportReason::Network));
    rig.run_for(7);
    let every = i64::try_from(LIVE_EVERY.as_secs()).unwrap_or(0);
    let times: Vec<(i64, i64)> = (0..3).map(|k| (7, START + k * every)).collect();
    assert_eq!(*rig.port.live_at.borrow(), times);
}

#[test]
fn a_refused_entered_read_is_read_again_when_next_due() {
    let mut rig = rig();
    rig.port.entered.borrow_mut().push_back(Err(ImportReason::Network));
    rig.run_for(16);
    let fifteen = i64::try_from(ENTERED_EVERY.as_secs()).unwrap_or(0);
    assert_eq!(*rig.port.entered_at.borrow(), vec![START, START + fifteen]);
}
