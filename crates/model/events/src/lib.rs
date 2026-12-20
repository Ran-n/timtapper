/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.756448
+ Revised: 	2026/12/20 17:15:17.494788
*/

//! timtapper's events domain: an event holds rounds, a round holds games, and a round's result and an event's
//! record are derived from the games, never stored. The storage that keeps them implements [`EventStore`].

mod changes;
mod checks;
mod event;
mod fold;
mod game;
mod limits;
mod naming;
mod projection;
mod record;
mod refusal;
mod round;
mod round_plan;
mod store;

pub use changes::{EventChange, GameChange, NewEvent, NewRound, RoundAt, RoundChange};
pub use checks::{
    check_best_of, check_game, check_place_in_field, check_placement, check_players, checked_date, checked_name,
};
pub use event::{Event, EventType, LeaderRef, STAND_IN_CODE};
pub use fold::fold;
pub use game::{Game, GameResult};
pub use limits::{COUNT_MAX, EVENT_NAME_MAX, ROUNDS_MAX, is_count, is_iso_date};
pub use naming::{numbered, suggest_name};
pub use projection::{MAX_SWISS_ROUNDS, Projection, standing};
pub use record::Record;
pub use refusal::Refusal;
pub use round::{Kind, Round};
pub use round_plan::{RoundPlan, plan_new_round, plan_round_change};
pub use store::{EventStore, StoreError};
