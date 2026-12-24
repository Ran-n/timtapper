/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:51:18.701873
+ Revised: 	2026/12/25 00:04:26.400011
*/

//! The kept TCG+ list (item 35): what the screen shows at once, and how a refresh's first page and an older page are
//! merged into the kept tabs. Pure: the store and the calls are in `owner_kept.rs`.

use std::collections::BTreeMap;

use timtapper_storage::KeptEvent;
use timtapper_tcg_importer::Listing;
use timtapper_tcg_plus::EventSummary;
use timtapper_ui_tcg_plus::ListingView;

use super::rows;

/// TCG+'s `selected_tab` of the entered events.
pub const ENTERED: u8 = 1;
/// TCG+'s `selected_tab` of the past events.
pub const PAST: u8 = 3;

/// The kept form of one of TCG+'s events.
#[must_use]
pub fn kept_event(summary: &EventSummary) -> KeptEvent {
    KeptEvent {
        tcg_id: summary.event(),
        series_title: summary.event_series_title.clone(),
        organiser: summary.organizer_name.clone(),
        start: summary.start_datetime.clone(),
    }
}

/// Whether a page is the whole tab (TCG+ has no more after it) or only its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extent {
    /// TCG+ has more events after this page.
    Start,
    /// This page is the whole tab.
    Whole,
}

/// A kept tab after a refresh read its first page: the fresh page first, then the kept events the page doesn't list.
/// When the page is the `Whole` tab, nothing kept is left behind.
#[must_use]
pub fn merge_first_page(kept: &[KeptEvent], fresh: Vec<KeptEvent>, extent: Extent) -> Vec<KeptEvent> {
    if extent == Extent::Whole {
        return fresh;
    }
    let listed: Vec<i64> = fresh.iter().map(|event| event.tcg_id).collect();
    let tail = kept.iter().filter(|event| !listed.contains(&event.tcg_id)).cloned();
    fresh.iter().cloned().chain(tail).collect()
}

/// A kept tab with an older page added at its end; events it already holds keep their place.
#[must_use]
pub fn append_page(mut kept: Vec<KeptEvent>, page: Vec<KeptEvent>) -> Vec<KeptEvent> {
    for event in page {
        if !kept.iter().any(|known| known.tcg_id == event.tcg_id) {
            kept.push(event);
        }
    }
    kept
}

/// Whether TCG+ has past events not yet kept: the kept count is short of TCG+'s total, or, with no total, the tab
/// holds events at all (paging goes on until an empty page says otherwise).
#[must_use]
pub fn more_past(kept_count: usize, total: Option<u32>) -> bool {
    match total {
        Some(total) => usize::try_from(total).is_ok_and(|total| kept_count < total),
        None => kept_count > 0,
    }
}

/// The screen's list: the kept entered events, then the kept past ones, each marked when stored.
#[must_use]
pub fn view(
    entered: (&[KeptEvent], Option<&str>),
    past: (&[KeptEvent], Option<u32>, Option<&str>),
    stored: &BTreeMap<i64, i64>,
    checking: &[i64],
) -> ListingView {
    let (entered_events, entered_at) = entered;
    let (past_events, past_total, past_at) = past;
    let listed: Vec<Listing> = entered_events
        .iter()
        .chain(past_events)
        .map(|event| Listing {
            id: event.tcg_id,
            series_title: event.series_title.clone(),
            organizer: event.organiser.clone(),
            start: event.start.clone(),
            imported: stored.contains_key(&event.tcg_id),
        })
        .collect();
    ListingView {
        rows: rows::rows(&listed, stored, checking),
        updated: entered_at.into_iter().chain(past_at).max().map(str::to_owned),
        more: more_past(past_events.len(), past_total),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use timtapper_storage::KeptEvent;

    use super::{Extent, append_page, merge_first_page, more_past, view};

    fn kept(tcg_id: i64) -> KeptEvent {
        KeptEvent {
            tcg_id,
            series_title: None,
            organiser: None,
            start: None,
        }
    }

    fn ids(events: &[KeptEvent]) -> Vec<i64> {
        events.iter().map(|event| event.tcg_id).collect()
    }

    #[test]
    fn a_refresh_puts_the_fresh_page_first_and_keeps_the_older_tail() {
        let merged = merge_first_page(&[kept(1), kept(2), kept(3)], vec![kept(9), kept(1)], Extent::Start);
        assert_eq!(ids(&merged), vec![9, 1, 2, 3]);
    }

    #[test]
    fn a_complete_refresh_is_the_whole_tab() {
        let merged = merge_first_page(&[kept(1), kept(2)], vec![kept(5)], Extent::Whole);
        assert_eq!(ids(&merged), vec![5], "an event TCG+ no longer lists is dropped");
    }

    #[test]
    fn an_older_page_appends_only_events_not_kept() {
        let appended = append_page(vec![kept(1), kept(2)], vec![kept(2), kept(3)]);
        assert_eq!(ids(&appended), vec![1, 2, 3]);
    }

    #[test]
    fn more_follows_the_total_and_without_one_the_tab_being_empty() {
        assert!(more_past(50, Some(355)));
        assert!(!more_past(355, Some(355)));
        assert!(!more_past(360, Some(355)), "a list longer than the total is complete");
        assert!(more_past(3, None));
        assert!(!more_past(0, None));
    }

    #[test]
    fn the_view_marks_stored_and_set_aside_events_and_shows_the_later_read_time() {
        let stored = BTreeMap::from([(2_i64, 77_i64)]);
        let shown = view(
            (&[kept(1)], Some("2026-12-22 09:00")),
            (&[kept(2), kept(3)], Some(10), Some("2026-12-22 18:04")),
            &stored,
            &[3],
        );
        assert_eq!(
            shown.rows.iter().map(|row| row.tcg_id).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        assert_eq!(shown.rows[1].stored, Some(77));
        assert!(
            shown.rows[2].check,
            "an event set aside by Import all is in Check these"
        );
        assert!(!shown.rows[0].check && !shown.rows[1].check, "the others are not");
        assert_eq!(shown.updated.as_deref(), Some("2026-12-22 18:04"));
        assert!(shown.more);
    }
}
