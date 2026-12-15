/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:21.197183
+ Revised: 	2026/12/15 15:01:55.555742
*/

//! The event "New event" just made, as it was made (the Python app's (1.5.0) `ui/context.py`'s `draft`): leaving its
//! screen without changing or adding anything means it was never wanted, so it is deleted before the list shows. The
//! Events tab sets it; the shell drops it on leaving the event's route.

use dioxus::prelude::*;
use timtapper_events::{Event, EventStore};

use crate::Services;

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

    /// Leaving the draft's screen: deletes it if it is still exactly as made.
    pub fn drop_if_untouched(mut self, services: &Services) {
        let Some(draft) = self.made.take() else { return };
        match services.store.event(draft.id) {
            Ok(current) if current == draft => match services.write(|store| store.delete_event(draft.id)) {
                Ok(()) => tracing::info!(id = draft.id, "draft event left untouched, dropped"),
                Err(e) => tracing::error!(id = draft.id, error = %e, "untouched draft not dropped"),
            },
            Ok(_) => tracing::debug!(id = draft.id, "draft event was changed, kept"),
            Err(e) => tracing::info!(id = draft.id, error = %e, "draft event already gone"),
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
