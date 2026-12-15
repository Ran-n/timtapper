/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:52:13.693284
+ Revised: 	2026/12/15 11:36:58.644076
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
fn quitting_with_nothing_running_returns_at_once() {
    let life = Lifecycle::new();
    let started = Instant::now();
    assert!(life.shutdown(Duration::from_secs(5)).is_empty());
    assert!(started.elapsed() < Duration::from_secs(1));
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
    let started = Instant::now();
    assert_eq!(life.shutdown(Duration::from_millis(300)), ["slow"]);
    let waited = started.elapsed();
    assert!(
        // well under the slow worker's 2 s: the limit, not the worker, ended the wait (a busy machine adds some)
        waited >= Duration::from_millis(300) && waited < Duration::from_millis(1900),
        "{waited:?}"
    );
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
