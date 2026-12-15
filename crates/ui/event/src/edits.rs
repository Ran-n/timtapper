/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.644385
+ Revised: 	2026/12/15 15:01:53.300013
*/

//! Saving the event screen's changes (the Python app's (1.5.0) `ui/event_view.py`'s `_guard`, `_save_event`,
//! `_change_type`, `_cut_round` and the Python app's (1.5.0) `ui/context.py`'s `redate`): every change is saved at
//! once; a refusal or a failed write is told as a translated sentence and nothing of it is kept: the screen redraws its
//! fields from what's stored (a typed value that was refused would otherwise stay in its field, looking saved).

use dioxus::prelude::{Signal, WritableExt};
use timtapper_catalog::{LeaderStore, set_codes, set_on};
use timtapper_events::{
    Event, EventChange, EventStore, EventType, GameChange, Kind, NewRound, Refusal, Round, RoundAt, RoundChange,
    StoreError, numbered, suggest_name,
};
use timtapper_i18n::{event_name_template, fill};
use timtapper_ui_shared::{
    Action, Appearance, Confirmer, Notifier, Question, Services, read_error_sentence, store_error_sentence,
};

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
    /// How many edits were refused or failed: each one redraws the header's and the rounds' fields from what's stored
    /// (the open rounds stay as they are, since they live on the page).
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

    /// Refuses a typed value the store never saw (a number too big for any field), as the store refuses.
    pub fn refuse(&self, refusal: Refusal) {
        self.refused(&StoreError::Refused(refusal));
    }

    /// Tells the person why `e` kept the change from being saved, and redraws the fields from what's stored.
    fn refused(&self, e: &StoreError) {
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

    /// Runs `write` for a change whose failure needs nothing more than the notice [`Edits::guard`] shows.
    fn save<T>(&self, write: impl FnOnce(&mut timtapper_storage::SharedStore) -> Result<T, StoreError>) {
        if self.guard(write) {
            tracing::debug!(event = self.id, "edit saved");
        }
    }

    /// Saves `change` to the event.
    pub fn event(&self, change: &EventChange) {
        self.save(|store| store.update_event(self.id, change));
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

    /// Moves the event to `day`: its set follows the date while it is still the one its old date gave it; a set you
    /// picked yourself (or "Not noted") stays.
    pub fn date(&self, event: &Event, day: &str) {
        // the date is required: a cleared date field is not saved, and the field shows the stored date again
        if day.trim().is_empty() {
            tracing::warn!(event = self.id, "a blank date was not saved");
            self.notifier.error(self.appearance.tr("The date is required"));
            self.redraw();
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

    /// Saves `change` to round `round_no`.
    pub fn round(&self, round_no: u32, change: &RoundChange) {
        self.save(|store| store.update_round(self.at(round_no), change));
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
