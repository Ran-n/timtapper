/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.874020
+ Revised: 	2026/12/22 20:48:39.293590
*/

//! Settings' Bandai TCG+ section: signed out, the sign-in (its failure in words); signed in, the player's name and
//! member number (kept for offline use), sign out, the live-notices switch, and the privacy line. Nothing shows on the
//! web, where the app provides no port.

use std::rc::Rc;

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{Appearance, Notifier, Section, use_appearance, use_notifier};

use crate::port::{Account, LiveNotices, TcgPlusPort, port};
use crate::remember::RememberSwitch;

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
        p { class: "text", {appearance.tr("Bandai TCG+ shows your events, pairings and standings. Timtapper signs in to it in a window and only reads from it.")} }
        if port.signed_in() {
            SignedIn { version }
        } else {
            SignedOut { version }
        }
        p { class: "text note", "data-testid": "tcg-plus-privacy",
            {appearance.tr("Your TCG+ sign-in stays on this device; Timtapper only reads your events from TCG+.")}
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

/// Signed out: the sign-in button, its failure, and the expiry line when the sign-in expired.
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

/// Signed in: the name and member number (the cache, offline too), sign out, and the live-notices switch.
#[component]
fn SignedIn(version: Signal<u64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let account = port.account().unwrap_or(Account {
        name: None,
        member: None,
    });
    let notices = port.live_notices();
    let (sign_out_port, notice_port) = (Rc::clone(&port), Rc::clone(&port));
    let sign_out = move |_| {
        sign_out_port.sign_out();
        let mut version = version;
        *version.write() += 1;
    };
    let toggle = move |_| {
        let next = if notices { LiveNotices::Off } else { LiveNotices::On };
        notice_port.set_live_notices(next);
        let mut version = version;
        *version.write() += 1;
    };
    let notice_label = if notices {
        appearance.tr("Turn live notices off")
    } else {
        appearance.tr("Turn live notices on")
    };
    rsx! {
        AccountLines { account }
        RememberSwitch { version }
        p { class: "text note", {appearance.tr("While an event is open and running, Timtapper says when a round is paired and when the event ends: in the app, and as a system notification when you're in another app.")} }
        if notices && port.system_notices_blocked() {
            p { class: "text note", "data-testid": "tcg-plus-notices-blocked", {appearance.tr("Notifications are off in the system settings: allow them for Timtapper to see live notices outside the app.")} }
        }
        div { class: "buttons",
            button { class: "tonal-button", "data-testid": "tcg-plus-live-notices", onclick: toggle, "{notice_label}" }
            button { class: "tonal-button", "data-testid": "tcg-plus-sign-out", onclick: sign_out,
                {appearance.tr("Sign out")}
            }
        }
        p { class: "text note", "data-testid": "tcg-plus-kept", {appearance.tr("Events you imported stay on this device after you sign out.")} }
    }
}

/// The signed-in player's name and member number (the cache, so they show offline too).
#[component]
fn AccountLines(account: Account) -> Element {
    let appearance = use_appearance();
    let who = match &account.name {
        Some(name) => appearance.with_tr(|tr| timtapper_i18n::fill(&tr("Signed in as {name}"), &[("name", name)])),
        None => appearance.tr("Signed in to Bandai TCG+"),
    };
    let member = account.member.as_ref().map(|member| {
        appearance.with_tr(|tr| timtapper_i18n::fill(&tr("Member number {member}"), &[("member", member)]))
    });
    rsx! {
        p { class: "text", "data-testid": "tcg-plus-who", "{who}" }
        if let Some(member) = member {
            p { class: "text", "data-testid": "tcg-plus-member", "{member}" }
        }
    }
}
