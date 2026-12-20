/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:19.914971
+ Revised: 	2026/12/20 02:24:02.799987
*/

//! When a check is due, what is new, and which sets still need a date.

use std::collections::{BTreeMap, BTreeSet};

use timtapper_catalog::{CHECK_INTERVAL_SECS, is_due, new_sources, undated_main_sets};

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn new_sources_are_the_remote_ids_not_known_sorted() {
    assert_eq!(
        new_sources(&set(&["OP-01"]), &set(&["OP-02", "OP-01", "EB-01"])),
        ["EB-01", "OP-02"]
    );
    assert!(new_sources(&set(&["OP-01", "X"]), &set(&["OP-01"])).is_empty());
    assert!(new_sources(&set(&[]), &set(&[])).is_empty());
}

#[test]
fn a_check_is_due_when_never_made_or_a_day_old() {
    let now = 1_800_000_000;
    assert!(is_due(None, now));
    assert!(is_due(Some(now - CHECK_INTERVAL_SECS), now));
    assert!(!is_due(Some(now - CHECK_INTERVAL_SECS + 1), now));
    assert!(!is_due(Some(now), now));
    assert!(
        !is_due(Some(now + 60), now),
        "a clock set back doesn't check every start"
    );
}

#[test]
fn undated_main_sets_are_the_main_sets_without_a_day_sorted_once() {
    let codes: Vec<String> = ["OP03", "OP01", "EB01", "OP03", "ST10"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let releases: BTreeMap<String, String> = [("OP01".to_owned(), "2022-12-02".to_owned())].into();
    assert_eq!(undated_main_sets(&codes, &releases), ["OP03"]);
    assert!(undated_main_sets(&[], &releases).is_empty());
}

#[test]
fn unix_seconds_name_their_utc_day() {
    use timtapper_catalog::day_from_unix;
    assert_eq!(day_from_unix(0), "1970-01-01");
    assert_eq!(day_from_unix(951_782_400), "2000-02-29");
    assert_eq!(day_from_unix(1_798_761_599), "2026-12-31");
    assert_eq!(day_from_unix(1_798_761_600), "2027-01-01");
    assert_eq!(day_from_unix(-1), "1969-12-31");
}

#[test]
fn a_build_stamp_is_the_utc_moment_in_fixed_width_iso() {
    use timtapper_catalog::stamp_from_unix;
    assert_eq!(stamp_from_unix(0), "1970-01-01T00:00:00Z");
    assert_eq!(stamp_from_unix(1_798_761_599), "2026-12-31T23:59:59Z");
    assert_eq!(stamp_from_unix(1_798_761_600), "2027-01-01T00:00:00Z");
    assert_eq!(stamp_from_unix(-1), "1969-12-31T23:59:59Z");
}

#[test]
fn a_build_stamp_of_the_same_day_sorts_after_the_day_alone_and_by_time() {
    use timtapper_catalog::{day_from_unix, stamp_from_unix};
    let morning = stamp_from_unix(1_798_761_600 + 9 * 3600);
    let evening = stamp_from_unix(1_798_761_600 + 21 * 3600);
    assert!(
        day_from_unix(1_798_761_600 + 9 * 3600) < morning,
        "the day alone is older"
    );
    assert!(morning < evening, "a later build of the same day is newer");
    assert!(evening.as_str() < "2027-01-02", "and still before the next day");
}

#[test]
fn a_day_is_86400_seconds() {
    assert_eq!(CHECK_INTERVAL_SECS, 86_400);
    assert!(is_due(Some(0), 86_400));
    assert!(!is_due(Some(0), 86_399));
}

#[test]
fn days_far_from_now_still_fall_on_the_right_date() {
    use timtapper_catalog::day_from_unix;
    // a century that isn't a leap year, and the last day of a 400-year cycle
    assert_eq!(day_from_unix(4_107_456_000), "2100-02-28");
    assert_eq!(day_from_unix(4_107_542_400), "2100-03-01");
    assert_eq!(day_from_unix(4_139_078_400), "2101-03-01");
    assert_eq!(day_from_unix(13_574_563_200), "2400-02-29");
    assert_eq!(day_from_unix(13_574_649_600), "2400-03-01");
}

#[test]
fn an_iso_day_is_shaped_yyyy_mm_dd_and_exists() {
    use timtapper_catalog::is_iso_day;
    for good in ["2024-02-29", "2000-02-29", "2024-04-30", "2024-12-31"] {
        assert!(is_iso_day(good), "{good}");
    }
    for bad in [
        "2023-02-29",
        "1900-02-29",
        "2024-04-31",
        "2024x01-01",
        "2024-01x01",
        "2024-0a-01",
        "2024-01-011",
        "2024-1-1",
        "2024-13-01",
        "0000-02-29", // no year 0, as timtapper_events' dates
        "0000-01-01",
    ] {
        assert!(!is_iso_day(bad), "{bad}");
    }
}

/// A catalogue that only records what it is asked to write.
#[derive(Default)]
struct Recorded {
    leaders: usize,
    releases: usize,
}

impl timtapper_catalog::LeaderStore for Recorded {
    type Error = std::convert::Infallible;

    fn upsert_leaders(
        &mut self,
        records: &[timtapper_catalog::LeaderRecord],
    ) -> Result<timtapper_catalog::Upserted, Self::Error> {
        self.leaders += records.len();
        Ok(timtapper_catalog::Upserted {
            added: records.len(),
            updated: 0,
        })
    }

    fn set_releases(&mut self, releases: &BTreeMap<String, String>) -> Result<usize, Self::Error> {
        self.releases += releases.len();
        Ok(releases.len())
    }

    fn release_dates(&self) -> Result<BTreeMap<String, String>, Self::Error> {
        Ok(BTreeMap::new())
    }

    fn leaders(&self) -> Result<Vec<timtapper_catalog::Leader>, Self::Error> {
        Ok(Vec::new())
    }
}

#[test]
fn installing_the_bundled_list_writes_its_leaders_and_days_and_says_what_changed() {
    let bundled = timtapper_catalog::Bundled::parse(crate::BUNDLED).expect("parses");
    let mut store = Recorded::default();
    let upserted = timtapper_catalog::install_bundled(&mut store, &bundled).expect("installs");
    assert_eq!(upserted.added, bundled.leaders.len());
    assert_eq!(
        (store.leaders, store.releases),
        (bundled.leaders.len(), bundled.releases.len())
    );
}
