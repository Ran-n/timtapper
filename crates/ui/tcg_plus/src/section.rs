/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.874020
+ Revised: 	2026/12/27 06:08:11.881422
*/

//! Settings' Bandai TCG+ section: signed out, the sign-in (its failure in words); signed in, the account card (see
//! `account.rs`), and one muted line about what the sign-in is. Nothing shows on the web, where the app provides no port.

use std::rc::Rc;

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{Appearance, Notifier, Section, use_appearance, use_notifier};

use crate::account::AccountCard;
use crate::port::{TcgPlusPort, port};

/// The section, when the app offers TCG+ (not on the web).
#[component]
pub fn TcgPlusSection() -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let mut version = use_signal(|| 0_u64);
    // the account's cache is refreshed once per visit, when signed in; offline the cached one is shown
    let refresher = port.clone();
    let notifier = use_notifier();
    // once per visit: an effect with no reads runs once when the section appears (`use_future`'s tasks run in the
    // app's scope, so the signal written here would be hoisted out of this component)
    use_effect(move || {
        let port = refresher.clone();
        spawn(async move {
            if port.signed_in() {
                check_account(port.as_ref(), notifier, appearance, &mut version).await;
            }
        });
    });
    let _ = version();
    let title = appearance.tr("Bandai TCG+");
    rsx! {
        Section { title }
        if port.signed_in() {
            AccountCard { version }
            // nothing updates until the person signs in again, so it is said here too
            if *port.expired().read() {
                SignedOut { version }
            }
        } else {
            p { class: "text", {appearance.tr("Import your events from Bandai TCG+")} }
            SignedOut { version }
        }
        p { class: "text note", "data-testid": "tcg-plus-privacy",
            {appearance.tr("Reads your events from TCG+ and enters or withdraws only when you tap Enter or Withdraw; your sign-in stays on this device")}
        }
    }
}

/// Fetches the account again for the cache; a sign-in that expired is shown by the section itself.
async fn check_account(port: &dyn TcgPlusPort, notifier: Notifier, appearance: Appearance, version: &mut Signal<u64>) {
    match port.refresh_account().await {
        Ok(_) | Err(ImportReason::SignedOut) => *version.write() += 1,
        Err(reason) => {
            tracing::warn!(?reason, "TCG+ account not refreshed");
            notifier.error(appearance.with_tr(|tr| reason.label(tr)));
        }
    }
}

/// Signed out, or a sign-in that expired: the sign-in button, its failure, and the expiry line when the sign-in expired.
#[component]
fn SignedOut(version: Signal<u64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let expired = *port.expired().read();
    rsx! {
        if expired {
            p { class: "text error", role: "alert", "data-testid": "tcg-plus-expired",
                {appearance.tr("Your TCG+ sign-in has expired. Sign in again to keep importing.")}
            }
        }
        SignInButton { version }
    }
}

/// The sign-in button: busy while the window is open, and the failure in words when the sign-in fails.
#[component]
fn SignInButton(version: Signal<u64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let mut busy = use_signal(|| false);
    let mut failure = use_signal(|| None::<String>);
    let press = move |_| {
        if busy() {
            return;
        }
        busy.set(true);
        failure.set(None);
        let port = Rc::clone(&port);
        let lang = (appearance.lang)();
        spawn_forever(async move {
            let answer = port.sign_in(lang).await;
            busy.set(false);
            let mut version = version;
            match answer {
                Ok(()) => *version.write() += 1,
                Err(text) => failure.set(Some(text)),
            }
        });
    };
    let label = if busy() {
        appearance.tr("Signing in…")
    } else {
        appearance.tr("Sign in to Bandai TCG+")
    };
    rsx! {
        div { class: "buttons",
            button { class: if busy() { "tonal-button at-limit" } else { "tonal-button" },
                "aria-disabled": "{busy()}", "aria-busy": "{busy()}", "data-testid": "tcg-plus-sign-in",
                onclick: press,
                {label}
            }
        }
        if let Some(text) = failure() {
            p { class: "text error", role: "alert", "data-testid": "tcg-plus-sign-in-failed", "{text}" }
        }
    }
}
