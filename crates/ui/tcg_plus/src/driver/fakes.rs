/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 03:25:38.155689
+ Revised: 	2026/12/27 06:08:11.109379
*/

//! The follower's test doubles: the screen as the test sees it, and the rig that wires the follower to the fakes. The
//! clock and port are in `fake_port.rs`; the tests in `cadence_tests.rs` and `read_tests.rs` drive a `Rig`.

use std::{
    cell::{Cell, RefCell},
    future::Future,
    pin::pin,
    rc::Rc,
    task::{Context, Poll, Waker},
    time::Duration,
};

use timtapper_ui_shared::LocalFuture;

use super::{
    Follower, Note, Surface,
    fake_port::{FakeClock, FakePort},
};
use crate::hold::Hold;
use crate::port::{LiveUpdate, TcgPlusPort, TcgRow};

/// The start of every fake clock: an arbitrary moment.
pub(super) const START: i64 = 1_000_000;

/// The screens' side as the test sees it: what was published, refreshed, shown and asked.
#[derive(Default)]
pub(super) struct FakeScreen {
    pub(super) running: RefCell<Vec<i64>>,
    pub(super) published: RefCell<Vec<Vec<i64>>>,
    pub(super) refreshes: Cell<u32>,
    pub(super) imported: RefCell<Vec<String>>,
    pub(super) asked: Cell<u32>,
    pub(super) shown: RefCell<Vec<String>>,
    /// The past events due to be read again (one read leaves the list, as a new stamp would).
    pub(super) stale: RefCell<Vec<i64>>,
    /// Whether the app was to be kept running, step by step.
    pub(super) held: RefCell<Vec<Hold>>,
}

impl Surface for Rc<FakeScreen> {
    fn running(&self, _today: &str) -> Vec<i64> {
        self.running.borrow().clone()
    }

    fn stale(&self, _moment: (i64, &str), _since: i64) -> Vec<i64> {
        self.stale.borrow().clone()
    }

    fn stale_when_opened(&self, _event: i64, _now: i64) -> bool {
        true
    }

    fn hold(&self, hold: Hold) {
        self.held.borrow_mut().push(hold);
    }

    fn publish(&self, following: Vec<i64>) {
        self.published.borrow_mut().push(following);
    }

    fn refresh(&self) {
        self.refreshes.set(self.refreshes.get() + 1);
    }

    fn imported(&self, title: &str) {
        self.imported.borrow_mut().push(title.to_owned());
    }

    fn asked(&self) {
        self.asked.set(self.asked.get() + 1);
    }

    fn note(&self, _update: &LiveUpdate) -> Note {
        Note {
            text: "a notice".to_owned(),
            channel: "live".to_owned(),
            title: "TCG+".to_owned(),
        }
    }

    fn show(&self, text: &str) {
        self.shown.borrow_mut().push(text.to_owned());
    }

    fn in_front(&self) -> LocalFuture<bool> {
        Box::pin(async { false })
    }
}

/// The follower under test, with its fakes.
pub(super) struct Rig {
    pub(super) clock: Rc<FakeClock>,
    pub(super) port: Rc<FakePort>,
    pub(super) screen: Rc<FakeScreen>,
    pub(super) follower: Follower<Rc<FakeScreen>, Rc<FakeClock>>,
}

pub(super) fn rig() -> Rig {
    let clock = Rc::new(FakeClock { now: Cell::new(START) });
    let port = Rc::new(FakePort::new(Rc::clone(&clock)));
    let screen = Rc::new(FakeScreen::default());
    let dyn_port: Rc<dyn TcgPlusPort> = port.clone();
    let follower = Follower::new(dyn_port, Rc::clone(&screen), Rc::clone(&clock));
    Rig {
        clock,
        port,
        screen,
        follower,
    }
}

/// Runs a future that never waits on anything real: the fakes answer at once.
pub(super) fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => unreachable!("the fakes answer at once"),
    }
}

impl Rig {
    /// One step of the follower, as the component runs it.
    pub(super) fn follower_step(&mut self) -> Duration {
        block_on(self.follower.step())
    }

    /// Runs the follower's steps as the component does: each step, then the clock moves by the wait it asked for, until
    /// `minutes` have passed.
    pub(super) fn run_for(&mut self, minutes: i64) {
        let end = self.clock.now.get() + minutes * 60;
        while self.clock.now.get() < end {
            let wait = block_on(self.follower.step());
            self.clock
                .now
                .set(self.clock.now.get() + i64::try_from(wait.as_secs()).unwrap_or(0));
        }
    }
}

/// A TCG+ event of today, not stored yet.
pub(super) fn row(tcg_id: i64) -> TcgRow {
    TcgRow {
        tcg_id,
        title: "Store Tournament".to_owned(),
        store: None,
        date: Some("2026-12-23".to_owned()),
        start: None,
        stored: None,
        today: true,
        check: false,
    }
}
