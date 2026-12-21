/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:43.418819
+ Revised: 	2026/12/21 13:49:43.418819
*/

//! The pacer: calls one at a time with a pause between, and once TCG+ blocks a call every later one fails at once
//! until the block is cleared. The spacing is checked on the wall clock against a short pause (the default is two
//! seconds; the tests use 100 ms).

use std::{collections::HashMap, time::Duration};

use timtapper_tcg_plus::{TcgPlus, TcgPlusError};

use crate::{
    TOKEN,
    server::{Reply, ok, serve},
};

const PAUSE: Duration = Duration::from_millis(100);

fn paced(base: &str) -> TcgPlus {
    TcgPlus::new(base, TOKEN, None).expect("a client").with_pause(PAUSE)
}

#[tokio::test(flavor = "current_thread")]
async fn three_calls_at_once_still_wait_their_turns_with_a_pause_after_each() {
    let (base, seen) = serve(HashMap::from([(
        "/api/user/pairing/1",
        ok(r#"{"success":{"match":{}}}"#),
    )]))
    .await;
    let tcg = paced(&base);
    let started = std::time::Instant::now();
    let (a, b, c) = tokio::join!(tcg.pairing(1), tcg.pairing(1), tcg.pairing(1));
    let elapsed = started.elapsed();
    a.expect("an answer");
    b.expect("an answer");
    c.expect("an answer");
    assert_eq!(seen.lock().expect("not poisoned").len(), 3);
    assert!(
        elapsed >= PAUSE * 3,
        "three gated calls take at least three pauses, took {elapsed:?}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn the_pause_is_on_every_call_including_a_refused_one() {
    let (base, _) = serve(HashMap::from([(
        "/api/user/pairing/1",
        Reply {
            status: 400,
            body: r#"{"error":{"code":400}}"#.into(),
        },
    )]))
    .await;
    let tcg = paced(&base);
    let started = std::time::Instant::now();
    assert!(tcg.pairing(1).await.is_err());
    assert!(started.elapsed() >= PAUSE, "the refusal came back without its pause");
}

#[tokio::test(flavor = "current_thread")]
async fn a_block_fails_every_later_call_fast_until_it_is_cleared() {
    let (base, seen) = serve(HashMap::from([
        (
            "/api/user/pairing/1",
            Reply {
                status: 403,
                body: "<html>403 Forbidden</html>".into(),
            },
        ),
        ("/api/user/pairing/2", ok(r#"{"success":{"match":{}}}"#)),
    ]))
    .await;
    let tcg = paced(&base);
    assert_eq!(tcg.pairing(1).await, Err(TcgPlusError::Blocked));
    let started = std::time::Instant::now();
    assert_eq!(tcg.pairing(2).await, Err(TcgPlusError::Blocked));
    assert!(
        started.elapsed() < PAUSE,
        "a blocked call fails at once, without its pause"
    );
    assert_eq!(seen.lock().expect("not poisoned").len(), 1);
    tcg.clear_block();
    tcg.pairing(2)
        .await
        .expect("the call goes out once the block is cleared");
    assert_eq!(seen.lock().expect("not poisoned").len(), 2);
}

#[tokio::test(flavor = "current_thread")]
async fn a_block_is_shared_by_every_copy_of_the_client() {
    let (base, seen) = serve(HashMap::from([
        (
            "/api/user/pairing/1",
            Reply {
                status: 429,
                body: "slow down".into(),
            },
        ),
        ("/api/user/pairing/2", ok(r#"{"success":{"match":{}}}"#)),
    ]))
    .await;
    let tcg = paced(&base);
    let copy = tcg.clone();
    assert_eq!(tcg.pairing(1).await, Err(TcgPlusError::Blocked));
    assert_eq!(copy.pairing(2).await, Err(TcgPlusError::Blocked));
    assert_eq!(seen.lock().expect("not poisoned").len(), 1);
}
