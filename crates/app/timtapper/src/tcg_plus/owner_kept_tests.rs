/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:51:14.720606
+ Revised: 	2026/12/25 00:04:26.926486
*/
//! The owner's kept TCG+ list (item 35) against the same fake TCG+ as the owner's other tests: shown at once with no
//! call, the entered events are read whole and the past ones by their first page, an older page adds only what isn't kept, a refused
//! refresh keeps the list, and sign-out forgets it. No test touches the network.

use futures_channel::oneshot;
use timtapper_storage::{KeptEvent, KeptTab};
use timtapper_ui_tcg_plus::ListingView;

use super::owner::Command;
use super::owner_tests::server::{Seen, ok, serve, status};
use super::owner_tests::{FIRST, SECOND, ask, finish_jobs, lists, make_rig, played, runtime, stored};

const ENTERED: u8 = 1;
const PAST: u8 = 3;

/// The page calls the fake TCG+ has answered so far.
fn page_calls(seen: &Seen) -> usize {
    seen.lock()
        .expect("not poisoned")
        .iter()
        .filter(|request| request.contains("/api/user/my/event"))
        .count()
}

/// A kept event as the list last read it.
fn kept(tcg_id: i64) -> KeptEvent {
    KeptEvent {
        tcg_id,
        series_title: Some("Kept title".to_owned()),
        organiser: None,
        start: None,
    }
}

/// A kept tab with its events, TCG+'s total and the read time.
fn seeded(events: &[KeptEvent], total: Option<u32>, at: &str) -> KeptTab {
    KeptTab {
        events: events.to_vec(),
        total,
        refreshed_at: Some(at.to_owned()),
    }
}

fn ids(view: &ListingView) -> Vec<i64> {
    view.rows.iter().map(|row| row.tcg_id).collect()
}

#[test]
fn nothing_is_kept_before_a_refresh_and_a_listing_makes_no_call() {
    let rt = runtime();
    rt.block_on(async {
        let (base, seen) = serve(lists()).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        let view = ask(&mut rig.owner, Command::Listing).await.expect("the kept list");
        assert_eq!(view, ListingView::default());
        assert_eq!(page_calls(&seen), 0);
    });
}

#[test]
fn a_refresh_reads_each_tab_once_and_the_kept_list_after_it_makes_no_call() {
    let rt = runtime();
    rt.block_on(async {
        let (base, seen) = serve(lists()).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        let refreshed = ask(&mut rig.owner, Command::RefreshListing).await.expect("a refresh");
        assert_eq!(ids(&refreshed), vec![2001, FIRST, SECOND]);
        assert!(refreshed.updated.is_some(), "the read time is shown");
        assert!(!refreshed.more, "TCG+'s total is reached");
        assert_eq!(page_calls(&seen), 2, "one page per tab");
        let shown = ask(&mut rig.owner, Command::Listing).await.expect("the kept list");
        assert_eq!(shown, refreshed);
        assert_eq!(page_calls(&seen), 2, "the kept list made no call");
    });
}

/// Regression: with more entered events than one page, one the player had withdrawn from stayed listed as entered.
#[test]
fn a_refresh_reads_every_entered_page_so_a_withdrawn_event_goes() {
    let rt = runtime();
    rt.block_on(async {
        let page = |id: i64| ok(&format!(r#"{{"success":{{"events":[{{"id":{id}}}],"total":"2"}}}}"#));
        let mut routes = lists();
        routes.retain(|(key, _)| !key.contains("selected_tab=1"));
        routes.push(("/api/user/my/event?selected_tab=1".into(), vec![page(2001), page(2002)]));
        let (base, _seen) = serve(routes).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        rig.store
            .replace_kept_tab(ENTERED, &seeded(&[kept(2003), kept(2001)], Some(2), "2026-12-22 10:00"))
            .expect("seeds the kept list");
        let refreshed = ask(&mut rig.owner, Command::RefreshListing).await.expect("a refresh");
        assert_eq!(ids(&refreshed), vec![2001, 2002, FIRST, SECOND]);
    });
}

#[test]
fn an_import_marks_its_row_on_the_next_listing_without_a_call() {
    let rt = runtime();
    rt.block_on(async {
        let mut routes = lists();
        routes.extend(played(FIRST));
        let (base, seen) = serve(routes).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        ask(&mut rig.owner, Command::RefreshListing).await.expect("a refresh");
        let id = stored(
            &ask(&mut rig.owner, |reply| Command::ImportOne(FIRST, reply))
                .await
                .expect("an import"),
        );
        let calls = page_calls(&seen);
        let shown = ask(&mut rig.owner, Command::Listing).await.expect("the kept list");
        let row = shown.rows.iter().find(|row| row.tcg_id == FIRST).expect("listed");
        assert_eq!(row.stored, Some(id));
        assert_eq!(page_calls(&seen), calls, "the mark comes from the store");
    });
}

#[test]
fn a_refused_refresh_keeps_the_list_and_answers_the_reason() {
    let rt = runtime();
    rt.block_on(async {
        let routes = vec![
            ("/api/user/my/event?selected_tab=1".into(), vec![status(500, "{}")]),
            ("/api/user/my/event?selected_tab=3".into(), vec![status(500, "{}")]),
        ];
        let (base, _seen) = serve(routes).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        rig.store
            .replace_kept_tab(PAST, &seeded(&[kept(FIRST)], Some(2), "2026-12-22 10:00"))
            .expect("seeds the kept list");
        let (reply, answer) = oneshot::channel();
        rig.owner.handle(Command::RefreshListing(reply)).await;
        finish_jobs(&mut rig.owner).await;
        assert!(answer.await.expect("answered").is_err(), "the refresh is refused");
        let shown = ask(&mut rig.owner, Command::Listing).await.expect("the kept list");
        assert_eq!(ids(&shown), vec![FIRST], "the kept list stays");
        assert_eq!(shown.updated.as_deref(), Some("2026-12-22 10:00"));
    });
}

#[test]
fn an_older_page_adds_only_what_is_not_kept_and_says_that_is_all() {
    let rt = runtime();
    rt.block_on(async {
        let (base, _seen) = serve(lists()).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        rig.store
            .replace_kept_tab(PAST, &seeded(&[kept(FIRST)], None, "2026-12-22 10:00"))
            .expect("seeds the kept list");
        let older = ask(&mut rig.owner, Command::OlderListing).await.expect("an older page");
        assert_eq!(ids(&older), vec![FIRST, SECOND]);
        assert!(!older.more, "the total is reached");
    });
}

#[test]
fn sign_out_forgets_the_kept_list() {
    let rt = runtime();
    rt.block_on(async {
        let (base, _seen) = serve(lists()).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        ask(&mut rig.owner, Command::RefreshListing).await.expect("a refresh");
        rig.owner.handle(Command::SignedOut).await;
        let shown = ask(&mut rig.owner, Command::Listing).await.expect("the kept list");
        assert_eq!(shown, ListingView::default());
    });
}
