/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 14:06:27.501453
+ Revised: 	2026/12/23 08:23:42.322695
*/

//! A text field's saving. The text is saved when the person leaves the field, and also when the screen goes away with
//! the text still typed: Android's back button removes the page without a change event, so without this the text
//! typed last would be lost. A text is saved only when it differs from the last one kept (after `normalise`), so an
//! unchanged value is never written again. A save that is refused keeps nothing: the field's typed text goes back to
//! the last kept one, and the same text typed again is saved (and refused) again.

use dioxus::prelude::*;

/// The text as typed, the last text kept, and what saves a kept text (true when the save kept it).
#[derive(Clone, Copy)]
pub struct SavedText {
    typed: Signal<String>,
    kept: Signal<String>,
    normalise: fn(&str) -> &str,
    on_save: Callback<String, bool>,
}

impl SavedText {
    /// Records the text as typed (the field's input); nothing is saved yet.
    pub fn typing(mut self, text: String) {
        self.typed.set(text);
    }

    /// The text the field shows now: the typed text, or the kept one after a refused save. A field whose value is bound
    /// to this keeps what the person typed.
    #[must_use]
    pub fn text(self) -> String {
        self.typed.read().clone()
    }

    /// Saves `text`, normalised, when it differs from the last text kept.
    pub fn keep(mut self, text: &str) {
        let text = (self.normalise)(text);
        if *self.kept.peek() == text {
            return;
        }
        if self.on_save.call(text.to_owned()) {
            self.kept.set(text.to_owned());
        } else {
            let kept = self.kept.peek().clone();
            self.typed.set(kept);
        }
    }

    /// Saves the typed text as the screen goes away. A signal whose owner is already gone is not touched (a panic in a
    /// drop would abort the screen's teardown): the text is logged as not saved.
    pub fn leave(self) {
        let typed = self.typed.try_peek().map(|text| text.clone());
        let kept_alive = self.kept.try_peek().is_ok();
        match typed {
            Ok(text) if kept_alive => self.keep(&text),
            _ => tracing::warn!("a text typed on a screen that is gone was not saved"),
        }
    }
}

/// The text as it was typed, unchanged: the normalisation of a field whose text is kept as it is.
#[must_use]
pub fn verbatim(text: &str) -> &str {
    text
}

/// A text field whose stored text is `stored`. `on_save` gets each text to keep and says whether it kept it; it is the
/// one of the first render: it must not capture values that change between renders (an id or a handle is fine). When
/// the stored text moves on (saved here, or changed elsewhere, as a type change renames an event), the field shows it
/// and it becomes the kept text, so leaving the field later saves only what the person typed since.
pub fn use_saved_text(stored: String, normalise: fn(&str) -> &str, on_save: Callback<String, bool>) -> SavedText {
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
    use_drop(move || saved.leave());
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
        /// A field kept by a test that drops its screen before leaving it.
        static HELD: RefCell<Option<SavedText>> = const { RefCell::new(None) };
    }

    /// Keeps a text, and says so.
    fn record(text: String) -> bool {
        SAVED.with_borrow_mut(|saved| saved.push(text));
        true
    }

    /// Refuses every text, and records each one asked for.
    fn refuse(text: String) -> bool {
        SAVED.with_borrow_mut(|saved| saved.push(text));
        false
    }

    fn saved_texts() -> Vec<String> {
        SAVED.with_borrow(Clone::clone)
    }

    fn fresh() {
        SAVED.with_borrow_mut(Vec::clear);
        HELD.with_borrow_mut(Option::take);
    }

    /// A field stored as "kept", typed over with `typed` when one is given.
    #[component]
    fn Leaving(typed: Option<String>) -> Element {
        let saved: SavedText = use_saved_text("kept".into(), verbatim, Callback::new(record));
        use_hook(move || {
            if let Some(text) = typed.clone() {
                saved.typing(text);
            }
        });
        rsx! { "field" }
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
            let saved = use_saved_text("kept".into(), str::trim, Callback::new(record));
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

    #[test]
    fn a_refused_text_is_not_kept_so_the_same_text_typed_again_is_saved_again() {
        fresh();
        #[component]
        fn Refused() -> Element {
            let saved = use_saved_text("kept".into(), verbatim, Callback::new(refuse));
            use_hook(move || {
                saved.keep("99");
                saved.keep("99");
            });
            rsx! { "field" }
        }
        let mut dom = VirtualDom::new(Refused);
        dom.rebuild_in_place();
        assert_eq!(saved_texts(), vec!["99".to_owned(), "99".to_owned()]);
    }

    #[test]
    fn a_refused_text_left_with_the_screen_is_refused_once() {
        fresh();
        #[component]
        fn Typed() -> Element {
            let saved = use_saved_text("kept".into(), verbatim, Callback::new(refuse));
            use_hook(move || {
                saved.typing("99".into());
                HELD.with_borrow_mut(|held| *held = Some(saved));
            });
            rsx! { "field" }
        }
        let mut dom = VirtualDom::new(Typed);
        dom.rebuild_in_place();
        drop(dom);
        assert_eq!(saved_texts(), vec!["99".to_owned()], "left once, refused");
    }

    thread_local! {
        /// The signal that shows the parent of the field in the owner test.
        static SHOWN: RefCell<Option<Signal<bool>>> = const { RefCell::new(None) };
    }

    /// The field, typed on the first render and saved when it goes away.
    #[component]
    fn Child(on_save: Callback<String, bool>) -> Element {
        let saved = use_saved_text("kept".into(), verbatim, on_save);
        use_hook(move || saved.typing("new note".into()));
        rsx! { "field" }
    }

    /// The parent that made the save callback, and so owns it.
    #[component]
    fn Parent() -> Element {
        let on_save = Callback::new(record);
        rsx! { Child { on_save } }
    }

    #[component]
    fn Root() -> Element {
        let show = use_signal(|| true);
        SHOWN.with_borrow_mut(|shown| *shown = Some(show));
        if show() {
            rsx! { Parent {} }
        } else {
            rsx! {}
        }
    }

    /// A save callback is owned by the component that made it. Dioxus drops a scope's children before the scope itself,
    /// so the field's save on leaving still runs with the callback alive: this pins that order, which the callback
    /// (rather than an owner-free closure) relies on.
    #[test]
    fn a_field_unmounted_with_the_parent_that_made_its_callback_saves_without_panicking() {
        fresh();
        let mut dom = VirtualDom::new(Root);
        dom.rebuild_in_place();
        let mut show = SHOWN.with_borrow(|shown| shown.expect("the root rendered"));
        dom.in_runtime(|| show.set(false));
        dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        assert_eq!(saved_texts(), vec!["new note".to_owned()]);
    }

    #[test]
    fn a_field_whose_screen_is_gone_is_not_saved_and_does_not_panic() {
        fresh();
        #[component]
        fn Holds() -> Element {
            let saved = use_saved_text("kept".into(), verbatim, Callback::new(record));
            use_hook(move || {
                saved.typing("new note".into());
                HELD.with_borrow_mut(|held| *held = Some(saved));
            });
            rsx! { "field" }
        }
        let mut dom = VirtualDom::new(Holds);
        dom.rebuild_in_place();
        drop(dom);
        let held = HELD.with_borrow_mut(Option::take).expect("the field was kept");
        SAVED.with_borrow_mut(Vec::clear);
        held.leave();
        assert!(saved_texts().is_empty(), "the screen's signals are gone");
    }
}
