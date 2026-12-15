/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:45:35.654921
+ Revised: 	2026/12/15 15:47:29.199398
*/

//! The event's date, as the screen saves it: the date moves the event's set with it while the set followed the old
//! date, and a blank date is refused and shown again from the store, in place (the date field is not redrawn, so the
//! focus stays in it while its segments are typed).

use dioxus::prelude::*;
use timtapper_catalog::{LeaderStore, set_codes, set_on};
use timtapper_events::{Event, EventChange, StoreError};
use timtapper_ui_shared::read_error_sentence;

use super::Edits;

impl Edits {
    /// Moves the event to `day`: its set follows the date while it is still the one its old date gave it; a set you
    /// picked yourself (or "Not noted") stays.
    pub fn date(&self, event: &Event, day: &str) {
        // the date is required: a cleared date field is not saved, and the field shows the stored date again
        if day.trim().is_empty() {
            tracing::warn!(event = self.id, "a blank date was not saved");
            self.notifier.error(self.appearance.tr("The date is required"));
            show_stored_date(&event.date);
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
                    self.notifier
                        .error(self.appearance.with_tr(|tr| read_error_sentence(&e, tr)));
                    return;
                }
            };
            if event.set_code == was {
                change.set_code = Some(to);
            }
        }
        self.event(&change);
    }

    /// The set `day` falls in (`None` for a day before every set), or why the catalogue couldn't be read.
    fn set_on_day(&self, day: &str) -> Result<Option<String>, StoreError> {
        let store = &self.services.store;
        let leaders = store.leaders()?;
        Ok(set_on(day, &set_codes(&leaders), &store.release_dates()?))
    }
}

/// Shows the stored date `stored` in the date field again. Only a date made of digits and hyphens is put in the page's
/// script; anything else is logged and the field keeps what it shows.
fn show_stored_date(stored: &str) {
    if let Some(script) = date_reset_script(stored) {
        document::eval(&script);
    } else {
        tracing::error!("the stored date is not a date: the field is not reset");
    }
}

/// The page script that sets the date field's value to `stored`, or `None` when `stored` has other characters than a
/// date's digits and hyphens (the script is built from it).
#[must_use]
fn date_reset_script(stored: &str) -> Option<String> {
    let plain = !stored.is_empty() && stored.chars().all(|c| c.is_ascii_digit() || c == '-');
    plain.then(|| {
        format!(
            "const field = document.querySelector('[data-testid=\"date\"] input'); if (field) field.value = '{stored}';"
        )
    })
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use timtapper_events::{EventStore, EventType, NewEvent};
    use timtapper_ui_shared::{
        test_support::{Harness, Setup, render_with},
        use_appearance, use_confirmer, use_notifier, use_services,
    };

    use super::date_reset_script;
    use crate::edits::Edits;

    /// The scene a blank date is typed into: the event and the date.
    #[derive(Clone, PartialEq)]
    struct Blanking {
        setup: Setup,
        id: i64,
        day: &'static str,
    }

    /// Enters `day` as the date field does, once on the first render, and shows how many redraws that asked for.
    #[component]
    fn Enters(id: i64, day: &'static str) -> Element {
        let refusals = use_signal(|| 0_u32);
        let edits = Edits {
            id,
            services: use_services(),
            appearance: use_appearance(),
            notifier: use_notifier(),
            confirmer: use_confirmer(),
            refusals,
        };
        use_hook(move || {
            let event = edits.services.store.event(id).expect("the event");
            edits.date(&event, day);
        });
        let redraws = refusals();
        rsx! { span { "data-testid": "redraws", "{redraws}" } }
    }

    fn blanking(scene: Blanking) -> Element {
        rsx! { Harness { setup: scene.setup, Enters { id: scene.id, day: scene.day } } }
    }

    fn event_setup() -> (Setup, i64) {
        let setup = Setup::new();
        let mut store = setup.store.clone();
        let event = store
            .create_event(&NewEvent {
                name: "Locals".into(),
                event_type: EventType::from_key("locals").expect("a type"),
                date: "2026-10-05".into(),
                leader: None,
            })
            .expect("created");
        (setup, event.id)
    }

    #[test]
    fn a_blank_date_is_refused_without_redrawing_the_screen() {
        let (setup, id) = event_setup();
        let html = render_with(
            blanking,
            Blanking {
                setup: setup.clone(),
                id,
                day: "",
            },
        );
        assert!(
            html.contains("data-testid=\"redraws\">0<"),
            "the screen is not redrawn: {html}"
        );
        assert!(html.contains("The date is required"), "{html}");
        assert_eq!(setup.store.event(id).expect("the event").date, "2026-10-05");
    }

    #[test]
    fn only_a_date_of_digits_and_hyphens_goes_into_the_page_script() {
        let script = date_reset_script("2026-10-05").expect("a date");
        assert!(script.contains("field.value = '2026-10-05'"), "{script}");
        assert!(script.contains("[data-testid=\"date\"] input"), "{script}");
        assert!(date_reset_script("").is_none());
        assert!(date_reset_script("x'); alert(1); //").is_none());
    }
}
