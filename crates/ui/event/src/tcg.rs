/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:20:00.000000
+ Revised: 	2026/12/26 02:25:15.251672
*/

//! Where an event's or round's data came from: Bandai TCG+ (tagged "TCG+") or the person (no tag), and how long ago a
//! linked event was last gathered. The store keeps the marks (`user_set`): a field the person changed is theirs, and
//! carries no tag, whatever its source was.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_clock::{now_unix, unix_of_utc_stamp};
use timtapper_events::{Event, EventField, Round, RoundField, Source};
use timtapper_i18n::{Translate, fill};
use timtapper_ui_shared::use_appearance;
use timtapper_ui_tcg_plus::RefreshEvent;

/// Whose a piece of data is: gathered from TCG+ (and not changed since), or the person's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    /// Typed by the person, or changed by them after it came in.
    Own,
    /// Gathered from TCG+ and not changed since.
    TcgPlus,
}

/// Where an event's field came from: TCG+ when the event is gathered and the person hasn't changed the field.
#[must_use]
pub fn event_field(event: &Event, field: EventField) -> Provenance {
    gathered(event.source, &event.user_set, &field)
}

/// Where game `game_no`'s result came from: TCG+ when the round is gathered and the person hasn't changed that result.
/// Each game's result has its own mark, so entering dice on a game never takes the tag off its result.
#[must_use]
pub fn game_result(round: &Round, game_no: u8) -> Provenance {
    gathered(round.source, &round.user_set, &RoundField::Results(game_no))
}

/// Where a round's opponent's name came from: TCG+ when the round is gathered and the person hasn't typed or changed
/// the name (item 47's mark).
#[must_use]
pub fn name_provenance(round: &Round) -> Provenance {
    gathered(round.source, &round.user_set, &RoundField::OpponentName)
}

/// TCG+ when the source is TCG+ and the field is not in `user_set` (the person's changes).
fn gathered<F: Ord>(source: Source, user_set: &BTreeSet<F>, field: &F) -> Provenance {
    match source {
        Source::TcgPlus if !user_set.contains(field) => Provenance::TcgPlus,
        Source::TcgPlus | Source::Manual => Provenance::Own,
    }
}

/// The small "TCG+" tag beside a field that came from TCG+; nothing for the person's own data.
#[component]
pub fn TcgTag(provenance: Provenance) -> Element {
    let appearance = use_appearance();
    if provenance == Provenance::Own {
        return rsx! {};
    }
    rsx! {
        span { class: "tcg-tag", "data-testid": "tcg-tag", title: appearance.tr("Gathered from Bandai TCG+"), "TCG+" }
    }
}

/// How long ago something happened, in the steps the screen talks in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ago {
    /// Under a minute.
    Now,
    /// Whole minutes.
    Minutes(i64),
    /// Whole hours.
    Hours(i64),
    /// Whole days.
    Days(i64),
}

/// The step between `then` and `now` (Unix seconds); a time in the future counts as now.
#[must_use]
pub fn ago(now: i64, then: i64) -> Ago {
    let seconds = (now - then).max(0);
    if seconds < 60 {
        Ago::Now
    } else if seconds < 3_600 {
        Ago::Minutes(seconds / 60)
    } else if seconds < 86_400 {
        Ago::Hours(seconds / 3_600)
    } else {
        Ago::Days(seconds / 86_400)
    }
}

/// "Last updated from TCG+ 2 h ago" in the person's language.
#[must_use]
pub fn updated_text(tr: Translate<'_>, ago: Ago) -> String {
    let when = match ago {
        Ago::Now => tr("just now"),
        Ago::Minutes(n) => fill(&tr("{n} min ago"), &[("n", &n.to_string())]),
        Ago::Hours(n) => fill(&tr("{n} h ago"), &[("n", &n.to_string())]),
        Ago::Days(n) => fill(&tr("{n} d ago"), &[("n", &n.to_string())]),
    };
    fill(&tr("Last updated from TCG+ {when}"), &[("when", &when)])
}

/// When a linked event was last gathered from TCG+, with a button that gathers it again; nothing when the stamp is
/// missing or unreadable.
#[component]
pub fn Refreshed(event_id: i64, refreshed_at: Option<String>) -> Element {
    let appearance = use_appearance();
    let Some(then) = refreshed_at.as_deref().and_then(unix_of_utc_stamp) else {
        return rsx! {};
    };
    let text = appearance.with_tr(|t| updated_text(t, ago(now_unix(), then)));
    rsx! {
        div { class: "refreshed-row",
            p { class: "text muted refreshed", "data-testid": "refreshed", "{text}" }
            RefreshEvent { event_id }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Ago, ago, event_field};
    use timtapper_events::{EventField, RoundField, Source};

    #[test]
    fn the_steps_of_an_age_are_minutes_hours_and_days() {
        assert_eq!(ago(1_000, 1_000), Ago::Now);
        assert_eq!(ago(1_000, 1_059), Ago::Now);
        assert_eq!(ago(10_000, 10_000 - 600), Ago::Minutes(10));
        assert_eq!(ago(10_000, 10_000 - 7_300), Ago::Hours(2));
        assert_eq!(ago(10_000, 10_000 - 200_000), Ago::Days(2));
        assert_eq!(ago(1_000, 5_000), Ago::Now, "a future stamp counts as now");
    }

    #[test]
    fn an_own_or_changed_field_has_no_tag() {
        let mut event = crate::fixtures::tcg_event();
        assert_eq!(event_field(&event, EventField::Name), super::Provenance::TcgPlus);
        event.user_set.insert(EventField::Name);
        assert_eq!(event_field(&event, EventField::Name), super::Provenance::Own);
        event.source = Source::Manual;
        assert_eq!(event_field(&event, EventField::Date), super::Provenance::Own);
    }

    #[test]
    fn a_round_changed_by_hand_has_no_tag_on_that_field_only() {
        let mut round = crate::fixtures::tcg_round(1);
        round.user_set.insert(RoundField::Results(1));
        assert_eq!(super::game_result(&round, 1), super::Provenance::Own);
        assert_eq!(
            super::game_result(&round, 2),
            super::Provenance::TcgPlus,
            "the other games keep theirs"
        );
    }
}
