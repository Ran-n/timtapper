/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.208348
+ Revised: 	2026/12/15 15:01:53.992848
*/

//! "Share result" (the Python app's (1.5.0) `ui/event_view.py`'s `_share`): the event's card, drawn by the app's
//! [`timtapper_ui_shared::CardPainter`] in the reader's language and handed to the share sheet (a save dialog on
//! Windows, a download on the web).

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_events::Event;
use timtapper_ui_shared::{IconView, InFlight, Reporter, hand_over, icons, use_appearance, use_services};

/// The full-width share button. A tap while a card is being drawn or handed over does nothing.
#[component]
pub fn ShareButton(event: Event) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let busy = InFlight::new(use_signal(|| false));
    // taken in the button's scope: the task below outlives the screen, and reports through what was taken here
    let reporter = Reporter::here();
    let share = move |_| {
        let Some(claim) = busy.claim() else {
            return;
        };
        let (services, event) = (services.clone(), event.clone());
        let lang = (appearance.lang)();
        // spawn_forever, not spawn: a task spawned here is dropped when the screen goes away (Android's back button),
        // which would leave the card drawn but never handed over
        spawn_forever(async move {
            let _claim = claim;
            let name = format!("timtapper-{}.png", slug(&event.name));
            let made = services.cards.event_card(event, lang).await.map_err(|why| {
                tracing::error!(%why, "card not drawn");
                reporter.filled("Could not create the file ({error})", &[("error", &why)])
            });
            hand_over(reporter, &name, "image/png", made).await;
        });
    };
    rsx! {
        button { class: "filled-button wide", "data-testid": "share", onclick: share,
            IconView { icon: icons::SHARE, size: 18.0 }
            {appearance.tr("Share result")}
        }
    }
}

/// A file-name-safe form of an event name: lowercase ASCII letters and digits joined by dashes.
#[must_use]
pub fn slug(name: &str) -> String {
    let words: Vec<String> = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    if words.is_empty() {
        "event".into()
    } else {
        words.join("-")
    }
}

#[cfg(test)]
mod tests {
    use super::slug;

    #[test]
    fn slugs_are_file_name_safe() {
        assert_eq!(slug("Sunday locals"), "sunday-locals");
        assert_eq!(slug("  Treasure Cup #3 / OP16 "), "treasure-cup-3-op16");
        assert_eq!(slug("¡Évènement!"), "v-nement");
        assert_eq!(slug("***"), "event");
    }
}
