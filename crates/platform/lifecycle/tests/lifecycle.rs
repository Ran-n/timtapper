/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:52:13.693284
+ Revised: 	2026/12/15 15:46:57.004005
*/

//! Quitting: work is told to stop, slow work is awaited, and the limit holds.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use timtapper_lifecycle::Lifecycle;

/// Work on its own thread that runs until told to stop, then takes `wind_down` to end.
fn worker(
    life: &'static Lifecycle,
    name: &'static str,
    wind_down: Duration,
) -> (Arc<AtomicBool>, thread::JoinHandle<()>) {
    let cancel = Arc::new(AtomicBool::new(false));
    let task = life.register(name, Arc::clone(&cancel));
    let flag = Arc::clone(&cancel);
    let handle = thread::spawn(move || {
        let _task = task;
        while !flag.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(5));
        }
        thread::sleep(wind_down);
    });
    (cancel, handle)
}

fn leaked() -> &'static Lifecycle {
    Box::leak(Box::new(Lifecycle::new()))
}

#[test]
fn quitting_with_nothing_running_has_nothing_to_wait_for() {
    // no wall-clock bound: a busy machine may take its time, and the answer is what matters
    let life = Lifecycle::new();
    assert!(life.shutdown(Duration::from_secs(5)).is_empty());
}

#[test]
fn running_work_is_told_to_stop_and_awaited() {
    let life = leaked();
    let (cancel, handle) = worker(life, "download", Duration::from_millis(200));
    let started = Instant::now();
    assert!(
        life.shutdown(Duration::from_secs(5)).is_empty(),
        "the work ended in time"
    );
    assert!(cancel.load(Ordering::SeqCst));
    assert!(
        started.elapsed() >= Duration::from_millis(200),
        "the shutdown waited for the slow end"
    );
    handle.join().unwrap();
}

#[test]
fn the_limit_holds_and_names_what_is_still_running() {
    let life = leaked();
    let (_quick, quick) = worker(life, "quick", Duration::ZERO);
    let (_slow, slow) = worker(life, "slow", Duration::from_secs(2));
    // the slow one is still running when the shutdown returns: only the limit can have ended the wait, so the answer
    // names it, whatever the clock says (no wall-clock bound, which a busy machine would fail)
    assert_eq!(life.shutdown(Duration::from_millis(300)), ["slow"]);
    quick.join().unwrap();
    slow.join().unwrap();
}

#[test]
fn work_started_after_quitting_began_is_stopped_at_once() {
    let life = Lifecycle::new();
    assert!(life.shutdown(Duration::ZERO).is_empty());
    let cancel = Arc::new(AtomicBool::new(false));
    let _task = life.register("late", Arc::clone(&cancel));
    assert!(cancel.load(Ordering::SeqCst));
}

#[test]
fn a_restart_that_did_not_happen_lets_later_work_run_as_usual() {
    let life = Lifecycle::new();
    assert!(life.shutdown(Duration::ZERO).is_empty());
    life.resume();
    let cancel = Arc::new(AtomicBool::new(false));
    let _task = life.register("again", Arc::clone(&cancel));
    assert!(
        !cancel.load(Ordering::SeqCst),
        "work after a resume is not stopped at once"
    );
    assert_eq!(
        life.shutdown(Duration::ZERO),
        ["again"],
        "and a later quit still waits for it"
    );
}

#[test]
fn ended_work_no_longer_counts() {
    let life = Lifecycle::new();
    let task = life.register("done", Arc::new(AtomicBool::new(false)));
    drop(task);
    assert!(life.shutdown(Duration::from_millis(50)).is_empty());
}

#[test]
fn the_app_has_one_lifecycle() {
    assert!(std::ptr::eq(
        timtapper_lifecycle::global(),
        timtapper_lifecycle::global()
    ));
}

#[test]
fn quitting_wakes_a_sleeping_registration_at_once() {
    let life = Lifecycle::new();
    let cancel = Arc::new(AtomicBool::new(false));
    let wake = Arc::new(timtapper_lifecycle::Wakeup::default());
    let _task = life.register_waking("sleeper", Arc::clone(&cancel), Arc::clone(&wake));
    assert_eq!(life.shutdown(Duration::ZERO), ["sleeper"]);
    assert!(cancel.load(Ordering::SeqCst), "its flag is raised with the wake-up");
    assert!(wake.wait(), "its sleep is ended by the quit");
}

#[test]
fn sleeping_work_started_after_quitting_began_is_woken_before_it_sleeps() {
    let life = Lifecycle::new();
    assert!(life.shutdown(Duration::ZERO).is_empty());
    let cancel = Arc::new(AtomicBool::new(false));
    let wake = Arc::new(timtapper_lifecycle::Wakeup::default());
    let _task = life.register_waking("late", Arc::clone(&cancel), Arc::clone(&wake));
    assert!(cancel.load(Ordering::SeqCst));
    assert!(wake.wait(), "the first sleep returns at once");
}
