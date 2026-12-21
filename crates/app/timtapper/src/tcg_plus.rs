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
mod port;
mod queue;
mod rows;
mod vault;

use std::rc::Rc;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use timtapper_storage::SharedStore;
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_tcg_plus::{RunView, TcgPlusPort};

/// Starts the owner task and returns the port the screens use. Called once, from the app's root (its hooks).
#[must_use]
pub fn start(
    store: SharedStore,
    settings: Rc<dyn SettingsStore>,
    progress: Signal<RunView>,
    expired: Signal<bool>,
) -> Rc<dyn TcgPlusPort> {
    let link = link::Link::new(progress, expired);
    let (commands, receiver) = futures_channel::mpsc::unbounded();
    let owner = owner::Owner::new(store, Rc::clone(&settings), link.clone());
    spawn_forever(owner::run(owner, receiver));
    Rc::new(port::AppTcgPlus::new(commands, settings, link))
}

/// Provides the port to the screens, with the owner task started once for the app (called from the app's root: it
/// creates the run's and the expiry's signals there, so they outlive any screen).
pub fn provide(store: &SharedStore, settings: &Rc<dyn SettingsStore>) {
    let progress = use_signal(RunView::idle);
    let expired = use_signal(|| false);
    let port = use_hook(|| start(store.clone(), Rc::clone(settings), progress, expired));
    use_context_provider(move || port.clone());
}
