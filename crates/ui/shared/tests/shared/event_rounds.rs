/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 00:31:55.864081
+ Revised: 	2026/12/26 02:25:13.491065
*/

//! The Swiss rounds stepped to on an event, as remembered.

use timtapper_prefs::EVENT_SWISS_ROUNDS;
use timtapper_ui_shared::{
    SettingsStore, SteppedRounds, forget_all_rounds, forget_rounds, move_rounds, step_rounds, stepped_rounds,
    test_support::Setup,
};

/// Settings with event 7 (300 players) at 10 rounds and event 8 (16 players) at 5.
fn settings() -> std::rc::Rc<dyn SettingsStore> {
    let settings = Setup::new().settings;
    for (event, players, rounds) in [(7, 300, 10), (8, 16, 5)] {
        step_rounds(settings.as_ref(), SteppedRounds { event, players, rounds });
    }
    settings
}

#[test]
fn each_event_keeps_its_own_for_the_players_it_had() {
    let settings = settings();
    let kept = |event, players| stepped_rounds(settings.as_ref(), event, players);
    assert_eq!((kept(7, 300), kept(8, 16), kept(9, 16)), (Some(10), Some(5), None));
    assert_eq!(kept(8, 64), None, "another count: the rules' number is right again");
    step_rounds(
        settings.as_ref(),
        SteppedRounds {
            event: 7,
            players: 300,
            rounds: 9,
        },
    );
    assert_eq!(
        (kept(7, 300), kept(8, 16)),
        (Some(9), Some(5)),
        "replaced, the other kept"
    );
}

#[test]
fn an_event_that_is_gone_leaves_nothing_for_the_next_with_its_id() {
    let settings = settings();
    forget_rounds(settings.as_ref(), 8);
    assert_eq!(stepped_rounds(settings.as_ref(), 8, 16), None);
    assert_eq!(stepped_rounds(settings.as_ref(), 7, 300), Some(10));
    forget_all_rounds(settings.as_ref());
    assert_eq!(stepped_rounds(settings.as_ref(), 7, 300), None);
}

#[test]
fn a_merge_moves_them_unless_the_event_has_its_own() {
    let settings = settings();
    move_rounds(settings.as_ref(), 8, 9);
    assert_eq!(stepped_rounds(settings.as_ref(), 8, 16), None);
    assert_eq!(stepped_rounds(settings.as_ref(), 9, 16), Some(5));
    move_rounds(settings.as_ref(), 9, 7);
    assert_eq!(stepped_rounds(settings.as_ref(), 7, 300), Some(10), "its own stay");
    assert_eq!(stepped_rounds(settings.as_ref(), 9, 16), None);
}

#[test]
fn what_does_not_read_is_skipped() {
    let settings = Setup::new().settings;
    // 2.9.0 kept `<id>:<players * 100 + rounds>`
    settings
        .set(EVENT_SWISS_ROUNDS, "7:1605;junk;8:16:5;9:16:x;10:1:2:3")
        .expect("kept");
    assert_eq!(stepped_rounds(settings.as_ref(), 8, 16), Some(5));
    for event in [7, 9, 10] {
        assert_eq!(stepped_rounds(settings.as_ref(), event, 16), None, "event {event}");
    }
}
