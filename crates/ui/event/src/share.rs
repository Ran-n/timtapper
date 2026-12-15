/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.208348
+ Revised: 	2026/12/15 21:09:47.312577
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

/// A file-name-safe form of an event name: lowercase ASCII letters and digits joined by dashes. A letter with a mark
/// keeps its base letter ("Sábado" is "sabado"); any other character separates words.
#[must_use]
pub fn slug(name: &str) -> String {
    let mut text = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            text.push(c);
        } else if let Some(letters) = ascii_letters(c) {
            text.push_str(letters);
        } else {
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

/// The ASCII letters a lowercase Latin letter with a mark (or a ligature) stands for, `None` for any other character.
#[must_use]
fn ascii_letters(c: char) -> Option<&'static str> {
    let letters = match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'ç' | 'ć' | 'č' => "c",
        'ď' | 'đ' => "d",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => "e",
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' => "i",
        'ł' => "l",
        'ñ' | 'ń' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => "o",
        'ś' | 'š' => "s",
        'ť' => "t",
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => "u",
        'ý' | 'ÿ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        'æ' => "ae",
        'œ' => "oe",
        'ß' => "ss",
        _ => return None,
    };
    Some(letters)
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
    }

    #[test]
    fn a_character_with_no_latin_letter_is_a_separator() {
        assert_eq!(slug("Grand€Prix 東京"), "grand-prix");
        assert_eq!(slug("日本"), "event");
    }
}
