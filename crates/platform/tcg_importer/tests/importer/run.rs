/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:17.851016
+ Revised: 	2026/12/23 02:35:10.608457
*/

//! The "import all" run: the queue, a stop at a block or a refusal that keeps the event for a resume, a renewed
//! sign-in, a cancel, a skipped event, and a queue the device refuses to keep.

use std::{cell::RefCell, rc::Rc};

use timtapper_tcg_importer::{ImportReason, Progress, RunState};

use crate::{
    MemQueue, REFRESH, REFRESHED, RefusingQueue, Vault, battle_royale, blocked_then, importer, list_routes, played,
    refresh_route,
    server::{Route, ok, serve, status},
    store, stored_under, tcg,
};

/// Routes for each of `ids`, a whole event the player played.
fn routes_for(ids: &[i64]) -> Vec<Route> {
    ids.iter().flat_map(|id| played(*id)).collect()
}

#[tokio::test]
async fn a_block_stops_the_run_at_its_event_and_a_resume_finishes_the_queue() {
    let mut routes = vec![blocked_then("/api/user/event/1002")];
    routes.extend(routes_for(&[1001, 1002, 1003]));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let queue = MemQueue(Rc::new(RefCell::new(vec![1001, 1002, 1003])), Rc::default());
    let mut importer = importer(tcg(&base), &vault, queue.clone());
    importer.run(&store).await;
    assert_eq!(importer.progress().state, RunState::Stopped(ImportReason::Blocked));
    assert_eq!(importer.progress().done, 1);
    assert_eq!(*queue.0.borrow(), [1002, 1003], "the blocked event stays at the head");
    assert_eq!(stored_under(&store, 1002), 0);
    importer.resume(&store).await;
    assert_eq!(importer.progress().state, RunState::Finished);
    assert_eq!(importer.progress().done, 3);
    assert!(queue.0.borrow().is_empty());
    assert_eq!(stored_under(&store, 1003), 1);
}

#[tokio::test]
async fn a_signed_out_call_renews_the_sign_in_once_and_the_new_token_is_saved() {
    let mut routes = vec![(
        "/api/user/event/1001".into(),
        vec![status(401, "{}"), ok(crate::DETAIL)],
    )];
    routes.push(refresh_route(vec![ok(REFRESH)]));
    routes.extend(
        played(1001)
            .into_iter()
            .filter(|(key, _)| key != "/api/user/event/1001"),
    );
    let (base, seen) = serve(routes).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some(crate::TOKEN.into());
    let store = store();
    let queue = MemQueue(Rc::new(RefCell::new(vec![1001])), Rc::default());
    let mut importer = importer(tcg(&base), &vault, queue.clone());
    importer.run(&store).await;
    assert_eq!(importer.progress().state, RunState::Finished);
    assert_eq!(vault.0.borrow().as_deref(), Some(REFRESHED), "the new token is saved");
    let after: Vec<String> = seen
        .lock()
        .expect("not poisoned")
        .iter()
        .filter(|r| r.contains(REFRESHED))
        .cloned()
        .collect();
    assert!(!after.is_empty(), "the retried call carries the new token");
    assert_eq!(stored_under(&store, 1001), 1);
}

#[tokio::test]
async fn a_refused_renewal_stops_the_run_as_signed_out_and_keeps_the_queue() {
    let routes = vec![
        ("/api/user/event/1001".into(), vec![status(401, "{}")]),
        refresh_route(vec![status(401, "{}")]),
    ];
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let queue = MemQueue(Rc::new(RefCell::new(vec![1001, 1002])), Rc::default());
    let mut importer = importer(tcg(&base), &vault, queue.clone());
    importer.run(&store).await;
    assert_eq!(importer.progress().state, RunState::Stopped(ImportReason::SignedOut));
    assert_eq!(*queue.0.borrow(), [1001, 1002]);
    assert!(vault.0.borrow().is_none(), "no token was saved");
}

#[tokio::test]
async fn an_unreachable_tcg_plus_stops_the_run_at_once() {
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some(crate::TOKEN.into());
    let store = store();
    let queue = MemQueue(Rc::new(RefCell::new(vec![1001])), Rc::default());
    let mut importer = importer(tcg("http://127.0.0.1:1"), &vault, queue.clone());
    importer.run(&store).await;
    assert_eq!(importer.progress().state, RunState::Stopped(ImportReason::Network));
    assert_eq!(*queue.0.borrow(), [1001]);
}

#[tokio::test]
async fn a_cancel_stops_before_the_next_event_and_keeps_the_rest_queued() {
    let (base, _) = serve(routes_for(&[1001, 1002, 1003])).await;
    let vault = Vault::default();
    let store = store();
    let queue = MemQueue(Rc::new(RefCell::new(vec![1001, 1002, 1003])), Rc::default());
    let importer = importer(tcg(&base), &vault, queue.clone());
    let cancel = importer.canceller();
    let mut importer = importer.on_progress(move |p: &Progress| {
        if p.done == 1 {
            cancel.cancel();
        }
    });
    importer.run(&store).await;
    assert_eq!(importer.progress().state, RunState::Cancelled);
    assert_eq!(importer.progress().done, 1);
    assert_eq!(*queue.0.borrow(), [1002, 1003]);
}

#[tokio::test]
async fn an_event_that_cannot_be_read_is_skipped_and_the_run_goes_on() {
    let mut routes = vec![battle_royale(1001)];
    routes.extend(played(1001).into_iter().filter(|(key, _)| !key.ends_with("/history")));
    routes.extend(routes_for(&[1002]));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let queue = MemQueue(Rc::new(RefCell::new(vec![1001, 1002])), Rc::default());
    let mut importer = importer(tcg(&base), &vault, queue.clone());
    importer.run(&store).await;
    assert_eq!(importer.progress().state, RunState::Finished);
    assert_eq!((importer.progress().done, importer.progress().skipped), (1, 1));
    assert!(queue.0.borrow().is_empty());
}

#[tokio::test]
async fn a_queue_the_device_refuses_to_keep_stops_the_run_as_not_kept() {
    let (base, _) = serve(routes_for(&[1001, 1002])).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some(crate::TOKEN.into());
    let store = store();
    let mut importer = importer(tcg(&base), &vault, RefusingQueue(vec![1001, 1002]));
    importer.run(&store).await;
    assert_eq!(importer.progress().state, RunState::Stopped(ImportReason::NotKept));
    assert_eq!(
        stored_under(&store, 1001),
        1,
        "the event is kept even though the queue is not"
    );
}

#[tokio::test]
async fn import_all_queues_only_the_events_not_stored_and_runs_them() {
    let mut routes = list_routes();
    routes.extend(routes_for(&[1001, 1002, 2001]));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some(crate::TOKEN.into());
    let store = store();
    let queue = MemQueue::default();
    let mut importer = importer(tcg(&base), &vault, queue.clone());
    importer.import_one(&store, 1001).await.expect("imported");
    importer.import_all(&store).await.expect("ran");
    assert_eq!(importer.progress().state, RunState::Finished);
    assert_eq!(importer.progress().done, 2, "2001 and 1002: 1001 was stored already");
    assert_eq!(stored_under(&store, 2001), 1);
    assert_eq!(stored_under(&store, 1002), 1);
    assert!(queue.0.borrow().is_empty());
}

#[tokio::test]
async fn a_sign_in_that_will_not_renew_can_be_replaced_and_the_run_resumes() {
    let (dead, _) = serve(vec![
        ("/api/user/event/1001".into(), vec![status(401, "{}")]),
        refresh_route(vec![status(401, "{}")]),
    ])
    .await;
    let (live, _) = serve(routes_for(&[1001])).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some(crate::TOKEN.into());
    let store = store();
    let queue = MemQueue(Rc::new(RefCell::new(vec![1001])), Rc::default());
    let mut importer = importer(tcg(&dead), &vault, queue.clone());
    importer.run(&store).await;
    assert_eq!(importer.progress().state, RunState::Stopped(ImportReason::SignedOut));
    importer.replace_client(tcg(&live));
    importer.resume(&store).await;
    assert_eq!(importer.progress().state, RunState::Finished);
    assert!(queue.0.borrow().is_empty());
    assert_eq!(stored_under(&store, 1001), 1);
}

#[tokio::test]
async fn a_run_taken_one_step_at_a_time_reports_each_event_and_then_the_end() {
    let (base, _) = serve(routes_for(&[1001, 1002])).await;
    let vault = Vault::default();
    let store = store();
    let queue = MemQueue(Rc::new(RefCell::new(vec![1001, 1002])), Rc::default());
    let mut importer = importer(tcg(&base), &vault, queue.clone());
    importer.begin_run();
    assert_eq!(importer.progress().state, RunState::Running);
    assert_eq!(
        importer.run_step(&store).await,
        None,
        "the first event is done, the run goes on"
    );
    assert_eq!(importer.progress().done, 1);
    assert_eq!(
        importer.run_step(&store).await,
        None,
        "the second event is done, the run goes on"
    );
    assert_eq!(
        importer.run_step(&store).await,
        Some(RunState::Finished),
        "an empty queue ends the run"
    );
    assert_eq!(importer.progress().state, RunState::Finished);
    assert_eq!(importer.progress().done, 2);
    assert!(queue.0.borrow().is_empty());
}

#[tokio::test]
async fn a_cancel_between_steps_ends_the_run_before_its_next_event() {
    let (base, _) = serve(routes_for(&[1001, 1002])).await;
    let vault = Vault::default();
    let store = store();
    let queue = MemQueue(Rc::new(RefCell::new(vec![1001, 1002])), Rc::default());
    let mut importer = importer(tcg(&base), &vault, queue.clone());
    importer.begin_run();
    assert_eq!(importer.run_step(&store).await, None);
    importer.canceller().cancel();
    assert_eq!(importer.run_step(&store).await, Some(RunState::Cancelled));
    assert_eq!(*queue.0.borrow(), [1002], "the cancelled event stays queued");
}
