/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:18.904347
+ Revised: 	2026/12/21 16:10:30.675266
*/

//! Bandai TCG+ in the app (native targets; the web has none): the sign-in's secret store, the import queue in the
//! settings, the owner task that runs the client and the importer, and the port the screens use. `start` wires them.

mod link;
mod live;
mod owner;
#[cfg(test)]
mod owner_tests;
mod port;
mod queue;
mod rows;
mod setup;
mod vault;

use std::rc::Rc;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use timtapper_storage::SharedStore;
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_tcg_plus::{RunView, TcgPlusPort};

/// Starts the owner task and returns the port the screens use. Called once, from the app's root (its hooks). The owner
/// reports to `signals`; the build's wiring (TCG+'s address, the pause, the secret store) comes from `setup`.
#[must_use]
pub fn start(store: SharedStore, settings: Rc<dyn SettingsStore>, signals: link::Signals) -> Rc<dyn TcgPlusPort> {
    let wiring = setup::wiring();
    let vault = wiring.vault.clone();
    let link = link::Link::new(Rc::new(signals));
    let (commands, receiver) = futures_channel::mpsc::unbounded();
    let owner = owner::Owner::new(store, Rc::clone(&settings), link.clone(), wiring);
    spawn_forever(owner::run(owner, receiver));
    Rc::new(port::AppTcgPlus::new(port::PortParts {
        commands,
        settings,
        link,
        vault,
        signals,
    }))
}

/// Provides the port to the screens, with the owner task started once for the app (called from the app's root: it
/// creates the run's and the expiry's signals there, so they outlive any screen).
pub fn provide(store: &SharedStore, settings: &Rc<dyn SettingsStore>) {
    let progress = use_signal(RunView::idle);
    let expired = use_signal(|| false);
    let port = use_hook(|| start(store.clone(), Rc::clone(settings), link::Signals { progress, expired }));
    use_context_provider(move || port.clone());
}
