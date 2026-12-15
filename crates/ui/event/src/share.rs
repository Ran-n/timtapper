/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.208348
+ Revised: 	2026/12/16 00:34:31.017949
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
/// keeps its base letter ("Sábado" is "sabado", "Şanlıurfa" is "sanliurfa", "İzmir" is "izmir"); a combining mark
/// adds nothing. Only non-letters separate words: a letter with no ASCII form (東) is dropped, so a name that is all
/// such letters is "event".
#[must_use]
pub fn slug(name: &str) -> String {
    let mut text = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if is_combining_mark(c) {
            continue;
        }
        if c.is_ascii_alphanumeric() {
            text.push(c);
        } else if let Some(letters) = ascii_letters(c) {
            text.push_str(letters);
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

/// Whether `c` is a combining mark (the accent of a decomposed letter), which adds nothing to a name.
#[must_use]
const fn is_combining_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}

/// The ASCII letters a lowercase Latin letter with a mark (or a ligature, or a letter that has no accent of its own)
/// stands for, `None` for any other character.
#[must_use]
fn ascii_letters(c: char) -> Option<&'static str> {
    let letters = match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'ç' | 'ć' | 'č' => "c",
        'ď' | 'đ' | 'ð' => "d",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => "e",
        'ğ' => "g",
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => "i",
        'ł' => "l",
        'ñ' | 'ń' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => "o",
        'ś' | 'š' | 'ş' | 'ș' => "s",
        'ť' | 'ţ' | 'ț' => "t",
        'þ' => "th",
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
