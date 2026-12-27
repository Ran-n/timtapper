/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:30:00.000000
+ Revised: 	2026/12/27 06:08:10.841676
*/

//! Settings' signed-in Bandai TCG+ account card: the player's initial, name and member number; the live-notices and
//! remember-e-mail switches; and a quiet "Sign out" that asks inline first (imported events stay). Also the initial
//! badge the Events top bar and the From TCG+ screen share.

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_ui_shared::use_appearance;
use unicode_segmentation::UnicodeSegmentation;

use crate::port::{Account, LiveNotices, port};
use crate::remember::RememberSwitch;

/// The initial of a player's name: its first whole grapheme (after trimming), uppercased. `None` for an empty name.
#[must_use]
pub fn initial_of(name: &str) -> Option<String> {
    let first = name.trim().graphemes(true).next()?;
    Some(first.to_uppercase())
}

/// A round badge with the initial; `variant` is the CSS size (`card` for Settings, `bar` for the top bar).
#[component]
pub fn InitialBadge(initial: String, variant: String) -> Element {
    rsx! {
        span { class: "initial-badge {variant}", "aria-hidden": "true", "{initial}" }
    }
}

/// The signed-in account card (Settings). Its name is the cache, so it shows offline too.
#[component]
pub fn AccountCard(version: Signal<u64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let account = port.account().unwrap_or(Account {
        name: None,
        member: None,
    });
    let initial = account.name.as_deref().and_then(initial_of);
    let who = account
        .name
        .clone()
        .unwrap_or_else(|| appearance.tr("Bandai TCG+ account"));
    let member = account
        .member
        .as_ref()
        .map(|member| appearance.with_tr(|tr| fill(&tr("Member {member}"), &[("member", member)])));
    rsx! {
        section { class: "card account-card", "data-testid": "tcg-plus-account",
            div { class: "account-head",
                if let Some(initial) = initial {
                    InitialBadge { initial, variant: "card" }
                }
                div { class: "account-who",
                    p { class: "account-name", "data-testid": "tcg-plus-who", "{who}" }
                    if let Some(member) = member {
                        span { class: "caption", "data-testid": "tcg-plus-member", "{member}" }
                    }
                }
            }
            NoticesSwitch { version }
            RememberSwitch { version }
            SignOut { version }
        }
    }
}

/// The live-notices switch, and the one line when the system blocks the notifications it needs.
#[component]
fn NoticesSwitch(version: Signal<u64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let notices = port.live_notices();
    let blocked = notices && port.system_notices_blocked();
    let toggle = move |event: FormEvent| {
        let next = if event.checked() {
            LiveNotices::On
        } else {
            LiveNotices::Off
        };
        port.set_live_notices(next);
        let mut version = version;
        *version.write() += 1;
    };
    rsx! {
        label { class: "switch switch-row", "data-testid": "tcg-plus-live-notices",
            input { r#type: "checkbox", role: "switch", checked: notices, onchange: toggle }
            span { class: "switch-track" }
            span { class: "switch-text",
                span { class: "switch-title", {appearance.tr("Live notices")} }
                span { class: "caption", {appearance.tr("Round pairings and your finish, while an event runs")} }
            }
        }
        if blocked {
            p { class: "caption error", "data-testid": "tcg-plus-notices-blocked",
                {appearance.tr("Notifications are off in the system settings: allow them for Timtapper to see live notices outside the app.")}
            }
        }
        if cfg!(target_os = "android") {
            p { class: "caption", "data-testid": "tcg-plus-android-follow",
                {appearance.tr("On Android, open Timtapper when you get to an event: from an hour before it starts, it is followed also when you leave the app.")}
            }
        }
    }
}

/// "Sign out": a small text button; pressed, it asks inline (no dialog) and keeps the sign-in until the person confirms.
#[component]
fn SignOut(version: Signal<u64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let mut asking = use_signal(|| false);
    if !asking() {
        return rsx! {
            div { class: "account-actions",
                button { class: "text-button", "data-testid": "tcg-plus-sign-out", onclick: move |_| asking.set(true),
                    {appearance.tr("Sign out")}
                }
            }
        };
    }
    let confirm = move |_| {
        port.sign_out();
        asking.set(false);
        let mut version = version;
        *version.write() += 1;
    };
    rsx! {
        div { class: "account-actions confirm-row", role: "group",
            p { class: "caption", {appearance.tr("Events you imported stay on this device after you sign out.")} }
            button { class: "text-button", "data-testid": "tcg-plus-sign-out-cancel", onclick: move |_| asking.set(false),
                {appearance.tr("Cancel")}
            }
            button { class: "tonal-button", "data-testid": "tcg-plus-sign-out-confirm", onclick: confirm,
                {appearance.tr("Sign out")}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::initial_of;

    #[test]
    fn the_initial_is_the_first_letter_uppercased_after_trimming() {
        assert_eq!(initial_of("  ana ejemplo").as_deref(), Some("A"));
        assert_eq!(initial_of("émile").as_deref(), Some("É"));
    }

    #[test]
    fn an_emoji_or_a_combined_letter_is_one_whole_grapheme() {
        assert_eq!(initial_of("👍 fan").as_deref(), Some("👍"));
        assert_eq!(initial_of("e\u{301}cole").as_deref(), Some("E\u{301}"));
    }

    #[test]
    fn an_empty_or_blank_name_has_no_initial() {
        assert_eq!(initial_of(""), None);
        assert_eq!(initial_of("   "), None);
    }
}
