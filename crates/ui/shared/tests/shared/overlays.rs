/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:51.211162
+ Revised: 	2026/12/22 20:20:20.563994
*/

//! The overlays, opened over a screen: the leader picker sheet and the confirm dialog are named dialogs, the keys
//! that close and move within them are the ones a keyboard user expects, and the picker remembers its filters and
//! forgets a set the catalogue no longer offers; the logo shown full screen is a named view with a way out.

use std::cell::{Cell, RefCell};

use dioxus::prelude::*;
use timtapper_catalog::{LeaderRecord, LeaderStore};
use timtapper_i18n::Lang;
use timtapper_prefs::{PICKER_QUERY, PICKER_SET};
use timtapper_ui_shared::{
    Action, Confirmer, KeyAction, PickRequest, Picker, Question, SHOWCASE, Services, SettingsStore, Showcase,
    key_action,
    test_support::{Harness, Setup, render_with},
    use_confirmer, use_picker, use_services, use_showcase,
};

/// Opens the picker when it first renders, as a screen does.
#[component]
fn OpenedPicker() -> Element {
    let picker = use_picker();
    use_hook(move || {
        picker.open(PickRequest {
            title: "Your leader".into(),
            scope: None,
            on_pick: Action::new(|_| {}),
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
            on_yes: Action::new(|()| {}),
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

thread_local! {
    /// The confirmer and the flag that decides whether the asking screen is still shown, for the test to drive.
    static GATE: RefCell<Option<(Confirmer, Signal<bool>)>> = const { RefCell::new(None) };
    /// How many times the question was answered yes.
    static ANSWERS: Cell<u32> = const { Cell::new(0) };
}

/// Shows the asking screen while its flag holds, and hands the test the flag.
#[component]
fn Gate() -> Element {
    let confirmer = use_confirmer();
    let shown = use_signal(|| true);
    GATE.with_borrow_mut(|gate| *gate = Some((confirmer, shown)));
    rsx! {
        if shown() {
            Asking {}
        }
    }
}

/// Asks a question when it first renders, with an answer that counts yes.
#[component]
fn Asking() -> Element {
    let confirmer = use_confirmer();
    use_hook(move || {
        confirmer.ask(Question {
            title: "Delete this event?".into(),
            body: String::new(),
            confirm: "Delete".into(),
            cancel: "Cancel".into(),
            on_yes: Action::new(|()| ANSWERS.with(|answers| answers.set(answers.get() + 1))),
        });
    });
    rsx! {}
}

#[test]
fn a_question_answered_after_its_asker_left_is_answered_without_a_panic() {
    ANSWERS.with(|answers| answers.set(0));
    let setup = Setup::new();
    let mut dom = VirtualDom::new_with_props(gate_page, setup);
    dom.rebuild_in_place();
    let (confirmer, shown) = GATE.with_borrow(|gate| gate.expect("the gate rendered"));
    dom.in_scope(ScopeId::ROOT, || shown.clone().set(false));
    dom.process_events();
    let _ = dom.render_immediate_to_vec();
    dom.in_scope(ScopeId::ROOT, || confirmer.answer_yes());
    assert_eq!(ANSWERS.with(Cell::get), 1, "the yes ran once");
}

fn gate_page(setup: Setup) -> Element {
    rsx! { Harness { setup, Gate {} } }
}

thread_local! {
    /// The services and the picker the opened sheet's screen holds, for the test to change the catalogue and reopen it.
    static SHEET: RefCell<Option<(Services, Picker)>> = const { RefCell::new(None) };
}

/// Opens the picker as it first renders, and hands the test the services and the picker.
#[component]
fn OpenedSheet() -> Element {
    let (services, picker) = (use_services(), use_picker());
    use_hook(move || {
        picker.open(PickRequest {
            title: "Your leader".into(),
            scope: None,
            on_pick: Action::new(|_| {}),
        });
        SHEET.with_borrow_mut(|held| *held = Some((services.clone(), picker)));
    });
    rsx! {}
}

fn opened_sheet(setup: Setup) -> Element {
    rsx! { Harness { setup, OpenedSheet {} } }
}

#[test]
fn the_catalogue_is_read_when_the_sheet_opens_and_not_on_each_redraw() {
    let setup = catalogue();
    let mut dom = VirtualDom::new_with_props(opened_sheet, setup.clone());
    dom.rebuild_in_place();
    let (services, picker) = SHEET.with_borrow(Clone::clone).expect("the screen held its services");
    let added = LeaderRecord {
        code: "OP09-001".into(),
        name: "Added while open".into(),
        set_code: "OP09".into(),
        set_name: None,
        colors: vec!["Red".into()],
    };
    let mut store = setup.store.clone();
    store.upsert_leaders(&[added]).expect("added");
    dom.in_scope(ScopeId::ROOT, || services.changed());
    dom.process_events();
    let _ = dom.render_immediate_to_vec();
    let redrawn = dioxus_ssr::render(&dom);
    assert!(
        !redrawn.contains("OP09-001"),
        "a redraw read the catalogue again: {redrawn}"
    );
    dom.in_scope(ScopeId::ROOT, || {
        picker.dismiss();
        picker.open(PickRequest {
            title: "Your leader".into(),
            scope: None,
            on_pick: Action::new(|_| {}),
        });
    });
    dom.process_events();
    let _ = dom.render_immediate_to_vec();
    let reopened = dioxus_ssr::render(&dom);
    assert!(reopened.contains("OP09-001"), "a new opening reads it: {reopened}");
}

/// Shows the app's logo full screen when it first renders, as a tap on About's logo does.
#[component]
fn ShownLogo() -> Element {
    let showcase = use_showcase();
    use_hook(move || showcase.show());
    rsx! {}
}

fn shown_logo(setup: Setup) -> Element {
    rsx! { Harness { setup, ShownLogo {} } }
}

#[test]
fn the_logo_full_screen_is_a_named_modal_view_with_a_way_out() {
    let html = render_with(shown_logo, Setup::new());
    let view = &html[html.find("data-testid=\"showcase\"").expect("the view")..];
    for part in [
        "role=\"dialog\"",
        "aria-modal=\"true\"",
        "aria-label=\"Timtapper\"",
        "tabindex=\"-1\"",
        "class=\"champion cheer-a\"",
        "data-testid=\"showcase-close\"",
        "aria-label=\"Close\"",
        ">Timtapper</p>",
    ] {
        assert!(html.contains(part), "{part}: {view}");
    }
    assert!(
        html.contains(&format!("id=\"{SHOWCASE}\"")),
        "Back finds it by its id: {view}"
    );
}

#[test]
fn the_close_button_is_named_in_each_language() {
    for (lang, close) in [(Lang::Es, "Cerrar"), (Lang::Gl, "Pechar")] {
        let mut setup = Setup::new();
        setup.lang = lang;
        let html = render_with(shown_logo, setup);
        assert!(html.contains(&format!("aria-label=\"{close}\"")), "{lang:?}: {html}");
    }
}

#[test]
fn nothing_is_shown_full_screen_until_asked() {
    let html = render_with(|setup: Setup| rsx! { Harness { setup } }, Setup::new());
    assert!(!html.contains("showcase"), "{html}");
}

thread_local! {
    /// The showcase of the screen below, for the test to drive.
    static SHOWN: RefCell<Option<Showcase>> = const { RefCell::new(None) };
}

#[component]
fn HandsShowcase() -> Element {
    let showcase = use_showcase();
    use_hook(move || {
        showcase.show();
        SHOWN.with_borrow_mut(|shown| *shown = Some(showcase));
    });
    rsx! {}
}

#[test]
fn closing_takes_the_logo_off_and_a_second_close_does_nothing() {
    let mut dom = VirtualDom::new_with_props(
        |setup: Setup| rsx! { Harness { setup, HandsShowcase {} } },
        Setup::new(),
    );
    dom.rebuild_in_place();
    let showcase = SHOWN.with_borrow(|shown| shown.expect("the screen showed it"));
    assert!(dom.in_scope(ScopeId::ROOT, || showcase.showing()));
    dom.in_scope(ScopeId::ROOT, || showcase.close());
    assert!(!dom.in_scope(ScopeId::ROOT, || showcase.showing()));
    dom.in_scope(ScopeId::ROOT, || showcase.close());
    assert!(!dom.in_scope(ScopeId::ROOT, || showcase.showing()));
}
