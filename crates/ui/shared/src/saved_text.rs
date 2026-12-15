/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 14:06:27.501453
+ Revised: 	2026/12/15 14:06:33.038535
*/

//! A text field's saving. The text is saved when the person leaves the field, and also when the screen goes away with
//! the text still typed: Android's back button removes the page without a change event, so without this the text
//! typed last would be lost. A text is saved only when it differs from the last one kept (after `normalise`), so an
//! unchanged value is never written again.

use dioxus::prelude::*;

/// The text as typed, the last text kept, and what saves a kept text.
#[derive(Clone, Copy)]
pub struct SavedText {
    typed: Signal<String>,
    kept: Signal<String>,
    normalise: fn(&str) -> &str,
    on_save: EventHandler<String>,
}

impl SavedText {
    /// Records the text as typed (the field's input); nothing is saved yet.
    pub fn typing(mut self, text: String) {
        self.typed.set(text);
    }

    /// Saves `text`, normalised, when it differs from the last text kept.
    pub fn keep(mut self, text: &str) {
        let text = (self.normalise)(text);
        if *self.kept.peek() != text {
            self.kept.set(text.to_owned());
            self.on_save.call(text.to_owned());
        }
    }
}

/// The text as it was typed, unchanged: the normalisation of a field whose text is kept as it is.
#[must_use]
pub fn verbatim(text: &str) -> &str {
    text
}

/// A text field whose stored text is `stored`. `on_save` gets each text to keep, and is the one of the first render:
/// it must not capture values that change between renders (an id or a handle is fine). When the stored text moves on
/// (saved here, or changed elsewhere, as a type change renames an event), the field shows it and it becomes the kept
/// text, so leaving the field later saves only what the person typed since.
pub fn use_saved_text(stored: String, normalise: fn(&str) -> &str, on_save: EventHandler<String>) -> SavedText {
    let mut typed = use_signal(|| stored.clone());
    let mut kept = use_signal(|| stored.clone());
    if *kept.peek() != stored {
        kept.set(stored.clone());
        typed.set(stored);
    }
    let saved = SavedText {
        typed,
        kept,
        normalise,
        on_save,
    };
    use_drop(move || {
        let text = saved.typed.peek().clone();
        saved.keep(&text);
    });
    saved
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use dioxus::prelude::*;

    use super::{SavedText, use_saved_text, verbatim};

    thread_local! {
        /// The texts the field asked to save in this test.
        static SAVED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn record(text: String) {
        SAVED.with_borrow_mut(|saved| saved.push(text));
    }

    fn saved_texts() -> Vec<String> {
        SAVED.with_borrow(Clone::clone)
    }

    /// A field stored as "kept", typed over with `typed` when one is given.
    #[component]
    fn Leaving(typed: Option<String>) -> Element {
        let saved: SavedText = use_saved_text("kept".into(), verbatim, EventHandler::new(record));
        use_hook(move || {
            if let Some(text) = typed.clone() {
                saved.typing(text);
            }
        });
        rsx! { "field" }
    }

    fn fresh() {
        SAVED.with_borrow_mut(Vec::clear);
    }

    #[test]
    fn a_text_typed_and_left_with_the_screen_is_saved_once() {
        fresh();
        let mut dom = VirtualDom::new_with_props(
            Leaving,
            LeavingProps {
                typed: Some("new note".into()),
            },
        );
        dom.rebuild_in_place();
        drop(dom);
        assert_eq!(saved_texts(), vec!["new note".to_owned()]);
    }

    #[test]
    fn a_text_left_unchanged_is_not_saved_when_the_screen_goes() {
        fresh();
        let mut dom = VirtualDom::new_with_props(Leaving, LeavingProps { typed: None });
        dom.rebuild_in_place();
        drop(dom);
        assert!(saved_texts().is_empty());
    }

    #[test]
    fn a_normalised_text_equal_to_the_kept_one_is_not_saved() {
        fresh();
        #[component]
        fn Padded() -> Element {
            let saved = use_saved_text("kept".into(), str::trim, EventHandler::new(record));
            use_hook(move || {
                saved.typing("  kept ".into());
            });
            rsx! { "field" }
        }
        let mut dom = VirtualDom::new(Padded);
        dom.rebuild_in_place();
        drop(dom);
        assert!(saved_texts().is_empty());
    }
}
