/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:21.555406
+ Revised: 	2026/12/26 02:25:16.081165
*/

//! The "From TCG+" screen in each state: signed out, the listing (loading is not shown here: the page settles), empty,
//! refused, expired, imported and not, and the run's progress in each phase.

use timtapper_i18n::Lang;
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::test_support::Setup;
use timtapper_ui_tcg_plus::{RunPhase, RunView, TcgRow};

use crate::fake::{Scene, Show, page};

fn screen(scene: Scene) -> String {
    page(scene, Show::Screen, Setup::new())
}

fn row(tcg_id: i64, title: &str, stored: Option<i64>) -> TcgRow {
    TcgRow {
        tcg_id,
        title: title.to_owned(),
        store: Some("Example Store".to_owned()),
        date: Some("2026-11-02".to_owned()),
        stored,
        today: false,
        check: false,
    }
}

fn run(phase: RunPhase, done: usize, total: usize, current: Option<&str>) -> RunView {
    RunView {
        phase,
        total,
        done,
        skipped: 0,
        current: current.map(str::to_owned),
        checking: 0,
    }
}

#[test]
fn signed_out_points_to_settings() {
    let html = screen(Scene {
        signed_in: false,
        account: None,
        ..Scene::default()
    });
    assert!(html.contains("Sign in to Bandai TCG+ in Settings"), "{html}");
    assert!(!html.contains("Import all"), "{html}");
}

#[test]
fn an_empty_listing_says_there_are_no_events() {
    let html = screen(Scene::default());
    assert!(html.contains("You have no events on TCG+ yet."), "{html}");
}

#[test]
fn a_refused_listing_says_why_in_words() {
    let html = screen(Scene {
        listing: Err(ImportReason::Network),
        ..Scene::default()
    });
    assert!(html.contains("Could not read your events from TCG+."), "{html}");
    assert!(html.contains("be reached"), "{html}");
}

#[test]
fn an_expired_sign_in_on_the_listing_says_so() {
    let html = screen(Scene {
        listing: Err(ImportReason::SignedOut),
        ..Scene::default()
    });
    assert!(html.contains("has expired"), "{html}");
}

#[test]
fn imported_and_not_imported_events_have_their_own_buttons() {
    let html = screen(Scene {
        listing: Ok(vec![row(11, "Store Tournament", Some(4)), row(12, "Regional", None)]),
        ..Scene::default()
    });
    assert!(html.contains("Imported"), "{html}");
    assert!(html.contains("Not imported"), "{html}");
    assert!(html.contains("data-testid=\"tcg-plus-open\""), "{html}");
    assert!(html.contains("data-testid=\"tcg-plus-import\""), "{html}");
    assert!(html.contains("Example Store"), "{html}");
    assert!(html.contains("2026-11-02"), "{html}");
}

#[test]
fn a_stored_event_offers_refresh_whatever_its_day() {
    let past = screen(Scene {
        listing: Ok(vec![row(11, "Store Tournament", Some(4))]),
        ..Scene::default()
    });
    assert!(past.contains("data-testid=\"tcg-plus-refresh\""), "{past}");
    let html = screen(Scene {
        listing: Ok(vec![TcgRow {
            today: true,
            ..row(11, "Store Tournament", Some(4))
        }]),
        ..Scene::default()
    });
    assert!(html.contains("data-testid=\"tcg-plus-refresh\""), "{html}");
    assert!(html.contains("Today"), "{html}");
}

#[test]
fn a_running_import_shows_its_count_and_the_title() {
    let html = screen(Scene {
        run: run(RunPhase::Running, 12, 354, Some("Regional Season 2")),
        ..Scene::default()
    });
    assert!(html.contains("12 of 354 · importing Regional Season 2"), "{html}");
    assert!(html.contains("data-testid=\"tcg-plus-cancel\""), "{html}");
}

#[test]
fn a_finished_run_shows_its_totals() {
    let html = screen(Scene {
        run: run(RunPhase::Finished, 5, 5, None),
        ..Scene::default()
    });
    assert!(html.contains("5 of 5 imported · 0 skipped"), "{html}");
    assert!(html.contains("data-testid=\"tcg-plus-import-all\""), "{html}");
}

#[test]
fn a_cancelled_run_can_be_resumed() {
    let html = screen(Scene {
        run: run(RunPhase::Cancelled, 3, 9, None),
        ..Scene::default()
    });
    assert!(html.contains("Import cancelled at 3 of 9"), "{html}");
    assert!(html.contains("data-testid=\"tcg-plus-resume\""), "{html}");
}

#[test]
fn every_stop_reason_is_said_in_words_and_can_be_resumed() {
    for reason in [
        ImportReason::Blocked,
        ImportReason::SignedOut,
        ImportReason::Network,
        ImportReason::NotKept,
    ] {
        let html = screen(Scene {
            run: run(RunPhase::Stopped(reason), 2, 7, None),
            ..Scene::default()
        });
        let words = reason.label(&|s: &str| s.to_owned()).replace('\'', "&#39;");
        assert!(html.contains(&words), "{reason:?}: {html}");
        assert!(html.contains("data-testid=\"tcg-plus-resume\""), "{reason:?}: {html}");
    }
}

#[test]
fn the_screen_speaks_the_chosen_language() {
    let html = page(Scene::default(), Show::Screen, Setup::new().speaking(Lang::Gl));
    assert!(
        html.contains("Non se puideron ler") || html.contains("eventos"),
        "{html}"
    );
    assert!(html.contains(&Lang::Gl.translate("From TCG+")), "{html}");
}

#[test]
fn the_kept_list_says_when_it_was_read_and_that_there_are_no_older_events() {
    let html = screen(Scene {
        listing: Ok(vec![row(11, "Store Tournament", None)]),
        ..Scene::default()
    });
    assert!(html.contains("Updated 2026-12-22 18:04"), "{html}");
    assert!(html.contains("data-testid=\"tcg-plus-end\""), "{html}");
    assert!(!html.contains("Load older events"), "{html}");
}

#[test]
fn a_page_being_read_for_the_import_run_names_the_page() {
    let html = screen(Scene {
        run: run(RunPhase::Reading(3), 0, 0, None),
        ..Scene::default()
    });
    assert!(html.contains("Reading your event list"), "{html}");
    assert!(html.contains("(page 3)"), "{html}");
}
