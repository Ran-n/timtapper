/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:18.904347
+ Revised: 	2026/12/23 15:00:22.355338
*/

//! Bandai TCG+ in the app (native targets; the web has none): the sign-in's secret store, the import queue in the
//! settings, the owner task that runs the client and the importer, and the port the screens use. `start` wires them.

mod email;
mod entry_map;
mod kept;
mod link;
mod live;
mod owner;
mod owner_entry;
#[cfg(test)]
mod owner_entry_tests;
mod owner_follow;
mod owner_jobs;
mod owner_kept;
#[cfg(test)]
mod owner_kept_tests;
mod owner_merge;
mod owner_report;
#[cfg(test)]
mod owner_tests;
mod owner_upcoming;
#[cfg(test)]
mod owner_upcoming_tests;
mod port;
mod queue;
mod rows;
mod sets;
mod setup;
mod sign_in;
mod upcoming;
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
    let email = email::RememberedEmail::new(vault::email_store());
    let link = link::Link::new(Rc::new(signals));
    let (commands, receiver) = futures_channel::mpsc::unbounded();
    let owner = owner::Owner::new(store, Rc::clone(&settings), link.clone(), wiring);
    spawn_forever(owner::run(owner, receiver));
    Rc::new(port::AppTcgPlus::new(port::PortParts {
        commands,
        settings,
        link,
        vault,
        email,
        signals,
    }))
}

/// Provides the port to the screens, with the owner task started once for the app (called from the app's root: it
/// creates the run's and the expiry's signals there, so they outlive any screen).
pub fn provide(store: &SharedStore, settings: &Rc<dyn SettingsStore>) {
    // owned by the root scope: the owner task that writes them runs there, and they outlive this screen's scope
    let progress = use_hook(|| Signal::new_in_scope(RunView::idle(), dioxus::core::ScopeId::ROOT));
    let expired = use_hook(|| Signal::new_in_scope(false, dioxus::core::ScopeId::ROOT));
    let importing = use_hook(|| Signal::new_in_scope(None, dioxus::core::ScopeId::ROOT));
    let port = use_hook(|| {
        start(
            store.clone(),
            Rc::clone(settings),
            link::Signals {
                progress,
                expired,
                importing,
            },
        )
    });
    use_context_provider(move || port.clone());
}
