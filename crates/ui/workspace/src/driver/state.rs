/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:34:50.710106
+ Revised: 	2026/12/20 02:58:46.769314
*/

//! The UI's state for the rendered tests (feature `test-driver`, never in a release): a hidden JSON element,
//! `#timtapper-state`, that a test reads instead of guessing state from pixels. It names the screen (the route's
//! path) and its generation (a reset rebuilds every screen), the stored events in the list's order, the language,
//! theme and mode, the latest notice, and how many writes the store has had. Being inside the router, it also goes
//! where a test's `go` command asked. Without the feature it renders nothing.

use dioxus::prelude::*;

/// Nothing: a release has no test driver.
#[cfg(not(feature = "test-driver"))]
#[component]
pub fn DriverState() -> Element {
    rsx! {}
}

/// The state element; sits on every screen.
#[cfg(feature = "test-driver")]
#[component]
pub fn DriverState() -> Element {
    use serde_json::json;
    use timtapper_events::EventStore;
    use timtapper_ui_shared::{use_appearance, use_notifier, use_services};

    use super::commands::{Generation, Goto};
    use crate::routes::Route;

    // every hook runs before the early return below, so the hook count never depends on the contexts
    let route = use_route::<Route>();
    let appearance = use_appearance();
    let notifier = use_notifier();
    let services = use_services();
    // the driver's channel is started by the app's root (`use_driver`); a screen rendered without it (the SSR tests,
    // built with this feature when cargo unifies features) has no state to report
    let channel = try_use_context::<Goto>();
    let generation_of = try_use_context::<Generation>();
    use_effect(move || {
        let Some(Goto(mut goto)) = channel else { return };
        let Some(target) = goto() else { return };
        goto.set(None);
        navigator().replace(target.as_str());
    });
    let (Some(_), Some(Generation(generation))) = (channel, generation_of) else {
        return rsx! {};
    };
    let events = services.read(EventStore::events).unwrap_or_default();
    let notice = notifier.latest().map(|n| n.text);
    let state = json!({
        "screen": route.to_string(),
        "generation": generation(),
        "events": events.iter().map(|e| json!({"id": e.id, "name": e.name, "rounds": e.rounds.len()})).collect::<Vec<_>>(),
        "lang": (appearance.lang)().code(),
        "theme": (appearance.theme)().key,
        "mode": (appearance.mode)().key(),
        "notice": notice,
        "writes": (services.revision)(),
    });
    rsx! {
        script { id: "timtapper-state", r#type: "application/json", "{state}" }
    }
}
