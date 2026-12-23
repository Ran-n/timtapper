/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.586037
+ Revised: 	2026/12/23 03:42:16.795281
*/

//! Driving the event screen in a test: a database with a few leaders and an event, the screen rendered inside the
//! app's contexts, and a step that acts as a person would (through the screen's [`Edits`], the confirm dialog and the
//! leader picker) before the page is rendered again.

use std::{collections::BTreeMap, rc::Rc};

use dioxus::prelude::*;
use timtapper_catalog::{Leader, LeaderRecord, LeaderStore};
use timtapper_events::{Event, EventStore, EventType, NewEvent};
use timtapper_storage::SharedStore;
use timtapper_ui_event::{Edits, EventPage};
use timtapper_ui_shared::{
    Confirmer, Picker,
    test_support::{Harness, Setup, render_with},
    use_appearance, use_confirmer, use_notifier, use_picker, use_services,
};

/// What a step can reach: the screen's edits, the event as stored, the dialog and the picker.
pub struct Hands {
    /// The screen's edits.
    pub edits: Edits,
    /// The event as stored when the step runs.
    pub event: Event,
    /// The confirm dialog.
    pub confirmer: Confirmer,
    /// The leader picker.
    pub picker: Picker,
}

/// A step, run once after the first render.
#[derive(Clone)]
pub struct Step(Rc<dyn Fn(&Hands)>);

impl PartialEq for Step {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone)]
struct Scene {
    setup: Setup,
    id: i64,
    step: Option<Step>,
}

impl PartialEq for Scene {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.setup == other.setup
    }
}

/// The catalogue the tests pick from: Zoro (red), Doflamingo (blue/purple), Nami (blue), Kid (red/green).
pub fn leaders() -> Vec<LeaderRecord> {
    let leader = |code: &str, name: &str, set: &str, colors: &[&str]| LeaderRecord {
        code: code.into(),
        name: name.into(),
        set_code: set.into(),
        set_name: None,
        colors: colors.iter().map(|c| (*c).to_owned()).collect(),
    };
    vec![
        leader("OP01-001", "Roronoa Zoro", "OP01", &["Red"]),
        leader("OP01-060", "Donquixote Doflamingo", "OP01", &["Blue", "Purple"]),
        leader("OP01-024", "Nami", "OP01", &["Blue"]),
        leader("OP05-001", "Eustass\"Captain\"Kid", "OP05", &["Red", "Green"]),
    ]
}

/// A setup whose database holds [`leaders`] and one locals named `name`; the event's id.
pub fn with_event(name: &str) -> (Setup, i64) {
    let setup = Setup::new();
    let mut store = setup.store.clone();
    store.upsert_leaders(&leaders()).expect("leaders");
    let event = store
        .create_event(&NewEvent {
            name: name.into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-10-05".into(),
            leader: Some("OP01-001".into()),
        })
        .expect("created");
    (setup, event.id)
}

/// The catalogue's leader with card code `code`.
pub fn leader(store: &SharedStore, code: &str) -> Leader {
    let all: BTreeMap<String, Leader> = store
        .leaders()
        .expect("leaders")
        .into_iter()
        .map(|l| (l.code.clone(), l))
        .collect();
    all[code].clone()
}

#[component]
fn Acting(id: i64, step: Option<Step>) -> Element {
    let edits = Edits {
        id,
        services: use_services(),
        appearance: use_appearance(),
        notifier: use_notifier(),
        confirmer: use_confirmer(),
        refusals: use_signal(|| 0),
    };
    let (confirmer, picker) = (use_confirmer(), use_picker());
    use_hook(move || {
        if let Some(step) = step {
            let event = edits.services.store.event(id).expect("the event");
            (step.0)(&Hands {
                edits,
                event,
                confirmer,
                picker,
            });
        }
    });
    let menu = use_signal(|| false);
    let merged = use_signal(|| None::<i64>);
    rsx! { EventPage { id, on_back: Callback::new(|()| {}), menu, merged } }
}

/// The screen of event `id` once `step` has run, as HTML.
pub fn after(setup: &Setup, id: i64, step: impl Fn(&Hands) + 'static) -> String {
    render_scene(Scene {
        setup: setup.clone(),
        id,
        step: Some(Step(Rc::new(step))),
    })
}

/// The screen of event `id` as first shown, as HTML.
pub fn page(setup: &Setup, id: i64) -> String {
    render_scene(Scene {
        setup: setup.clone(),
        id,
        step: None,
    })
}

fn render_scene(scene: Scene) -> String {
    render_with(
        |s: Scene| rsx! { Harness { setup: s.setup.clone(), Routed { scene: s } } },
        scene,
    )
}

/// Event `id` as stored.
pub fn stored(setup: &Setup, id: i64) -> Event {
    setup.store.event(id).expect("the event")
}

/// The addresses the screen is shown under: the event's own, and anywhere else (where a missing event is sent, as
/// the app sends it to the list).
#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
enum Probe {
    #[route("/event/:id")]
    Shown { id: i64 },
    #[route("/:..rest")]
    Elsewhere { rest: Vec<String> },
}

/// The event's own address: the screen, acting first when the scene has a step.
#[component]
fn Shown(id: i64) -> Element {
    let scene = use_context::<Scene>();
    rsx! { Acting { id, step: scene.step } }
}

#[component]
fn Elsewhere(rest: Vec<String>) -> Element {
    let _ = rest;
    rsx! {}
}

/// The scene's router, on the event's address; the scene is provided to the screen through context.
#[component]
fn Routed(scene: Scene) -> Element {
    use_context_provider(|| scene.clone());
    use_hook(move || {
        let path = format!("/event/{}", scene.id);
        dioxus::history::provide_history_context(Rc::new(dioxus::history::MemoryHistory::with_initial_path(path)));
    });
    rsx! { Router::<Probe> {} }
}
