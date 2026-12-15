/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:45:35.654921
+ Revised: 	2026/12/15 20:14:29.247764
*/

//! The event's date, as the screen saves it: the date moves the event's set with it while the set followed the old
//! date, and a blank date is refused and shown again from the store, in place (the date field is not redrawn, so the
//! focus stays in it while its segments are typed).

use dioxus::prelude::*;
use std::ops::RangeInclusive;
use timtapper_catalog::{LeaderStore, set_codes, set_on};

use timtapper_events::{Event, EventChange, StoreError};
use timtapper_i18n::fill;
use timtapper_ui_shared::read_error_sentence;

use super::{Edits, Field};

/// The years a date may have: the store checks a date's shape, not its year, and a year typed in part ("0002") is a
/// date the picker can't show again, so the years outside this range are refused.
pub const YEARS: RangeInclusive<u32> = 2000..=2100;

impl Edits {
    /// Moves the event to `day`: its set follows the date while it is still the one its old date gave it; a set you
    /// picked yourself (or "Not noted") stays.
    pub fn date(&self, event: &Event, day: &str) {
        // the date is required: a cleared date field is not saved, and the field shows the stored date again
        if day.trim().is_empty() {
            tracing::warn!(event = self.id, "a blank date was not saved");
            self.refuse_date(event, self.appearance.tr("The date is required"));
            return;
        }
        if !year_in_range(day) {
            tracing::warn!(event = self.id, "a date outside the years offered was not saved");
            self.refuse_date(event, self.appearance.with_tr(year_sentence));
            return;
        }
        let mut change = EventChange {
            date: Some(day.to_owned()),
            ..EventChange::default()
        };
        if day != event.date {
            // without both sets the date can't be moved safely: the change is not made, and the reason is told
            let sets = self
                .set_on_day(&event.date)
                .and_then(|was| Ok((was, self.set_on_day(day)?)));
            let (was, to) = match sets {
                Ok(sets) => sets,
                Err(e) => {
                    tracing::warn!(event = self.id, error = %e, "sets unreadable, the date is not changed");
                    self.refuse_date(event, self.appearance.with_tr(|tr| read_error_sentence(&e, tr)));
                    return;
                }
            };
            if follows_old_date(event.set_code.as_deref(), was.as_deref()) {
                change.set_code = Some(to);
            }
        }
        let _ = self.event_text(&change, "date", |ev| ev.date.clone());
    }

    /// Tells why the date was not moved and shows the event's stored date in its field again, in place (the field is
    /// not redrawn, so the focus stays in it).
    fn refuse_date(&self, event: &Event, sentence: String) {
        self.notifier.error(sentence);
        self.show_field(Field::Page("date"), &event.date);
    }

    /// The set `day` falls in (`None` for a day before every set), or why the catalogue couldn't be read.
    fn set_on_day(&self, day: &str) -> Result<Option<String>, StoreError> {
        let store = &self.services.store;
        let leaders = store.leaders()?;
        Ok(set_on(day, &set_codes(&leaders), &store.release_dates()?))
    }
}

/// The sentence that tells the years a date may have.
fn year_sentence(tr: timtapper_i18n::Translate<'_>) -> String {
    fill(
        &tr("The year must be from {first} to {last}"),
        &[
            ("first", &YEARS.start().to_string()),
            ("last", &YEARS.end().to_string()),
        ],
    )
}

/// Whether `day` (`YYYY-MM-DD`) has a year in [`YEARS`]; a day whose year isn't a number is not.
#[must_use]
fn year_in_range(day: &str) -> bool {
    day.split('-')
        .next()
        .and_then(|year| year.parse::<u32>().ok())
        .is_some_and(|year| YEARS.contains(&year))
}

/// Whether the event's set moves with its date: only when the old date gave a set (`was`, `None` before every set) and
/// the event is in that set. An event with no set ("Not noted", or dated before every set) keeps it.
#[must_use]
fn follows_old_date(set: Option<&str>, was: Option<&str>) -> bool {
    was.is_some() && set == was
}

#[cfg(test)]
mod tests;
