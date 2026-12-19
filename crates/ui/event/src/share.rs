/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.208348
+ Revised: 	2026/12/19 23:22:42.133606
*/

//! "Share result" (the Python app's (1.5.0) `ui/event_view.py`'s `_share`): the event's card, drawn by the app's
//! [`timtapper_ui_shared::CardPainter`] in the reader's language and handed to the share sheet (a save dialog on
//! Windows, a download on the web).

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_events::{Event, fold};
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
                // the reason is English and was logged above: the person is told the file wasn't made, in their language
                reporter.translate("Could not create the file.")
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

/// A file-name-safe form of an event name: lowercase ASCII letters and digits joined by dashes. A letter with a mark
/// keeps its base letter ("Sábado" is "sabado", "Dvořák" is "dvorak", "Şanlıurfa" is "sanliurfa", "İzmir" is "izmir"),
/// as the search folds it (`timtapper_events::fold`). Only non-letters separate words: a letter with no ASCII form (東)
/// is dropped, so a name that is all such letters is "event".
#[must_use]
pub fn slug(name: &str) -> String {
    let mut text = String::new();
    for c in fold(name).chars() {
        if c.is_ascii_alphanumeric() {
            text.push(c);
        } else if !c.is_alphabetic() {
            text.push(' ');
        }
    }
    let words: Vec<&str> = text.split(' ').filter(|w| !w.is_empty()).collect();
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
        assert_eq!(slug("¡Évènement!"), "evenement");
        assert_eq!(slug("***"), "event");
    }

    #[test]
    fn a_letter_with_a_mark_keeps_its_base_letter() {
        assert_eq!(slug("Sábado"), "sabado");
        assert_eq!(slug("SÁBADO Ñandú"), "sabado-nandu");
        assert_eq!(slug("Fútbol & Crème Brûlée"), "futbol-creme-brulee");
        assert_eq!(slug("Straße Æther Œuvre"), "strasse-aether-oeuvre");
        assert_eq!(slug("Año Nuevo"), "ano-nuevo");
        assert_eq!(slug("Dvořák Ľubomír"), "dvorak-lubomir");
        assert_eq!(slug("Nguyễn Đức"), "nguyen-duc");
        assert_eq!(slug("İzmir"), "izmir");
    }

    #[test]
    fn a_character_with_no_latin_letter_is_a_separator() {
        assert_eq!(slug("Grand€Prix 東京"), "grand-prix");
        assert_eq!(slug("日本"), "event");
    }

    #[test]
    fn turkish_letters_fold_to_their_latin_letters() {
        assert_eq!(slug("Şanlıurfa"), "sanliurfa");
        assert_eq!(slug("İzmir Gündoğdu"), "izmir-gundogdu");
        assert_eq!(slug("Țara Șeful"), "tara-seful");
    }

    #[test]
    fn other_latin_letters_without_an_accent_fold_too() {
        assert_eq!(slug("Łódź"), "lodz");
        assert_eq!(slug("Øresund Đakovo Ðóra"), "oresund-dakovo-dora");
        assert_eq!(slug("Þór"), "thor");
    }

    #[test]
    fn a_decomposed_accent_adds_nothing() {
        assert_eq!(slug("Sa\u{301}bado"), "sabado");
        assert_eq!(slug("I\u{307}zmir"), "izmir");
    }

    #[test]
    fn a_letter_with_no_latin_form_is_dropped_not_a_separator() {
        assert_eq!(slug("Sun東day"), "sunday");
        assert_eq!(slug("Москва"), "event");
    }
}
