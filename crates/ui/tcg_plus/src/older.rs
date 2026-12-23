/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:51:16.967043
+ Revised: 	2026/12/22 23:51:16.967043
*/

//! The end of the kept list (item 35): "Load older events" loads the next page of past events, by itself too when the
//! person scrolls within one screen of the end; "That's all" when TCG+'s total is reached. A failed load keeps the list
//! on screen and says why.

use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;
use timtapper_ui_shared::use_appearance;

use crate::port::{TcgPlusPort, port};
use crate::rows::Ui;
use crate::screen::Load;

/// The element the page watches: when it comes within a screen of the view, older events load.
const SENTINEL: &str = "tcg-plus-older-sentinel";

/// Watches the sentinel and tells Rust each time it comes into view (one screen ahead of it).
const OBSERVE: &str = "const el = document.getElementById('tcg-plus-older-sentinel');
if (el) {
    new IntersectionObserver((entries) => {
        if (entries.some((entry) => entry.isIntersecting)) { dioxus.send(true); }
    }, { rootMargin: '0px 0px 100% 0px' }).observe(el);
}";

/// The line at the end of the kept list: "Load older events" (with the automatic load), "Loading older events…" while
/// a page is read, or "That's all" when TCG+'s total is reached.
#[component]
pub fn OlderRow(ui: Ui, more: bool) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    if !more {
        return rsx! {
            p { class: "text", "data-testid": "tcg-plus-end", {appearance.tr("That's all")} }
        };
    }
    let busy = *ui.older.read();
    if busy {
        return rsx! {
            p { class: "text", role: "status", "data-testid": "tcg-plus-older-loading",
                {appearance.tr("Loading older events…")}
            }
        };
    }
    let asked = Rc::clone(&port);
    rsx! {
        div { class: "buttons",
            button { class: "tonal-button", "data-testid": "tcg-plus-load-older",
                onclick: move |_| load_older(Rc::clone(&asked), ui),
                {appearance.tr("Load older events")}
            }
        }
        AutoLoad { ui }
    }
}

/// The sentinel below the list and its watcher. The watcher is made again after each read of the list, and only once
/// the list is ready: a failed load waits for the person's tap, so a refused call is never repeated by itself.
#[component]
fn AutoLoad(ui: Ui) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let mut watch = use_signal(|| None::<Task>);
    use_effect(move || {
        let ready = matches!(*ui.load.read(), Load::Ready(_));
        let port = Rc::clone(&port);
        let next = ready.then(|| {
            spawn(async move {
                let mut seen = document::eval(OBSERVE);
                while seen.recv::<bool>().await.is_ok() {
                    load_older(Rc::clone(&port), ui);
                }
            })
        });
        if let Some(previous) = watch.write().take() {
            previous.cancel();
        }
        *watch.write() = next;
    });
    rsx! {
        div { id: SENTINEL, "data-testid": "tcg-plus-older-sentinel" }
    }
}

/// Reads the next page of older events into the kept list. One at a time: a second ask while one is read does nothing.
fn load_older(port: Rc<dyn TcgPlusPort>, ui: Ui) {
    let mut older = ui.older;
    if *older.peek() {
        return;
    }
    older.set(true);
    let mut load = ui.load;
    spawn(async move {
        let answer = port.older_listing().await;
        older.set(false);
        match answer {
            Ok(view) => load.set(Load::Ready(view)),
            Err(reason) => {
                tracing::warn!(?reason, "older TCG+ events not loaded");
                let shown = load.peek().view().cloned();
                load.set(match shown {
                    Some(view) => Load::Kept(view, reason),
                    None => Load::Failed(reason),
                });
            }
        }
    });
}
