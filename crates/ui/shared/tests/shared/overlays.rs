/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:51.211162
+ Revised: 	2026/12/15 14:06:32.842805
*/

//! The overlays, opened over a screen: the leader picker sheet and the confirm dialog are named dialogs, the keys
//! that close and move within them are the ones a keyboard user expects, and the picker remembers its filters and
//! forgets a set the catalogue no longer offers.

use dioxus::prelude::*;
use timtapper_catalog::{LeaderRecord, LeaderStore};
use timtapper_prefs::{PICKER_QUERY, PICKER_SET};
use timtapper_ui_shared::{
    KeyAction, PickRequest, Question, SettingsStore, key_action,
    test_support::{Harness, Setup, render_with},
    use_confirmer, use_picker,
};

/// Opens the picker when it first renders, as a screen does.
#[component]
fn OpenedPicker() -> Element {
    let picker = use_picker();
    use_hook(move || {
        picker.open(PickRequest {
            title: "Your leader".into(),
            on_pick: Callback::new(|_| {}),
        });
    });
    rsx! {}
}

/// Asks the confirm question when it first renders.
#[component]
fn AskedConfirm() -> Element {
    let confirmer = use_confirmer();
    use_hook(move || {
        confirmer.ask(Question {
            title: "Restore this backup?".into(),
            body: "All your current events will be replaced.".into(),
            confirm: "Restore".into(),
            cancel: "Cancel".into(),
            on_yes: Callback::new(|()| {}),
        });
    });
    rsx! {}
}

fn picker_page(setup: Setup) -> Element {
    rsx! { Harness { setup, OpenedPicker {} } }
}

fn confirm_page(setup: Setup) -> Element {
    rsx! { Harness { setup, AskedConfirm {} } }
}

/// A catalogue of two leaders, in the sets OP01 and OP05.
fn catalogue() -> Setup {
    let setup = Setup::new();
    let mut store = setup.store.clone();
    let leader = |code: &str, set: &str| LeaderRecord {
        code: code.into(),
        name: format!("Leader {code}"),
        set_code: set.into(),
        set_name: None,
        colors: vec!["Red".into()],
    };
    store
        .upsert_leaders(&[leader("OP01-001", "OP01"), leader("OP05-001", "OP05")])
        .expect("leaders");
    setup
}

#[test]
fn the_sheet_is_a_named_modal_dialog() {
    let html = render_with(picker_page, Setup::new());
    assert!(html.contains("role=\"dialog\""), "{html}");
    assert!(html.contains("aria-modal=\"true\""), "{html}");
    assert!(html.contains("aria-labelledby=\"leader-picker-sheet-title\""), "{html}");
    assert!(html.contains("id=\"leader-picker-sheet-title\""), "{html}");
}

#[test]
fn the_confirm_question_is_a_named_alert_dialog() {
    let html = render_with(confirm_page, Setup::new());
    assert!(html.contains("role=\"alertdialog\""), "{html}");
    assert!(html.contains("aria-labelledby=\"confirm-dialog-title\""), "{html}");
    assert!(html.contains("aria-describedby=\"confirm-dialog-body\""), "{html}");
}

#[test]
fn escape_closes_and_tab_moves_within_an_overlay() {
    assert_eq!(key_action(&Key::Escape, Modifiers::empty()), Some(KeyAction::Close));
    assert_eq!(key_action(&Key::Tab, Modifiers::empty()), Some(KeyAction::Cycle(1)));
    assert_eq!(key_action(&Key::Tab, Modifiers::SHIFT), Some(KeyAction::Cycle(-1)));
    assert_eq!(
        key_action(&Key::Enter, Modifiers::empty()),
        None,
        "other keys are left to the controls"
    );
}

#[test]
fn the_remembered_search_is_what_the_sheet_opens_with() {
    let setup = Setup::new();
    setup.settings.set(PICKER_QUERY, "treasure").expect("set");
    let html = render_with(picker_page, setup);
    assert!(html.contains("value=\"treasure\""), "{html}");
}

#[test]
fn a_remembered_set_the_catalogue_offers_is_kept_and_shown() {
    let setup = catalogue();
    setup.settings.set(PICKER_SET, "OP05").expect("set");
    let html = render_with(picker_page, setup.clone());
    assert!(html.contains("<option value=\"OP05\" selected"), "{html}");
    assert_eq!(setup.settings.get(PICKER_SET).as_deref(), Some("OP05"));
}

#[test]
fn a_set_the_catalogue_no_longer_offers_is_forgotten() {
    let setup = catalogue();
    setup.settings.set(PICKER_SET, "ZZ-99").expect("set");
    let html = render_with(picker_page, setup.clone());
    assert!(
        html.contains("<option value=\"\" selected"),
        "All sets is shown: {html}"
    );
    assert_eq!(setup.settings.get(PICKER_SET).as_deref(), Some(""), "and forgotten");
}

#[test]
fn with_no_catalogue_to_check_against_a_remembered_set_is_kept() {
    let setup = Setup::new();
    setup.settings.set(PICKER_SET, "OP05").expect("set");
    // rendered for its effect on the remembered set
    let _page = render_with(picker_page, setup.clone());
    assert_eq!(setup.settings.get(PICKER_SET).as_deref(), Some("OP05"));
}

#[test]
fn both_overlays_are_focusable_as_a_whole_so_a_click_on_their_text_keeps_their_keys() {
    let confirm = render_with(confirm_page, Setup::new());
    assert!(confirm.contains("data-testid=\"confirm\""), "{confirm}");
    assert!(confirm.contains("tabindex=\"-1\""), "{confirm}");
    let sheet = render_with(picker_page, Setup::new());
    assert!(sheet.contains("data-testid=\"leader-picker\""), "{sheet}");
    assert!(sheet.contains("tabindex=\"-1\""), "{sheet}");
}
