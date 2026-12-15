/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.644385
+ Revised: 	2026/12/15 18:40:50.396278
*/

//! Saving the event screen's changes (the Python app's (1.5.0) `ui/event_view.py`'s `_guard`, `_save_event`,
//! `_change_type`, `_cut_round` and the Python app's (1.5.0) `ui/context.py`'s `redate`): every change is saved at
//! once; a refusal or a failed write is told as a translated sentence and nothing of it is kept. A typed field's refused
//! value is put back in place (`show_field`: the field is not redrawn, so the focus stays where the person moved it);
//! any other failure redraws the header's and the rounds' fields from what's stored. The date's saving is in `date.rs`.

mod date;

use dioxus::prelude::{Signal, WritableExt, document};
use timtapper_events::{
    Event, EventChange, EventStore, EventType, GameChange, Kind, NewRound, Round, RoundAt, RoundChange, StoreError,
    numbered, suggest_name,
};
use timtapper_i18n::{event_name_template, fill};
use timtapper_ui_shared::{Action, Appearance, Confirmer, Notifier, Question, Services, store_error_sentence};

/// What the event screen changes with, for event `id`.
#[derive(Clone)]
pub struct Edits {
    /// The event.
    pub id: i64,
    /// The shared database and settings.
    pub services: Services,
    /// The language, for sentences.
    pub appearance: Appearance,
    /// Where failures are told.
    pub notifier: Notifier,
    /// Asks before destructive changes.
    pub confirmer: Confirmer,
    /// How many edits were refused or failed outside a typed field: each one redraws the header's and the rounds' fields
    /// from what's stored (the open rounds stay as they are, since they live on the page).
    pub refusals: Signal<u32>,
}

/// Two edit handles are the same when they edit the same event: the services, language, notifier and confirmer are
/// the app's own, the same for every screen.
impl PartialEq for Edits {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Edits {
    /// Runs `write`; tells the person when it is refused or fails. Whether it was saved.
    #[must_use = "a failure is already told; the result says whether to go on"]
    pub fn guard<T>(&self, write: impl FnOnce(&mut timtapper_storage::SharedStore) -> Result<T, StoreError>) -> bool {
        match self.services.write(write) {
            Ok(_) => true,
            Err(e) => {
                self.refused(&e);
                false
            }
        }
    }

    /// Tells the person why `e` kept the change from being saved, and redraws the fields from what's stored.
    pub fn refused(&self, e: &StoreError) {
        tracing::warn!(event = self.id, error = %e, "edit not saved");
        self.notifier
            .error(self.appearance.with_tr(|tr| store_error_sentence(e, tr)));
        self.redraw();
    }

    /// Redraws the header's and the rounds' fields from what's stored, so a field whose typed value was not kept shows
    /// the stored one again. A redraw asked as the screen goes away (a typed field saved on leaving) finds its counter
    /// gone, and is skipped: the notice is all there is to show then.
    pub fn redraw(&self) {
        let mut counter = self.refusals;
        if let Ok(mut refusals) = counter.try_write() {
            *refusals += 1;
        }
    }

    /// Runs `write` for a change whose failure needs nothing more than the notice [`Edits::guard`] shows. Whether it
    /// was saved.
    fn save<T>(&self, write: impl FnOnce(&mut timtapper_storage::SharedStore) -> Result<T, StoreError>) -> bool {
        let saved = self.guard(write);
        if saved {
            tracing::debug!(event = self.id, "edit saved");
        }
        saved
    }

    /// Saves `change` to the event.
    pub fn event(&self, change: &EventChange) {
        let _ = self.event_saved(change);
    }

    /// Saves `change` to the event. Whether it was saved: a typed field keeps its text only then.
    #[must_use = "a failure is already told; the result says whether the typed text was kept"]
    pub fn event_saved(&self, change: &EventChange) -> bool {
        self.save(|store| store.update_event(self.id, change))
    }

    /// The event as the store holds it now (what a typed field shows once its value is refused).
    ///
    /// # Errors
    /// When the store can't read the event; the failure is then not told here.
    pub fn event_now(&self) -> Result<Event, StoreError> {
        self.services.read(|store| store.event(self.id))
    }

    /// Shows `text` in the input of the field `testid` again, in place. A text that is not digits and hyphens is not put
    /// in the page's script: it is logged and the field keeps what it shows.
    pub fn show_field(&self, testid: &str, text: &str) {
        if let Some(script) = field_text_script(testid, text) {
            document::eval(&script);
        } else {
            tracing::error!(field = testid, "the stored text is not plain: the field is not reset");
        }
    }

    /// Changes the type; a name still as suggested ("Local #3") follows to the new type's next one ("Regional #2").
    pub fn event_type(&self, event: &Event, to: EventType) {
        let renamed = self.appearance.with_tr(|tr| {
            let old = event_name_template(tr, event.event_type.key());
            numbered(&old, &event.name).map(|_| event_name_template(tr, to.key()))
        });
        let name = match renamed {
            None => None,
            Some(template) => match self.services.store.names_of_type(to, Some(event.id)) {
                Ok(names) => Some(suggest_name(
                    &template,
                    &names.iter().map(String::as_str).collect::<Vec<_>>(),
                )),
                Err(e) => {
                    tracing::warn!(error = %e, "names unreadable, the name stays");
                    None
                }
            },
        };
        self.event(&EventChange {
            event_type: Some(to),
            name,
            ..EventChange::default()
        });
    }

    /// Saves `change` to round `round_no`.
    pub fn round(&self, round_no: u32, change: &RoundChange) {
        let _ = self.round_saved(round_no, change);
    }

    /// Saves `change` to round `round_no`. Whether it was saved: a typed field keeps its text only then.
    #[must_use = "a failure is already told; the result says whether the typed text was kept"]
    pub fn round_saved(&self, round_no: u32, change: &RoundChange) -> bool {
        self.save(|store| store.update_round(self.at(round_no), change))
    }

    /// Saves `change` to game `game_no` of round `round_no`.
    pub fn game(&self, round_no: u32, game_no: u8, change: &GameChange) {
        self.save(|store| store.update_game(self.at(round_no), game_no, change));
    }

    /// Saves a change that leaves `round` only its first `keep` games (a bye: none). When a game it drops holds a
    /// result or a turn order, asks first.
    pub fn cut_round(&self, round: &Round, keep: u8, change: RoundChange) {
        if !round.noted_beyond(keep) {
            self.round(round.round_no, &change);
            return;
        }
        let tr = |s: &str| self.appearance.tr(s);
        let edits = self.clone();
        let round_no = round.round_no;
        self.confirmer.ask(Question {
            title: tr("Remove noted games?"),
            body: fill(
                &tr("Round {n}: the games this change drops hold results or turn orders, which will be removed."),
                &[("n", &round_no.to_string())],
            ),
            confirm: tr("Remove"),
            cancel: tr("Cancel"),
            on_yes: Action::new(move |()| {
                // the person confirmed that the noted games go: the store refuses the change without that
                edits.round(
                    round_no,
                    &RoundChange {
                        drop_noted: true,
                        ..change.clone()
                    },
                );
            }),
        });
    }

    /// Adds a round of `kind` against `opponent` (none for a bye).
    pub fn add_round(&self, kind: Kind, opponent: Option<String>) {
        self.save(|store| {
            store.add_round(
                self.id,
                &NewRound {
                    opponent,
                    kind,
                    best_of: None,
                },
            )
        });
    }

    /// Deletes round `round_no`; whether it was deleted (a failure is told).
    #[must_use = "the open rounds and the focus follow a deletion that was made"]
    pub fn delete_round(&self, round_no: u32) -> bool {
        self.guard(|store| store.delete_round(self.at(round_no)))
    }

    fn at(&self, round_no: u32) -> RoundAt {
        RoundAt {
            event_id: self.id,
            round_no,
        }
    }
}

/// The page script that sets the input of the field `testid` to `text`, or `None` when `text` has other characters than
/// digits and hyphens (a date's, a count's: the script is built from it). An empty `text` clears the input.
#[must_use]
pub(crate) fn field_text_script(testid: &str, text: &str) -> Option<String> {
    let plain = text.chars().all(|c| c.is_ascii_digit() || c == '-');
    plain.then(|| {
        format!(
            "const field = document.querySelector('[data-testid=\\\"{testid}\\\"] input'); if (field) field.value = '{text}';"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::field_text_script;

    #[test]
    fn only_digits_and_hyphens_go_into_the_page_script() {
        let script = field_text_script("date", "2026-10-05").expect("a date");
        assert!(script.contains("field.value = '2026-10-05'"), "{script}");
        assert!(script.contains("[data-testid=\\\"date\\\"] input"), "{script}");
        assert!(field_text_script("placement", "").is_some_and(|s| s.contains("field.value = ''")));
        assert!(field_text_script("date", "x'); alert(1); //").is_none());
    }
}
