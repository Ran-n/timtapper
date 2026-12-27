/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:45.784322
+ Revised: 	2026/12/27 14:04:04.949646
*/

//! What every screen shares, as the Python app's (1.5.0) `ui/theme.py` and the Python app's (1.5.0) `ui/widgets.py`:
//! the eight themes in light and dark, the colour arithmetic behind them, the app's icons, and the small building
//! blocks the screens are made of. Components take their data as props and report presses upwards; nothing here reads
//! the database or the platform.

use dioxus::prelude::*;

mod appearance;
mod color;
mod confirm;
mod count;
mod delivery;
mod draft;
mod dropdown;
mod errors;
mod event_rounds;
mod facts;
mod filters;
mod fonts;
mod icon;
pub mod icons;
mod in_flight;
mod js_literal;
mod leader_picker;
mod leaders;
mod legible;
mod notifier;
mod overlay;
mod palettes;
mod radio;
mod reporter;
mod save_notice;
mod saved_text;
mod services;
mod showcase;
mod stale;
#[cfg(feature = "test-support")]
pub mod test_support;
mod theme;
mod tops;
mod updates;
mod widgets;

/// The shared stylesheet: every widget's look, in the theme's CSS variables.
pub const SHARED_CSS: Asset = asset!("/assets/shared.css");

pub use appearance::{Appearance, AppearanceActions, use_appearance, use_appearance_actions};
pub use color::{contrast, mix};
pub use confirm::{ConfirmDialog, Confirmer, Question, use_confirmer};
pub use count::{CountText, not_whole_count, read_count};
pub use delivery::hand_over;
pub use draft::{Draft, event_path, use_draft};
pub use dropdown::Dropdown;
pub use errors::{
    FailureOnce, join_sentences, open_error_sentence, open_failed_sentence, read_error_sentence, refusal_reason,
    store_error_sentence,
};
pub use event_rounds::{SteppedRounds, forget_all_rounds, forget_rounds, move_rounds, step_rounds, stepped_rounds};
pub use facts::{AppFacts, Build, use_app_facts};
pub use filters::{
    FilterDropdowns, FilterScope, event_stage, events_shown, narrowed_events, pill_class, remember_filters,
    remembered_filters,
};
pub use fonts::font_faces;
pub use icon::IconView;
pub use icons::Icon;
pub use in_flight::{Claim, InFlight};
pub use js_literal::{js_string, set_field_script, show_text_in_field};
pub use leader_picker::{LeaderPickerSheet, MAX_RESULTS, PickRequest, PickScope, Picker, use_picker};
pub use leaders::{leader_of, provide_leaders, use_leaders, use_release_dates};
pub use legible::{INK_AIM, Inks, MIN_BOUNDARY_CONTRAST, MIN_TEXT_CONTRAST};
pub use notifier::{Notice, NoticeKind, Notices, Notifier, use_notifier};
pub use overlay::{Action, KeyAction, focus_into, focus_test_id, handle_key, key_action, restore_focus};
pub use radio::{RadioSegment, move_choice, next_group, segment_id};
pub use reporter::{Reporter, remember_setting};
pub use save_notice::{NoticeOnce, notice_due, tell_not_kept};
pub use saved_text::{SavedText, use_saved_text, verbatim};
pub use services::{
    BackgroundChange, CardPainter, LeaderUpdateError, LeaderUpdates, LeadersUpdated, LocalFuture, Portraits, Services,
    SettingsStore, StatsCardKind, StatsCardRequest, use_portraits, use_services,
};
pub use showcase::{SHOWCASE, Showcase, ShowcaseView, use_showcase};
pub use stale::StaleBanner;
pub use theme::{AppTheme, Brightness, DEFAULT_THEME, Mode, Scheme, ThemeName, get_theme, themes};
pub use tops::{Reach, Tops, use_history};
pub use updates::{
    Schedule, UpdateActions, UpdateBanner, UpdateError, UpdateLink, UpdateState, UpdateStatus, UpdateTask, Updates,
    error_sentence, progress_text, reason_text, status_line, use_updates,
};
pub use widgets::*;
