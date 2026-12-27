/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:22.240194
+ Revised: 	2026/12/27 06:08:10.155076
*/

//! Small remembered values (the leader check's state now; every setting later): text by key, kept in
//! `<data>/settings.json` on Windows and Android, in the browser's local storage on the web. Each change is written
//! at once, whole.

pub mod legacy;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use native::{OpenError, Prefs, keep_aside};
#[cfg(target_arch = "wasm32")]
pub use web::Prefs;

/// The key the language chosen in Settings is kept under (`"en"`, `"es"` or `"gl"`).
pub const LANGUAGE: &str = "lang";
/// The key the leader check's last run is kept under (Unix seconds).
pub const LEADERS_CHECKED: &str = "leaders_checked";
/// The key the set ids of the last leader update are kept under (comma-joined).
pub const LEADER_SOURCES: &str = "leader_sources";
/// The key the leader check's retries for portraits that didn't download are counted under.
pub const LEADER_PORTRAIT_RETRIES: &str = "leader_portrait_retries";
/// The key a pending full leader sync is kept under (`"1"`): set when the bundled list is installed over the database,
/// which overwrites the online corrections, so the next check fetches every leader whatever sets are new.
pub const LEADERS_RESYNC: &str = "leaders_resync";
/// The key the `generated` stamp of the bundled leader list last installed is kept under (`YYYY-MM-DDTHH:MM:SSZ`, UTC; a
/// day alone in older builds).
pub const BUNDLED_LEADERS: &str = "bundled_leaders";
/// The key the theme chosen in Settings is kept under (`"gruvbox"`, `"nord"`…).
pub const THEME: &str = "theme";
/// The key the theme mode is kept under (`"system"`, `"light"` or `"dark"`).
pub const THEME_MODE: &str = "theme_mode";
/// The key the last tab shown is kept under (`"events"`, `"stats"`, `"simulator"` or `"settings"`).
pub const TAB: &str = "tab";
/// The key the rank simulator's field size is kept under (digits).
pub const SIMULATOR_PLAYERS: &str = "simulator_players";
/// The key the simulator's Swiss rounds are kept under (digits; empty follows the rules' table for the field size).
pub const SIMULATOR_ROUNDS: &str = "simulator_rounds";
/// The key the rank simulator's record is kept under (`"<wins>-<losses>"`).
pub const SIMULATOR_RECORD: &str = "simulator_record";
/// The key the leader picker's search is kept under.
pub const PICKER_QUERY: &str = "picker_query";
/// The key the leader picker's colour chips are kept under (comma-joined colour names).
pub const PICKER_COLORS: &str = "picker_colors";
/// The key the leader picker's set filter is kept under (a set code, empty for all sets).
pub const PICKER_SET: &str = "picker_set";
/// The key the rounds left open on the last 30 events shown are kept under (`"<event id>:<round>,<round>…;…"`).
pub const OPEN_ROUNDS: &str = "open_rounds";
/// The key whether an event's "Tops you can reach" section is open is kept under (`"true"` or `"false"`; open when unset).
pub const TOPS_OPEN: &str = "tops_open";
/// The key the Swiss rounds set on the last 30 events they were changed on are kept under (`"<event id>:<rounds>;…"`).
pub const EVENT_SWISS_ROUNDS: &str = "event_swiss_rounds";
/// The key whether an event's Standings section is open is kept under (`"true"` or `"false"`).
pub const STANDINGS_OPEN: &str = "standings_open";
/// The key the round whose standings table an event shows was last picked at (a round number).
pub const STANDINGS_ROUND: &str = "standings_round";
/// The key whether the standings table shows every row, not the window around the own row, is kept under (`"true"` or
/// `"false"`).
pub const STANDINGS_ALL: &str = "standings_all";
/// The key whether the Events tab's filter panel is open is kept under (`"true"` or `"false"`).
pub const EVENTS_FILTERS_OPEN: &str = "events_filters_open";
/// The key the Events tab's leader filter is kept under (a catalogue code, empty for any leader).
pub const EVENTS_FILTER_LEADER: &str = "events_filter_leader";
/// The key the Events tab's event-type filter is kept under (an event type key, empty for any type).
pub const EVENTS_FILTER_TYPE: &str = "events_filter_type";
/// The key the Events tab's search is kept under.
pub const EVENTS_FILTER_QUERY: &str = "events_filter_query";
/// The key the Events tab's set filter is kept under (a set code, empty for all sets).
pub const EVENTS_FILTER_SET: &str = "events_filter_set";
/// The key the Stats tab's leader filter is kept under (a catalogue code, empty for any leader).
pub const STATS_FILTER_LEADER: &str = "stats_filter_leader";
/// The key the Stats tab's event-type filter is kept under (an event type key, empty for any type).
pub const STATS_FILTER_TYPE: &str = "stats_filter_type";
/// The key the Stats tab's search is kept under.
pub const STATS_FILTER_QUERY: &str = "stats_filter_query";
/// The key the Stats tab's set filter is kept under (a set code, empty for all sets).
pub const STATS_FILTER_SET: &str = "stats_filter_set";
/// The key the view the Stats tab was left on is kept under (`"overview"`, `"matchups"` or `"opponents"`).
pub const STATS_VIEW: &str = "stats_view";
/// The key the matchups' order is kept under (`"most"`, `"best"` or `"worst"`).
pub const STATS_MATCHUPS_ORDER: &str = "stats_matchups_order";
/// The key the fewest matches a matchup needs to be listed is kept under (empty for any number).
pub const STATS_MATCHUPS_MIN: &str = "stats_matchups_min";
/// The key the opponents' order is kept under (`"most"`, `"best"`, `"worst"` or `"recent"`).
pub const STATS_OPPONENTS_ORDER: &str = "stats_opponents_order";
/// The key the fewest matches an opponent needs to be listed is kept under (empty for any number).
pub const STATS_OPPONENTS_MIN: &str = "stats_opponents_min";
/// The key the Bandai TCG+ import queue is kept under (the ids still to import, comma-joined).
pub const TCG_PLUS_QUEUE: &str = "tcg_plus_queue";
/// The key whether an Import all is under way (`"true"`, else empty): still so at a start, the app was closed or lost the
/// connection in the middle, and the import carries on by itself.
pub const TCG_PLUS_RUN_GOING: &str = "tcg_plus_run_going";
/// The key of when this device first read its stored TCG+ events again by itself (Unix seconds): one with no names read
/// before that is read once more.
pub const TCG_PLUS_READING_SINCE: &str = "tcg_plus_reading_since";
/// The TCG+ events set aside to be checked before Import all imports them (item 49).
pub const TCG_PLUS_CHECK: &str = "tcg_plus_check";
/// The possible duplicates the person said are not the same: `imported:hand-made` pairs, comma-separated (item 49).
pub const TCG_PLUS_NOT_SAME: &str = "tcg_plus_not_same";
/// The key the signed-in TCG+ player's name is kept under, for showing offline (empty when signed out).
pub const TCG_PLUS_NAME: &str = "tcg_plus_name";
/// The key the signed-in TCG+ player's member number is kept under, for showing offline (empty when signed out).
pub const TCG_PLUS_MEMBER: &str = "tcg_plus_member";
/// The key whether the live notices of a running TCG+ event are on (`"true"` or `"false"`; on when unset).
pub const TCG_PLUS_LIVE_NOTICES: &str = "tcg_plus_live_notices";
/// The key whether the TCG+ sign-in remembers the e-mail the person typed, to fill it in next time (`"true"` or
/// `"false"`; off when unset). The e-mail itself is kept in the secret store, never here.
pub const TCG_PLUS_REMEMBER_EMAIL: &str = "tcg_plus_remember_email";
/// The key of the store the Upcoming search is centred on (its name as the import stores it; the most played store
/// when unset or no longer played at).
pub const TCG_PLUS_UPCOMING_STORE: &str = "tcg_plus_upcoming_store";
/// The key of the Upcoming search's radius in kilometres (5, 10, 25 or 50; 25 when unset or another number).
pub const TCG_PLUS_UPCOMING_KM: &str = "tcg_plus_upcoming_km";
/// The key of the From TCG+ tab last open (`mine` or `upcoming`; `mine` when unset).
pub const TCG_PLUS_TAB: &str = "tcg_plus_tab";
/// The prefix of the key each TCG+ event's live state is kept under (`tcg_plus_live:<event id>`): `r<round>` for the
/// last round told, `ended` once the end was told.
pub const TCG_PLUS_LIVE_PREFIX: &str = "tcg_plus_live:";
