/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:27.422707
+ Revised: 	2026/12/25 18:00:03.436365
*/

//! The Stats tab rendered to HTML (dioxus-ssr), porting the Stats cases of the Python app's (1.5.0)
//! `tests/ui/test_stats_settings.py`.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use timtapper_catalog::{Leader, LeaderRecord, LeaderStore};
use timtapper_events::{EventStore, EventType, GameChange, GameResult, Kind, NewEvent, NewRound, RoundAt};
use timtapper_i18n::Lang;
use timtapper_stats::Filters;
use timtapper_ui_shared::{
    SettingsStore,
    test_support::{Harness, Setup, chosen_option, render_with},
};
use timtapper_ui_stats::{StatsTab, scope_label};

fn page(setup: Setup) -> String {
    render_with(
        |setup: Setup| rsx! { Harness { setup, StatsTab { on_open: Callback::new(|_: i64| {}) } } },
        setup,
    )
}

fn record(code: &str, name: &str) -> LeaderRecord {
    LeaderRecord {
        code: code.into(),
        name: name.into(),
        set_code: "OP01".into(),
        set_name: None,
        colors: vec!["Red".into()],
    }
}

/// Adds a Swiss best of 1 against `opponent`, ending in `result`, going first after choosing to.
fn play(store: &mut impl EventStore, event_id: i64, opponent: &str, result: GameResult) {
    let round = store
        .add_round(
            event_id,
            &NewRound {
                opponent: Some(opponent.into()),
                kind: Kind::Swiss,
                best_of: None,
            },
        )
        .expect("round");
    let at = RoundAt {
        event_id,
        round_no: round.round_no,
    };
    let change = GameChange {
        result: Some(Some(result)),
        went_first: Some(Some(true)),
        chose_turn: Some(Some(true)),
    };
    store.update_game(at, 1, &change).expect("game");
}

/// A locals played with Zoro: a win and a loss against Nami, then a win against Doflamingo (each going first).
fn sample() -> (Setup, i64) {
    let setup = Setup::new();
    let mut store = setup.store.clone();
    store
        .upsert_leaders(&[
            record("OP01-001", "Roronoa Zoro"),
            record("OP01-024", "Nami"),
            record("OP01-060", "Donquixote Doflamingo"),
        ])
        .expect("leaders");
    let event = store
        .create_event(&NewEvent {
            name: "Sunday locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-10-05".into(),
            leader: Some("OP01-001".into()),
        })
        .expect("created");
    for (opponent, result) in [
        ("OP01-024", GameResult::Win),
        ("OP01-024", GameResult::Loss),
        ("OP01-060", GameResult::Win),
    ] {
        play(&mut store, event.id, opponent, result);
    }
    (setup, event.id)
}

/// The tab left on `view`.
fn page_on(setup: Setup, view: &str) -> String {
    setup.settings.set(timtapper_prefs::STATS_VIEW, view).expect("kept");
    page(setup)
}

#[test]
fn each_view_shows_only_its_own() {
    let (setup, _) = sample();
    let overview = page(setup.clone());
    assert!(
        overview.contains("share-summary") && !overview.contains("data-testid=\"matchup\""),
        "{overview}"
    );
    let opponents = page_on(setup, "opponents");
    assert!(opponents.contains("names yet"), "{opponents}");
    assert!(
        !opponents.contains("share-summary") && !opponents.contains("data-testid=\"matchup\""),
        "{opponents}"
    );
}

#[test]
fn stats_empty_disables_sharing_and_shows_dashes() {
    let html = page(Setup::new());
    assert!(
        html.contains("disabled=true data-testid=\"share-summary\"")
            || html.contains("disabled data-testid=\"share-summary\""),
        "{html}"
    );
    assert!(html.contains(">—<"), "{html}");
    assert!(page_on(Setup::new(), "matchups").contains("No games logged yet"));
}

#[test]
fn stats_show_summary_and_matchups() {
    let (setup, _) = sample();
    let html = page(setup.clone());
    assert!(html.contains(">2-1<") && html.contains(">67%<"), "{html}");
    let matchups = page_on(setup, "matchups");
    assert!(matchups.contains("Nami") && matchups.contains("Doflamingo"));
    assert_eq!(matchups.matches("data-testid=\"rate-badge\"").count(), 2);
    assert!(!html.contains("disabled=true data-testid=\"share-summary\""));
}

#[test]
fn best_and_worst_matchup_each_get_their_own_tile() {
    let (setup, _) = sample();
    let html = page(setup);
    let best = html.find("Best matchup").expect("best");
    let worst = html.find("Worst matchup").expect("worst");
    assert!(
        html[best..worst].contains("class=\"card stat-tile"),
        "each in its own tile"
    );
    // each tile is a child of the screen, not a cell of a two-tile row (`tiles`), so a long name never breaks
    let row_start = html[..best].rfind("class=\"tiles\"").unwrap_or(0);
    assert!(
        html[row_start..best].matches("</div>").count() >= 2,
        "the last row of tiles closed before it"
    );
}

#[test]
fn a_remembered_filter_narrows_the_stats() {
    let (setup, _) = sample();
    setup.settings.set("stats_filter_type", "regional").expect("set");
    let html = page_on(setup, "matchups");
    assert!(
        html.contains("No games logged yet") && chosen_option(&html, "filter-type-option-regional"),
        "{html}"
    );
}

#[test]
fn games_and_who_chose_the_turn_have_tiles_and_byes_their_own() {
    let (setup, id) = sample();
    let html = page(setup.clone());
    for label in ["You chose turn", "They chose turn", "Games"] {
        assert!(html.contains(label), "{label}");
    }
    assert!(!html.contains("Byes"), "no byes, no tile");
    let mut store = setup.store.clone();
    store
        .add_round(
            id,
            &NewRound {
                opponent: None,
                kind: Kind::Bye,
                best_of: None,
            },
        )
        .expect("bye");
    let html = page(setup);
    assert!(
        html.contains("Byes") && html.contains(">2-1<"),
        "the record counts only the played rounds: {html}"
    );
}

#[test]
fn recent_form_shows_each_result() {
    let (setup, _) = sample();
    let html = page(setup);
    assert_eq!(html.matches("class=\"form-chip\"").count(), 3, "{html}");
}

#[test]
fn the_page_speaks_the_chosen_language() {
    let (setup, _) = sample();
    let html = page(setup.speaking(Lang::Gl));
    assert!(html.contains(&Lang::Gl.translate("Share summary")) && html.contains(&Lang::Gl.translate("Win rate")));
}

fn leaders() -> BTreeMap<String, Leader> {
    let nami = Leader {
        id: 1,
        code: "OP01-024".into(),
        name: "Nami".into(),
        set_code: None,
        colors: vec![],
    };
    [(nami.code.clone(), nami)].into_iter().collect()
}

#[test]
fn the_scope_names_the_leader_type_and_set() {
    let english = |s: &str| s.to_owned();
    assert_eq!(scope_label(&Filters::default(), &leaders(), &english), "All leaders");
    let set = Filters {
        set_code: Some("OP16".into()),
        ..Filters::default()
    };
    assert_eq!(scope_label(&set, &leaders(), &english), "All leaders · OP16");
    let stage = Filters {
        set_code: Some("OP18".into()),
        stage: Some(1),
        ..Filters::default()
    };
    assert_eq!(scope_label(&stage, &leaders(), &english), "All leaders · OP18.1");
    let all = Filters {
        own_leader: Some("OP01-024".into()),
        event_type: EventType::from_key("locals"),
        set_code: Some("OP05".into()),
        stage: None,
        query: String::new(),
    };
    assert_eq!(scope_label(&all, &leaders(), &english), "Playing Nami · Locals · OP05");
}

#[test]
fn the_filters_say_how_many_events_they_keep_and_can_be_cleared() {
    let (setup, _) = sample();
    let html = page(setup.clone());
    assert!(
        !html.contains("stats-count") && !html.contains("filters-clear"),
        "nothing is filtered: {html}"
    );
    setup.settings.set("stats_filter_type", "regional").expect("set");
    let html = page(setup);
    assert!(
        html.contains("0 of 1 event") && html.contains("filters-clear"),
        "{html}"
    );
}

#[test]
fn the_matchups_keep_their_order_and_minimum() {
    let (setup, _) = sample();
    setup.settings.set("stats_matchups_order", "best").expect("set");
    let html = page_on(setup.clone(), "matchups");
    let at = |name: &str| html.rfind(name).expect(name);
    assert!(
        at("Doflamingo") < at("Nami"),
        "1-0 before 1-1, though Nami was played more: {html}"
    );
    setup.settings.set("stats_matchups_min", "2").expect("set");
    let html = page_on(setup.clone(), "matchups");
    assert_eq!(html.matches("data-testid=\"matchup\"").count(), 1, "{html}");
    setup.settings.set("stats_matchups_min", "5").expect("set");
    assert!(
        page_on(setup, "matchups").contains("Nothing matches"),
        "its own line, not the one for no games"
    );
}
