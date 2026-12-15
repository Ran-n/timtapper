/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 20:42:42.394771
+ Revised: 	2026/12/15 14:06:32.529902
*/

//! A licence's text, read in place: About's own licence and every one the Credits page names. Each text is an asset fetched
//! when its section first opens (`packaging/licences.py` writes them), so none weighs on the start.

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_ui_shared::{InFlight, use_appearance};

/// How a licence's text is shown: as plain text, or as HTML from the app's own asset (the Rust crates' list).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum LicenceBody {
    #[default]
    Text,
    Html,
}

/// A licence's text, read in place: fetched the first time its section opens. Opening it again while the fetch runs
/// starts no second one, and a text already read is shown as it was.
#[component]
pub fn LicenceText(title: String, url: String, #[props(default)] body: LicenceBody, testid: String) -> Element {
    let appearance = use_appearance();
    let text = use_signal(|| None::<Result<String, String>>);
    let busy = InFlight::new(use_signal(|| false));
    let open = move |_| {
        if text.peek().is_some() {
            return;
        }
        let Some(claim) = busy.claim() else {
            return;
        };
        let url = url.clone();
        // spawn_forever, not spawn: the fetch may still be running when Settings is left
        spawn_forever(async move {
            let _claim = claim;
            let outcome = fetch_text(&url).await;
            if let Err(error) = &outcome {
                tracing::warn!(%error, "a licence text didn't open");
            }
            store_outcome(text, outcome);
        });
    };
    rsx! {
        details { class: "licence", "data-testid": "{testid}", ontoggle: open,
            summary { "{title}" }
            match text() {
                None => rsx! { p { class: "text muted", {appearance.tr("Opening…")} } },
                Some(Ok(shown)) if body == LicenceBody::Html => rsx! { div { class: "licence-body", dangerous_inner_html: shown } },
                Some(Ok(shown)) => rsx! { pre { class: "licence-body", "{shown}" } },
                Some(Err(_)) => rsx! { p { class: "text error", role: "alert", {appearance.tr("Could not open this text")} } },
            }
        }
    }
}

/// Stores a fetch's outcome. When the screen went meanwhile, the signal is gone with it: nothing is shown, and the text
/// is fetched again the next time the licence is opened, so the outcome is only logged.
fn store_outcome(mut text: Signal<Option<Result<String, String>>>, outcome: Result<String, String>) {
    match text.try_write() {
        Ok(mut slot) => *slot = Some(outcome),
        Err(why) => tracing::info!(error = ?why, "a licence text was read after its screen went"),
    }
}

/// The text at `url`, one of the app's own assets.
async fn fetch_text(url: &str) -> Result<String, String> {
    let quoted = serde_json::to_string(url).map_err(|e| e.to_string())?;
    let script = format!(
        "try {{ const r = await fetch({quoted}); if (!r.ok) throw new Error('HTTP ' + r.status); \
         dioxus.send({{ text: await r.text() }}); }} catch (e) {{ dioxus.send({{ error: String(e) }}); }}"
    );
    let answer: serde_json::Value = document::eval(&script).recv().await.map_err(|e| e.to_string())?;
    match (answer.get("text"), answer.get("error")) {
        (Some(serde_json::Value::String(text)), _) => Ok(text.clone()),
        (_, Some(error)) => Err(error.to_string()),
        _ => Err("no answer".into()),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use dioxus::prelude::*;

    use super::store_outcome;

    type Slot = Signal<Option<Result<String, String>>>;

    thread_local! {
        /// The signal the test's screen made, kept past its drop to show what a late read finds.
        static SLOT: RefCell<Option<Slot>> = const { RefCell::new(None) };
    }

    #[component]
    fn Screen() -> Element {
        let text: Slot = use_signal(|| None);
        SLOT.with_borrow_mut(|slot| *slot = Some(text));
        rsx! { "screen" }
    }

    #[test]
    fn a_text_read_after_its_screen_went_is_dropped_without_a_panic() {
        let mut dom = VirtualDom::new(Screen);
        dom.rebuild_in_place();
        let text = SLOT.with_borrow(|slot| *slot).expect("the screen made its signal");
        drop(dom);
        store_outcome(text, Ok("licence".into()));
        assert!(text.try_peek().is_err(), "the signal is gone with its screen");
    }
}
