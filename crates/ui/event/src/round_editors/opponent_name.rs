/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:48:48.001742
+ Revised: 	2026/12/25 00:04:28.791945
*/

//! The opponent's name field of an opened round (item 47): saved when it is left changed, with suggestions from the
//! names already stored (most played first, folded like Stats › Opponents). A name TCG+ gave carries its TCG+ tag until
//! the person changes it. The suggestions are a datalist, as the store field's are; its own id per round, since
//! several rounds can be open at once.

use dioxus::prelude::*;
use timtapper_events::{EventStore, Round};
use timtapper_stats::name_suggestions;
use timtapper_ui_shared::{use_appearance, use_saved_text, use_services};

use crate::{edits::Edits, tcg::TcgTag, tcg::name_provenance};

/// How many suggestions the list offers at most.
const SUGGESTIONS: usize = 8;

/// The name field of `round`; typing shows the matching names, leaving the field saves the change.
#[component]
pub fn OpponentNameField(round: Round, edits: Edits) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let tr = |s: &str| appearance.tr(s);
    let round_no = round.round_no;
    let stored = round.opponent_name.clone().unwrap_or_default();
    let saved = use_saved_text(
        stored.clone(),
        str::trim,
        Callback::new(move |name: String| edits.round_opponent_name(round_no, &name)),
    );
    // the field's value is the text as typed: a value bound to the stored name alone is reset by each re-render
    let typed = saved.text();
    // read when the store changes, not at every key
    let names = use_memo(move || services.read(EventStore::opponent_names));
    let options = match &*names.read() {
        Ok(counts) => name_suggestions(counts, &typed, SUGGESTIONS),
        Err(error) => {
            tracing::warn!(target: "timtapper::store", %error, "opponent name suggestions not read");
            Vec::new()
        }
    };
    let list = format!("opponent-suggestions-{round_no}");
    rsx! {
        label { class: "field", "data-testid": "opponent-name-field",
            span { class: "field-label", {tr("Opponent's name")} }
            TcgTag { provenance: name_provenance(&round) }
            input {
                list: "{list}",
                value: "{typed}",
                placeholder: tr("Add the opponent's name"),
                "aria-label": tr("Opponent's name"),
                "data-testid": "opponent-name-input",
                oninput: move |e| saved.typing(e.value()),
                onchange: move |e| saved.keep(&e.value()),
            }
            datalist { id: "{list}",
                for name in options {
                    option { value: "{name}" }
                }
            }
        }
    }
}
