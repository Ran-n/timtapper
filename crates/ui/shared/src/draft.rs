/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:21.197183
+ Revised: 	2026/12/21 15:20:58.055476
*/

//! The event "New event" just made, as it was made (the Python app's (1.5.0) `ui/context.py`'s `draft`): leaving its
//! screen without changing or adding anything means it was never wanted, so it is deleted before the list shows. The
//! Events tab sets it; the shell drops it on leaving the event's route.

use dioxus::prelude::*;
use timtapper_events::{Event, EventStore, Refusal, StoreError};

use crate::{Appearance, Notifier, Services, read_error_sentence};

#[cfg(test)]
mod tests;

/// The untouched new event, if any. Provided once by the shell; read with [`use_draft`].
#[derive(Clone, Copy, PartialEq)]
pub struct Draft {
    made: Signal<Option<Event>>,
}

impl Draft {
    /// No draft.
    #[must_use]
    pub fn new() -> Self {
        Self {
            made: Signal::new(None),
        }
    }

    /// `event` was just made by "New event".
    pub fn made(mut self, event: Event) {
        self.made.set(Some(event));
    }

    /// The draft's id, if there is one.
    #[must_use]
    pub fn id(&self) -> Option<i64> {
        self.made.peek().as_ref().map(|e| e.id)
    }

    /// Leaving the draft's screen: deletes it if it is still exactly as made. A draft that can't be deleted, or read,
    /// is told to the person (it stays in the list); one already gone is only logged.
    pub fn drop_if_untouched(mut self, services: &Services, notifier: Notifier, appearance: &Appearance) {
        let Some(draft) = self.made.take() else { return };
        match services.store.event(draft.id) {
            Ok(current) if current == draft => match services.write(|store| store.delete_event(draft.id)) {
                Ok(()) => tracing::info!(id = draft.id, "draft event left untouched, dropped"),
                Err(e) => {
                    tracing::error!(id = draft.id, error = %e, "untouched draft not dropped");
                    notifier.error(
                        appearance
                            .tr("The new event you left untouched could not be deleted, so it stays in your events."),
                    );
                }
            },
            Ok(_) => tracing::debug!(id = draft.id, "draft event was changed, kept"),
            Err(StoreError::Refused(Refusal::EventNotFound(_))) => {
                tracing::info!(id = draft.id, "draft event already gone");
            }
            Err(e) => {
                tracing::error!(id = draft.id, error = %e, "draft event unreadable, kept");
                notifier.error(appearance.with_tr(|tr| read_error_sentence(&e, tr)));
            }
        }
    }
}

impl Default for Draft {
    fn default() -> Self {
        Self::new()
    }
}

/// The app's [`Draft`].
///
/// # Panics
/// Outside the shell, which provides it.
#[must_use]
pub fn use_draft() -> Draft {
    use_context()
}

/// The path of event `id`'s screen, for screens that open it without knowing the workspace's routes (the workspace
/// test pins it to its `Route::Event`).
#[must_use]
pub fn event_path(id: i64) -> String {
    format!("/event/{id}")
}

/// The path of the rank simulator, for an event's "Simulate this event" (the workspace test pins it to its
/// `Route::Simulator`).
pub const SIMULATOR_PATH: &str = "/simulator";
