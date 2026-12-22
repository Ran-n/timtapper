/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 14:06:27.309134
+ Revised: 	2026/12/22 19:32:24.921540
*/

//! A round's kind and best of, as radio groups: the kind's change (a bye becomes a played round only with an opponent)
//! and the best of's change (a played round that drops noted games asks first).

use dioxus::prelude::*;
use timtapper_catalog::Leader;
use timtapper_events::{Kind, Round, RoundChange};
use timtapper_ui_shared::{Action, PickRequest, Picker, use_appearance, use_picker};

use super::segmented::{Choice, Segmented, segments};
use crate::edits::Edits;

/// The kind and the best of: a round's kind, and for a played round how many games it is.
#[component]
pub(super) fn KindControls(round: Round, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let is_bye = round.kind == Kind::Bye;
    let kinds = segments(&[("swiss", tr("Swiss")), ("top_cut", tr("Top cut")), ("bye", tr("Bye"))]);
    let best_ofs = segments(&[("1", tr("Best of 1")), ("3", tr("Best of 3"))]);
    let kind = KindChange {
        round: round.clone(),
        edits: edits.clone(),
        picker: use_picker(),
        title: tr("Opponent's leader"),
    };
    let best_round = round.clone();
    let set_best_of = move |value: Option<String>| {
        let Some(best_of) = value
            .and_then(|v| v.parse::<u8>().ok())
            .filter(|b| *b != best_round.best_of)
        else {
            return;
        };
        edits.cut_round(
            &best_round,
            best_of,
            RoundChange {
                best_of: Some(best_of),
                ..RoundChange::default()
            },
        );
    };
    rsx! {
        Segmented { choice: Choice::radio(kinds, Some(round.kind.key().to_owned()), "kind", &tr("Round kind")),
            on_pick: move |v: Option<String>| kind.apply(v.as_deref()) }
        if !is_bye {
            Segmented { choice: Choice::radio(best_ofs, Some(round.best_of.to_string()), "best-of", &tr("Best of")), on_pick: set_best_of }
        }
    }
}

/// A round's kind changed by its segments: a bye becomes a played round only with an opponent (picked first, and a
/// dismissed picker leaves it a bye), and a played round that drops noted games asks before it does.
#[derive(Clone)]
struct KindChange {
    round: Round,
    edits: Edits,
    picker: Picker,
    /// The picker's title, translated.
    title: String,
}

impl KindChange {
    fn apply(&self, value: Option<&str>) {
        let Some(kind) = value.and_then(Kind::from_key).filter(|k| *k != self.round.kind) else {
            return;
        };
        if self.round.kind == Kind::Bye {
            self.pick_opponent(kind);
            return;
        }
        let keep = if kind == Kind::Bye { 0 } else { self.round.best_of };
        self.edits.cut_round(
            &self.round,
            keep,
            RoundChange {
                kind: Some(kind),
                ..RoundChange::default()
            },
        );
    }

    fn pick_opponent(&self, kind: Kind) {
        let (edits, round_no) = (self.edits.clone(), self.round.round_no);
        self.picker.open(PickRequest {
            title: self.title.clone(),
            scope: None,
            on_pick: Action::new(move |leader: Leader| {
                edits.round(
                    round_no,
                    &RoundChange {
                        kind: Some(kind),
                        opponent: Some(Some(leader.code)),
                        ..RoundChange::default()
                    },
                );
            }),
        });
    }
}
