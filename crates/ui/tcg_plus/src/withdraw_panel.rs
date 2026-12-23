/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:40:00.000000
+ Revised: 	2026/12/23 15:00:26.839412
*/

//! The withdrawal of an entered Upcoming row (item 56): **Withdraw** shows an inline confirm line first, since it can
//! lose the place. The withdrawal is sent once; when the app has no route for it, the event's TCG+ page is offered
//! instead, and a withdrawal re-reads the Upcoming tab.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_tcg_import::{ImportReason, WithdrawAnswer, event_page};
use timtapper_ui_shared::use_appearance;

use crate::port::{TcgPlusPort, port};

/// The withdrawal's answer, or the reason it failed.
type Outcome = Option<Result<WithdrawAnswer, ImportReason>>;

/// The withdrawal of the entered event `tcg_id`, titled `title` in the confirm line.
#[component]
pub fn WithdrawPanel(tcg_id: i64, title: String, reload: Signal<u64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let mut confirm = use_signal(|| false);
    let outcome: Signal<Outcome> = use_signal(|| None);
    if let Some(result) = outcome() {
        return rsx! { WithdrawOutcome { tcg_id, result } };
    }
    if !confirm() {
        return rsx! {
            button { class: "text-button danger", "data-testid": "tcg-plus-withdraw", onclick: move |_| confirm.with_mut(|asked| *asked = true),
                {appearance.tr("Withdraw")}
            }
        };
    }
    let question = appearance.with_tr(|tr| fill(&tr("Withdraw from {title}?"), &[("title", &title)]));
    rsx! {
        p { class: "text", role: "alert", "data-testid": "tcg-plus-withdraw-confirm", "{question}" }
        button { class: "filled-button danger", "data-testid": "tcg-plus-withdraw-yes",
            onclick: move |_| send(Rc::clone(&port), tcg_id, outcome, reload),
            {appearance.tr("Withdraw")}
        }
        button { class: "text-button", onclick: move |_| confirm.with_mut(|asked| *asked = false), {appearance.tr("Keep my place")} }
    }
}

/// Sends the withdrawal once and keeps its answer; a withdrawal re-reads the Upcoming tab.
fn send(port: Rc<dyn TcgPlusPort>, tcg_id: i64, outcome: Signal<Outcome>, mut reload: Signal<u64>) {
    spawn(async move {
        let result = port.withdraw(tcg_id).await;
        if matches!(result, Ok(WithdrawAnswer::Withdrawn)) {
            reload.with_mut(|n| *n += 1);
        }
        let mut outcome = outcome;
        outcome.set(Some(result));
    });
}

/// The withdrawal's answer: withdrawn, the TCG+ page to do it there, or the reason it failed.
#[component]
fn WithdrawOutcome(tcg_id: i64, result: Result<WithdrawAnswer, ImportReason>) -> Element {
    let appearance = use_appearance();
    match result {
        Ok(WithdrawAnswer::Withdrawn) => {
            let line = appearance.tr("You're withdrawn.");
            rsx! { p { class: "text", role: "status", "data-testid": "tcg-plus-withdraw-result", "{line}" } }
        }
        Ok(WithdrawAnswer::OnSite) => {
            let page = event_page(tcg_id);
            rsx! {
                p { class: "text", role: "status", "data-testid": "tcg-plus-withdraw-result",
                    {appearance.tr("TCG+ has no way to withdraw you from here. Withdraw on TCG+'s page.")} " "
                    a { href: "{page}", target: "_blank", rel: "noopener", {appearance.tr("Open the TCG+ page")} }
                }
            }
        }
        Err(reason) => {
            let why = appearance.with_tr(|tr| reason.call_label(tr));
            rsx! { p { class: "text error", role: "alert", "data-testid": "tcg-plus-withdraw-result", "{why}" } }
        }
    }
}
