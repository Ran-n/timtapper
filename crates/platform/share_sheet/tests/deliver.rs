/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 00:16:51.399141
+ Revised: 	2026/12/07 00:16:51.399141
*/

//! `deliver` in a driven build: every file is recorded, with its bytes, in order, and a recorded share counts as
//! saved. The real hand-over (a dialog, a share sheet, a download) needs a person, so the rendered tests cover it.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use timtapper_share_sheet::{
    Delivery, Handover, ShareError, SharedFile, deliver, real, set_handover, shared, shared_bytes,
};

/// Runs a future that never waits (a recorded share), to its end.
fn finish<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a recorded share never waits"),
    }
}

fn file<'a>(name: &'a str, bytes: &'a [u8]) -> SharedFile<'a> {
    SharedFile {
        name,
        mime: "image/png",
        bytes,
    }
}

#[test]
fn shared_files_are_recorded_in_order_with_their_bytes() {
    assert!(!real(), "a driven build records from the start");
    assert_eq!(
        finish(deliver(file("a.png", b"first"))).expect("recorded"),
        Delivery::Saved
    );
    assert_eq!(
        finish(deliver(file("b.json", b"second!"))).expect("recorded"),
        Delivery::Saved
    );
    assert_eq!(shared(), vec![("a.png".to_owned(), 5), ("b.json".to_owned(), 7)]);
    assert_eq!(shared_bytes(1).as_deref(), Some(&b"second!"[..]));
    assert_eq!(shared_bytes(2), None);
}

#[test]
fn a_test_can_turn_the_real_handover_back_on_and_off() {
    set_handover(Handover::Real);
    assert!(real());
    set_handover(Handover::Recorded);
    assert!(!real());
}

#[test]
fn a_share_error_names_the_file_and_why() {
    let err = ShareError {
        name: "card.png".into(),
        reason: "the disk is full".into(),
    };
    assert_eq!(err.to_string(), "could not share card.png: the disk is full");
}
