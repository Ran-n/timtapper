/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:58.144567
+ Revised: 	2026/12/22 19:32:23.355151
*/

//! The leader picker (the Python app's (1.5.0) `ui/leader_picker.py`): a bottom sheet with a search field, one dot per
//! card colour (a leader must have every chosen colour), a set dropdown and the matching leaders, most played first.
//! The search, colours and set are remembered between openings and runs, as every filter is. A screen asks through
//! [`Picker`]; the shell shows the sheet with [`LeaderPickerSheet`] (in `sheet.rs`).

mod controls;
mod memory;
mod sheet;

use dioxus::prelude::*;
use timtapper_catalog::Leader;

use crate::overlay::Action;

pub use sheet::LeaderPickerSheet;

/// How many leaders the sheet lists before asking for a narrower search.
pub const MAX_RESULTS: usize = 60;

/// An open picker: its title, what a pick does, and the narrowing a filter asks for (none for a round or an event).
#[derive(Clone, PartialEq)]
pub struct PickRequest {
    /// The sheet's title ("Your leader", "Opponent's leader").
    pub title: String,
    /// Runs with the picked leader; dismissing the sheet runs nothing.
    pub on_pick: Action<Leader>,
    /// Limits the list to some leaders and adds an "all" row, as a filter's field does.
    pub scope: Option<PickScope>,
}

/// What a filter's picker offers: only these leader codes, and an "all" row first that clears the filter.
#[derive(Clone, PartialEq)]
pub struct PickScope {
    /// The codes offered (the leaders the person has events with, and the one picked).
    pub codes: Vec<String>,
    /// The "all" row's label ("All leaders").
    pub all_label: String,
    /// Runs when the "all" row is tapped; dismissing the sheet runs nothing.
    pub on_all: Action<()>,
}

/// Opens the picker. Provided once by the shell; read with [`use_picker`].
#[derive(Clone, Copy, PartialEq)]
pub struct Picker {
    open: Signal<Option<(u64, PickRequest)>>,
    /// How many openings there have been: each opening's number is new, even one right after a dismissal, so each
    /// opening is a fresh body.
    openings: Signal<u64>,
}

impl Picker {
    /// A closed picker.
    #[must_use]
    pub fn new() -> Self {
        Self {
            open: Signal::new(None),
            openings: Signal::new(0),
        }
    }

    /// Opens the sheet for `request`. Each opening is a fresh body, so the search field and the dropdown are rebuilt
    /// from the remembered filters, and the catalogue is read again; a filter's state lives in that body, not here.
    pub fn open(mut self, request: PickRequest) {
        let opening = *self.openings.peek() + 1;
        self.openings.set(opening);
        self.open.set(Some((opening, request)));
    }

    fn close(mut self) {
        self.open.set(None);
    }

    /// The open sheet's title, if one is open (for tests).
    #[cfg(feature = "test-hooks")]
    #[must_use]
    pub fn showing(&self) -> Option<String> {
        self.open.peek().as_ref().map(|(_, r)| r.title.clone())
    }

    /// Picks `leader` as a tap on its row would (for tests).
    #[cfg(feature = "test-hooks")]
    pub fn pick(self, leader: Leader) {
        let request = self.open.peek().as_ref().map(|(_, r)| r.clone());
        self.close();
        if let Some(request) = request {
            request.on_pick.run(leader);
        }
    }

    /// Dismisses the sheet as a tap outside it would: nothing is picked (the workspace dismisses it on every route
    /// change, so a sheet opened on one screen never picks for another).
    pub fn dismiss(self) {
        self.close();
    }
}

impl Default for Picker {
    fn default() -> Self {
        Self::new()
    }
}

/// The app's [`Picker`].
///
/// # Panics
/// Outside the shell, which provides it.
#[must_use]
pub fn use_picker() -> Picker {
    use_context()
}
