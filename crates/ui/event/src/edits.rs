/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.644385
+ Revised: 	2026/12/23 00:59:25.381193
*/

//! Saving the event screen's changes (the Python app's (1.5.0) `ui/event_view.py`'s `_guard`, `_save_event`,
//! `_change_type`, `_cut_round` and the Python app's (1.5.0) `ui/context.py`'s `redate`): every change is saved at
//! once; a refusal or a failed write is told as a translated sentence and nothing of it is kept. A typed field's refused
//! value is put back in place (`show_field`: the field is not redrawn, so the focus stays where the person moved it);
//! any other failure redraws the header's and the rounds' fields from what's stored. The date's saving is in `date.rs`.

mod date;
#[cfg(test)]
mod text_tests;

use dioxus::prelude::{Signal, WritableExt};
use timtapper_events::{
    Event, EventChange, EventStore, EventType, GameChange, Kind, NewRound, Round, RoundAt, RoundChange, StoreError,
    numbered, suggest_name,
};
use timtapper_i18n::{event_name_template, fill};
use timtapper_ui_shared::{
    Action, Appearance, Confirmer, Notifier, Question, Services, join_sentences, read_error_sentence,
    show_text_in_field, store_error_sentence,
};

/// A typed field on the event page, and what picks it out of the page: a field the page has once is found by its test
/// id; a round's notes are found inside that round's own tile (every open round has its notes, so the test id alone
/// would reach the first of them).
#[derive(Clone, Copy)]
pub enum Field<'a> {
    /// The one element with this test id.
    Page(&'a str),
    /// Round `round_no`'s notes, inside the tile whose test id is `round-{round_no}`.
    RoundNotes(u32),
    /// Round `round_no`'s opponent's name, inside the same tile.
    RoundOpponentName(u32),
}

impl Field<'_> {
    /// The CSS selector of the field's input or text area.
    fn selector(self) -> String {
        match self {
            Self::Page(testid) => format!("[data-testid=\"{testid}\"]"),
            Self::RoundNotes(round_no) => {
                format!("[data-testid=\"round-{round_no}\"] [data-testid=\"round-notes\"]")
            }
            Self::RoundOpponentName(round_no) => {
                format!("[data-testid=\"round-{round_no}\"] [data-testid=\"opponent-name-input\"]")
            }
        }
    }
}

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
        let _ = self.save(|store| store.update_event(self.id, change));
    }

    /// Finishes the event by hand: it takes no more rounds until reopened. Whether it was saved (a failure is told).
    #[must_use = "a failure is already told; the result says whether the event was finished"]
    pub fn finish(&self) -> bool {
        self.save(|store| {
            store.update_event(
                self.id,
                &EventChange {
                    finished: Some(true),
                    ..EventChange::default()
                },
            )
        })
    }

    /// Reopens the event by hand: rounds can be added again.
    pub fn reopen(&self) {
        self.event(&EventChange {
            finished: Some(false),
            ..EventChange::default()
        });
    }

    /// Saves `change` to the event as a typed field `testid`'s text, which `pick` reads from the event. A refusal is
    /// told, and the field shows the stored text again in place (no redraw). Whether it was saved: the field keeps its
    /// text only then.
    #[must_use = "a failure is already told; the result says whether the typed text was kept"]
    pub fn event_text(&self, change: &EventChange, testid: &str, pick: impl Fn(&Event) -> String) -> bool {
        self.save_field(
            |store| store.update_event(self.id, change),
            Field::Page(testid),
            |event| Some(pick(event)),
        )
    }

    /// Saves round `round_no`'s opponent's name (blank clears it) as the typed field's text. A refusal is told and the
    /// field shows the stored name again, in place (none: blank). Whether it was saved.
    #[must_use = "a failure is already told; the result says whether the typed text was kept"]
    pub fn round_opponent_name(&self, round_no: u32, name: &str) -> bool {
        let change = RoundChange {
            opponent_name: Some(name.to_owned()),
            ..RoundChange::default()
        };
        self.save_field(
            |store| store.update_round(self.at(round_no), &change),
            Field::RoundOpponentName(round_no),
            |event| {
                let stored = event
                    .rounds
                    .iter()
                    .find(|r| r.round_no == round_no)
                    .and_then(|r| r.opponent_name.clone());
                Some(stored.unwrap_or_default())
            },
        )
    }

    /// Saves round `round_no`'s notes as the typed field's text. A refusal is told and the field shows the stored notes
    /// again, in place. Whether it was saved.
    #[must_use = "a failure is already told; the result says whether the typed text was kept"]
    pub fn round_notes(&self, round_no: u32, notes: &str) -> bool {
        let change = RoundChange {
            notes: Some(notes.to_owned()),
            ..RoundChange::default()
        };
        self.save_field(
            |store| store.update_round(self.at(round_no), &change),
            Field::RoundNotes(round_no),
            |event| {
                event
                    .rounds
                    .iter()
                    .find(|r| r.round_no == round_no)
                    .map(|r| r.notes.clone())
            },
        )
    }

    /// The event as the store holds it now (what a typed field shows once its value is refused).
    ///
    /// # Errors
    /// When the store can't read the event; the failure is then not told here.
    pub fn event_now(&self) -> Result<Event, StoreError> {
        self.services.read(|store| store.event(self.id))
    }

    /// Runs `write` for the typed `field`. A refusal is told and the field shows what `stored` reads from the event,
    /// in place; a stored text that can't be read or found redraws the fields instead. Whether it was saved.
    fn save_field<T>(
        &self,
        write: impl FnOnce(&mut timtapper_storage::SharedStore) -> Result<T, StoreError>,
        field: Field<'_>,
        stored: impl Fn(&Event) -> Option<String>,
    ) -> bool {
        match self.services.write(write) {
            Ok(_) => {
                tracing::debug!(event = self.id, "edit saved");
                true
            }
            Err(e) => {
                tracing::warn!(event = self.id, error = %e, "edit not saved");
                let sentence = self.appearance.with_tr(|tr| store_error_sentence(&e, tr));
                self.restore_field(field, sentence, &stored);
                false
            }
        }
    }

    /// Tells `sentence` and shows the stored text of `field` again, in place. A store that can't be read tells its own
    /// failure as well, after `sentence` in the same notice, and redraws the screen.
    pub fn restore_field(&self, field: Field<'_>, sentence: String, stored: &dyn Fn(&Event) -> Option<String>) {
        match self.event_now().map(|event| stored(&event)) {
            Ok(Some(text)) => {
                self.notifier.error(sentence);
                self.show_field(field, &text);
            }
            Ok(None) => {
                tracing::error!(event = self.id, field = %field.selector(), "the stored text is not found: redrawing");
                self.notifier.error(sentence);
                self.redraw();
            }
            Err(error) => {
                tracing::warn!(event = self.id, error = %error, "stored text unreadable: redrawing");
                let read = self.appearance.with_tr(|tr| read_error_sentence(&error, tr));
                self.notifier.error(join_sentences(&sentence, &read));
                self.redraw();
            }
        }
    }

    /// Shows `text` in the input (or the notes' text area) of `field` again, in place.
    pub fn show_field(&self, field: Field<'_>, text: &str) {
        show_text_in_field(&field.selector(), text);
    }

    /// Changes the type; a name still as suggested ("Local #3") follows to the new type's next one ("Regional #2").
    pub fn event_type(&self, event: &Event, to: EventType) {
        let name = self.name_for_type(event, to);
        let name = self.name_or_keep(name);
        self.event(&EventChange {
            event_type: Some(to),
            name,
            ..EventChange::default()
        });
    }

    /// The name the event takes with type `to`: `None` when it keeps its name (not a suggested one), or when the
    /// other names of the type can't be read.
    fn name_for_type(&self, event: &Event, to: EventType) -> Result<Option<String>, StoreError> {
        let Some(template) = self.appearance.with_tr(|tr| {
            let old = event_name_template(tr, event.event_type.key());
            numbered(&old, &event.name).map(|_| event_name_template(tr, to.key()))
        }) else {
            return Ok(None);
        };
        let names = self.services.store.names_of_type(to, Some(event.id))?;
        Ok(Some(suggest_name(
            &template,
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
        )))
    }

    /// The name a type change gives the event, if any. A name whose suggestion can't be read keeps its name, and the
    /// person is told so with the reason.
    fn name_or_keep(&self, name: Result<Option<String>, StoreError>) -> Option<String> {
        match name {
            Ok(name) => name,
            Err(e) => {
                tracing::warn!(event = self.id, error = %e, "names unreadable, the name stays");
                let sentence = self
                    .appearance
                    .with_tr(|tr| join_sentences(&read_error_sentence(&e, tr), &tr("The name stays as it is.")));
                self.notifier.error(sentence);
                None
            }
        }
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

#[cfg(test)]
mod tests {
    use timtapper_ui_shared::set_field_script;

    use super::Field;

    #[test]
    fn a_page_field_is_selected_by_its_test_id() {
        assert_eq!(Field::Page("date").selector(), r#"[data-testid="date"]"#);
    }

    #[test]
    fn a_round_notes_field_is_selected_inside_its_own_round_tile() {
        assert_eq!(
            Field::RoundNotes(3).selector(),
            r#"[data-testid="round-3"] [data-testid="round-notes"]"#
        );
    }

    #[test]
    fn the_script_finds_the_input_or_text_area_of_the_selected_field_only() {
        let script = set_field_script(&Field::RoundNotes(3).selector(), "later");
        let scope = Field::RoundNotes(3).selector();
        let query = timtapper_ui_shared::js_string(&format!("{scope} input, {scope} textarea"));
        assert!(script.contains(&format!("querySelector({query})")), "{script}");
        assert!(script.contains("field.value = \"later\";"), "{script}");
    }

    #[test]
    fn two_open_rounds_get_scripts_for_different_tiles() {
        let one = set_field_script(&Field::RoundNotes(1).selector(), "a");
        let three = set_field_script(&Field::RoundNotes(3).selector(), "a");
        assert!(!one.contains(&timtapper_ui_shared::js_string("[data-testid=\"round-3\"]")));
        assert!(!three.contains(&timtapper_ui_shared::js_string("[data-testid=\"round-1\"]")));
    }

    #[test]
    fn an_empty_text_clears_the_field() {
        assert!(set_field_script(&Field::Page("placement").selector(), "").contains("field.value = \"\";"));
    }

    #[test]
    fn quotes_and_breaks_in_a_text_cannot_end_the_script_string() {
        let script = set_field_script(&Field::Page("name").selector(), "x'); alert(1); //\n\"");
        assert!(!script.contains("alert(1)"), "{script}");
        assert!(script.contains("field.value = \"x\\u0027\\u0029\\u003b"), "{script}");
        assert!(script.contains("\\u000a\\u0022\";"), "{script}");
    }

    #[test]
    fn a_non_ascii_text_is_escaped_by_utf16_unit() {
        assert!(set_field_script(&Field::Page("name").selector(), "ñ").contains("field.value = \"\\u00f1\";"));
    }
}
