/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 03:25:38.450166
+ Revised: 	2026/12/25 00:04:30.867620
*/

//! The follower's reads and questions with a fake clock: the start-up import, the once-per-session question, the
//! sign-in gone, and the system notice permission.

use timtapper_tcg_import::ImportReason;

use super::fakes::{rig, row};
use crate::port::{ImportAnswer, MergeQuestion};
use crate::schedule::IDLE;

#[test]
fn an_event_of_today_found_at_start_up_is_imported_and_announced() {
    let mut rig = rig();
    rig.port.entered.borrow_mut().push_back(Ok(vec![row(9001)]));
    rig.port.imports.borrow_mut().push_back(Ok(ImportAnswer::Stored(3)));
    rig.follower_step();
    assert_eq!(*rig.port.import_calls.borrow(), vec![9001]);
    assert_eq!(*rig.screen.imported.borrow(), vec!["Store Tournament".to_owned()]);
    assert!(rig.screen.refreshes.get() >= 1);
}

#[test]
fn a_hand_made_twin_is_asked_about_once_per_session() {
    let mut rig = rig();
    let question = ImportAnswer::Ask(MergeQuestion {
        tcg_id: 9001,
        candidates: Vec::new(),
    });
    rig.port.entered.borrow_mut().push_back(Ok(vec![row(9001)]));
    rig.port.entered.borrow_mut().push_back(Ok(vec![row(9001)]));
    rig.port.imports.borrow_mut().push_back(Ok(question));
    rig.run_for(16);
    assert_eq!(
        *rig.port.import_calls.borrow(),
        vec![9001],
        "the second read doesn't ask again"
    );
    assert_eq!(rig.screen.asked.get(), 1);
}

#[test]
fn nothing_is_read_while_signed_out() {
    let mut rig = rig();
    rig.port.signed.set(false);
    *rig.screen.running.borrow_mut() = vec![7];
    let wait = rig.follower_step();
    assert_eq!(wait, IDLE);
    assert!(rig.port.entered_at.borrow().is_empty());
    assert!(rig.port.live_at.borrow().is_empty());
    assert_eq!(*rig.screen.published.borrow(), vec![Vec::<i64>::new()]);
}

#[test]
fn an_expired_sign_in_stops_the_calls_until_the_next_sign_in() {
    let mut rig = rig();
    *rig.screen.running.borrow_mut() = vec![7];
    rig.port.live.borrow_mut().push_back(Err(ImportReason::SignedOut));
    rig.run_for(10);
    assert_eq!(
        rig.port.live_at.borrow().len(),
        1,
        "the refused check, and none after it"
    );
    assert_eq!(rig.follower_step(), IDLE);
    rig.port.expired.set(false);
    rig.follower_step();
    assert_eq!(rig.port.live_at.borrow().len(), 2, "signed in again: followed again");
}

#[test]
fn the_system_notice_permission_is_asked_once_a_running_event_is_followed() {
    let mut rig = rig();
    rig.port.notices.set(true);
    *rig.screen.running.borrow_mut() = vec![7];
    rig.follower_step();
    rig.follower_step();
    assert_eq!(
        rig.port.set_calls.get(),
        1,
        "asked for once, when the first event is followed"
    );
}
