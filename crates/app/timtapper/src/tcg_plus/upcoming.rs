/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:45:00.000000
+ Revised: 	2026/12/23 04:45:00.000000
*/

//! The pure parts of the Upcoming tab (item 55): the window of days the search covers, the store it is centred on, the
//! radius, and the rows the screen shows from what TCG+ listed. No I/O: the owner reads and this maps.

use std::collections::BTreeSet;

use timtapper_storage::StoreCentre;
use timtapper_tcg_import::short_name;
use timtapper_tcg_importer::Found;
use timtapper_tcg_plus::{EventSearch, ListedEvent};
use timtapper_ui_tcg_plus::{Centre, Price, RADII, UpcomingRow, UpcomingState, UpcomingView};

/// How many days ahead the search looks (four weeks).
pub const DAYS_AHEAD: i64 = 28;

/// The radius when none is saved, or the saved one is no choice.
pub const DEFAULT_KM: u32 = 25;

/// The radius the saved setting gives: one of [`RADII`], else [`DEFAULT_KM`].
#[must_use]
pub fn radius_of(saved: Option<&str>) -> u32 {
    saved
        .and_then(|text| text.parse::<u32>().ok())
        .filter(|km| RADII.contains(km))
        .unwrap_or(DEFAULT_KM)
}

/// The store the search is centred on: the saved one when the person still plays there, else the most played.
#[must_use]
pub fn centre_of<'a>(centres: &'a [StoreCentre], saved: Option<&str>) -> Option<&'a StoreCentre> {
    saved
        .and_then(|name| centres.iter().find(|centre| centre.store == name))
        .or_else(|| centres.first())
}

/// The last day of the window that starts on `today` (`YYYY-MM-DD`); `None` when the clock can't write that day.
#[must_use]
pub fn window_end(today: &str) -> Option<String> {
    timtapper_clock::day_after(today, DAYS_AHEAD)
}

/// The search for `centre` within `km`, over the days `from` to `to` (both `YYYY-MM-DD`, both included).
#[must_use]
pub fn search_of(centre: &StoreCentre, km: u32, (from, to): (&str, &str)) -> EventSearch {
    EventSearch {
        lat: centre.place.lat,
        lng: centre.place.lng,
        from: from.to_owned(),
        to: to.to_owned(),
        km,
    }
}

/// What an event's entry is like now. "Entered" wins when the person is in it; then full, lottery, open, or the time
/// entry opens.
#[must_use]
pub fn state_of(event: &ListedEvent, entered: &BTreeSet<i64>) -> UpcomingState {
    if entered.contains(&event.id) {
        UpcomingState::Entered
    } else if event.full {
        UpcomingState::Full
    } else if event.lottery {
        UpcomingState::Lottery
    } else if event.open {
        UpcomingState::Open
    } else {
        event
            .entry_opens
            .clone()
            .map_or(UpcomingState::Open, UpcomingState::Opens)
    }
}

/// One listed event as the screen shows it. The title is the short name of the series (or the store when there's no
/// series title).
#[must_use]
pub fn row_of(event: &ListedEvent, entered: &BTreeSet<i64>) -> UpcomingRow {
    UpcomingRow {
        tcg_id: event.id,
        title: short_name(event.series_title.as_deref(), Some(&event.store)).unwrap_or_else(|| event.store.clone()),
        store: event.store.clone(),
        starts: event.starts.clone(),
        price: event.fee.as_ref().map(|fee| Price {
            minor: fee.minor,
            currency: fee.currency.clone(),
        }),
        capacity: event.capacity,
        lottery: event.lottery,
        state: state_of(event, entered),
    }
}

/// The choices the view is built from: the stores to pick among, the one searched, and the radius.
pub struct Pick<'a> {
    /// The stores the person has played at, most played first.
    pub centres: &'a [StoreCentre],
    /// The store the search is centred on, when there is one.
    pub chosen: Option<&'a StoreCentre>,
    /// The radius in kilometres.
    pub km: u32,
}

/// The view of the Upcoming tab: the choices, the window (`from`, `to`) and the events soonest first.
#[must_use]
pub fn view(pick: &Pick<'_>, (from, to): (&str, &str), found: &Found, entered: &BTreeSet<i64>) -> UpcomingView {
    let mut rows: Vec<UpcomingRow> = found.events.iter().map(|event| row_of(event, entered)).collect();
    rows.sort_by(|a, b| a.starts.cmp(&b.starts).then(a.tcg_id.cmp(&b.tcg_id)));
    UpcomingView {
        centres: pick
            .centres
            .iter()
            .map(|centre| Centre {
                store: centre.store.clone(),
                played: centre.played,
            })
            .collect(),
        chosen: pick.chosen.map(|centre| centre.store.clone()),
        km: pick.km,
        rows,
        from: from.to_owned(),
        to: to.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use timtapper_events::Place;
    use timtapper_storage::StoreCentre;
    use timtapper_tcg_importer::Found;
    use timtapper_tcg_plus::{Fee, ListedEvent};
    use timtapper_ui_tcg_plus::UpcomingState;

    use super::{Pick, centre_of, radius_of, row_of, search_of, state_of, view, window_end};

    fn centre(store: &str, played: u32) -> StoreCentre {
        StoreCentre {
            store: store.into(),
            place: Place { lat: 41.5, lng: 2.25 },
            played,
        }
    }

    fn event(id: i64, starts: &str) -> ListedEvent {
        ListedEvent {
            id,
            store: "Sample Store".into(),
            series_title: Some("[December 2026] OP Store Tournament".into()),
            starts: starts.into(),
            timezone: "Europe/Madrid".into(),
            entry_opens: None,
            place: None,
            fee: Some(Fee {
                minor: 700,
                currency: "EUR".into(),
            }),
            lottery: false,
            capacity: Some(32),
            full: false,
            open: true,
        }
    }

    #[test]
    fn the_radius_is_a_choice_or_the_default() {
        assert_eq!(radius_of(Some("10")), 10);
        assert_eq!(radius_of(Some("13")), 25, "not one of the choices");
        assert_eq!(radius_of(Some("far")), 25);
        assert_eq!(radius_of(None), 25);
    }

    #[test]
    fn the_centre_is_the_saved_store_while_played_else_the_most_played() {
        let centres = vec![centre("Busy", 5), centre("Quiet", 1)];
        assert_eq!(
            centre_of(&centres, Some("Quiet")).map(|c| c.store.as_str()),
            Some("Quiet")
        );
        assert_eq!(
            centre_of(&centres, Some("Gone")).map(|c| c.store.as_str()),
            Some("Busy")
        );
        assert_eq!(centre_of(&centres, None).map(|c| c.store.as_str()), Some("Busy"));
        assert!(centre_of(&[], None).is_none(), "no store, no centre");
    }

    #[test]
    fn the_window_is_four_weeks_and_the_search_uses_the_store_place() {
        assert_eq!(window_end("2026-12-23").as_deref(), Some("2027-01-20"));
        let search = search_of(&centre("Busy", 1), 25, ("2026-12-23", "2027-01-20"));
        assert_eq!((search.lat, search.lng, search.km), (41.5, 2.25, 25));
        assert_eq!((search.from.as_str(), search.to.as_str()), ("2026-12-23", "2027-01-20"));
    }

    #[test]
    fn the_entry_state_is_entered_then_full_then_lottery_then_open_then_the_opening_time() {
        let mut open = event(1, "2026-12-28T10:00:00");
        assert_eq!(state_of(&open, &BTreeSet::from([1])), UpcomingState::Entered);
        open.full = true;
        assert_eq!(state_of(&open, &BTreeSet::new()), UpcomingState::Full);
        open.full = false;
        open.lottery = true;
        assert_eq!(state_of(&open, &BTreeSet::new()), UpcomingState::Lottery);
        open.lottery = false;
        open.open = false;
        open.entry_opens = Some("2026-12-24T09:00:00+01:00".into());
        assert_eq!(
            state_of(&open, &BTreeSet::new()),
            UpcomingState::Opens("2026-12-24T09:00:00+01:00".into())
        );
    }

    #[test]
    fn a_row_keeps_the_short_name_fee_and_capacity() {
        let row = row_of(&event(7, "2026-12-28T10:00:00"), &BTreeSet::new());
        assert_eq!(row.tcg_id, 7);
        assert_eq!(
            row.title, "Sample Store",
            "the title says only the type, so the store is the name"
        );
        assert_eq!(row.capacity, Some(32));
        assert_eq!(row.price.as_ref().map(|p| p.minor), Some(700));
    }

    #[test]
    fn the_view_lists_the_soonest_first_and_marks_the_entered_ones() {
        let found = Found {
            events: vec![event(2, "2027-01-05T10:00:00"), event(1, "2026-12-28T10:00:00")],
            unreadable: 0,
            pages: 1,
        };
        let entered = BTreeSet::from([2]);
        let centres = vec![centre("Busy", 5)];
        let pick = Pick {
            centres: &centres,
            chosen: centres.first(),
            km: 25,
        };
        let shown = view(&pick, ("2026-12-23", "2027-01-20"), &found, &entered);
        let ids: Vec<(i64, &UpcomingState)> = shown.rows.iter().map(|r| (r.tcg_id, &r.state)).collect();
        assert_eq!(ids, vec![(1, &UpcomingState::Open), (2, &UpcomingState::Entered)]);
        assert_eq!(shown.chosen.as_deref(), Some("Busy"));
        assert_eq!(shown.centres.len(), 1);
    }
}
