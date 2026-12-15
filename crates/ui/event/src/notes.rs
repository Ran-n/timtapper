/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 13:00:41.183288
+ Revised: 	2026/12/15 18:37:02.124687
*/

//! A notes field (the event's and a round's). The note is saved when the person leaves the field, and when the screen
//! goes away with the text still typed, by the shared [`use_saved_text`]: only a text that differs from the last one
//! kept is saved.

use dioxus::prelude::*;
use timtapper_ui_shared::{use_saved_text, verbatim};

/// A notes field whose text is `stored` (the note as the store has it); `on_save` gets each new text to keep.
#[component]
pub fn NotesField(stored: String, label: String, testid: String, on_save: Callback<String, bool>) -> Element {
    let saved = use_saved_text(stored.clone(), verbatim, on_save);
    rsx! {
        label { class: "field notes", "data-testid": "{testid}",
            span { class: "field-label", "{label}" }
            textarea {
                rows: 1,
                value: "{stored}",
                "aria-label": "{label}",
                oninput: move |e| saved.typing(e.value()),
                onchange: move |e| saved.keep(&e.value()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use dioxus::prelude::*;
    use timtapper_ui_shared::test_support::render;

    use super::NotesField;

    thread_local! {
        /// The saves the field asked for in this test.
        static SAVES: Cell<u32> = const { Cell::new(0) };
    }

    #[component]
    fn Note() -> Element {
        rsx! {
            NotesField {
                stored: "kept".to_owned(),
                label: "Round notes".to_owned(),
                testid: "round-notes",
                on_save: Callback::new(|_: String| {
                    SAVES.with(|saves| saves.set(saves.get() + 1));
                    true
                }),
            }
        }
    }

    #[test]
    fn the_stored_note_is_shown_in_a_labelled_field() {
        let html = render(|| rsx! { Note {} });
        assert!(html.contains("data-testid=\"round-notes\""), "{html}");
        assert!(html.contains("value=\"kept\""), "{html}");
        assert!(html.contains("aria-label=\"Round notes\""), "{html}");
    }

    #[test]
    fn a_note_left_unchanged_is_not_saved_again() {
        // leaving the screen with nothing typed (Android's back button removes the field without a change event)
        let mut dom = VirtualDom::new(Note);
        dom.rebuild_in_place();
        drop(dom);
        assert_eq!(SAVES.with(Cell::get), 0);
    }
}
