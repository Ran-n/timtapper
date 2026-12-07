/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.208348
+ Revised: 	2026/12/05 22:26:55.558609
*/

//! "Share result" (`ui/event_view.py`'s `_share`): the event's card, drawn by the app's
//! [`timtapper_ui_shared::CardPainter`] in the reader's language and handed to the share sheet (a save dialog on
//! Windows, a download on the web).

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_i18n::fill;
use timtapper_share_sheet::{Delivery, SharedFile, deliver};
use timtapper_ui_shared::{IconView, icons, use_appearance, use_notifier, use_services};

/// The full-width share button.
#[component]
pub fn ShareButton(event: Event) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let notifier = use_notifier();
    let share = move |_| {
        let (services, event) = (services.clone(), event.clone());
        let lang = (appearance.lang)();
        spawn(async move {
            let name = format!("timtapper-{}.png", slug(&event.name));
            let drawn = services.cards.event_card(event, lang).await;
            let delivered = match drawn {
                Ok(png) => deliver(SharedFile {
                    name: &name,
                    mime: "image/png",
                    bytes: &png,
                })
                .await
                .map_err(|e| e.reason),
                Err(why) => {
                    tracing::error!(%why, "card not drawn");
                    notifier.error(fill(
                        &appearance.tr("Could not create the file ({error})"),
                        &[("error", &why)],
                    ));
                    return;
                }
            };
            match delivered {
                Ok(Delivery::Saved) => notifier.info(appearance.tr("Saved")),
                Ok(Delivery::Shared | Delivery::Cancelled) => {}
                Err(why) => notifier.error(fill(
                    &appearance.tr("Could not share or save the file ({error})"),
                    &[("error", &why)],
                )),
            }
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
