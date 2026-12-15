/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 13:00:41.183288
+ Revised: 	2026/12/15 13:00:41.183288
*/

//! A notes field (the event's and a round's). A note is saved when the person leaves the field, and also when the
//! screen goes away with the text still typed: Android's back button removes the page without a change event, so
//! without this the note typed last would be lost. A save is made only when the text differs from the last one kept.

use dioxus::prelude::*;

/// A notes field whose text is `stored` (the note as the store has it); `on_save` gets each new text to keep.
#[component]
pub fn NotesField(stored: String, label: String, testid: String, on_save: EventHandler<String>) -> Element {
    // the text as typed, and the last text kept: a note is kept when it differs from that
    let mut typed = use_signal(|| stored.clone());
    let mut kept = use_signal(|| stored.clone());
    let mut keep = move |text: String| {
        if *kept.peek() != text {
            kept.set(text.clone());
            on_save.call(text);
        }
    };
    use_drop(move || keep(typed.peek().clone()));
    rsx! {
        label { class: "field notes", "data-testid": "{testid}",
            span { class: "field-label", "{label}" }
            textarea {
                rows: 1,
                value: "{stored}",
                "aria-label": "{label}",
                oninput: move |e| typed.set(e.value()),
                onchange: move |e| keep(e.value()),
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
                on_save: |_: String| SAVES.with(|saves| saves.set(saves.get() + 1)),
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
