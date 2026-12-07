/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.899313
+ Revised: 	2026/12/05 22:26:54.158261
*/

//! Share cards in the app: the leaders a card shows, with their colours from the catalogue and their faces (a
//! downloaded portrait first, else the one bundled with this build), and the card drawn. A leader without a
//! picture yet is drawn as an empty framed tile, and a damaged picture is logged and drawn the same, so one bad file
//! never stops a card from being shared.

use std::collections::BTreeSet;

use image::RgbImage;
use timtapper_catalog::{Leader, LeaderStore};
use timtapper_events::{Event, LeaderRef};
use timtapper_i18n::{Lang, event_type_label};
use timtapper_share::{CardLeader, Context, Leaders, StatsCard};
use timtapper_stats::{matchups, summarize};
use timtapper_storage::SharedStore;
use timtapper_ui_shared::{CardPainter, LocalFuture, StatsCardKind, StatsCardRequest};

/// The app's [`CardPainter`], reading leader colours from the shared database.
pub struct AppCards {
    /// The app's database.
    pub store: SharedStore,
}

impl CardPainter for AppCards {
    fn event_card(&self, event: Event, lang: Lang) -> LocalFuture<Result<Vec<u8>, String>> {
        let store = self.store.clone();
        Box::pin(async move { event_png(&store, &event, lang).await })
    }

    fn stats_card(&self, request: StatsCardRequest) -> LocalFuture<Result<Vec<u8>, String>> {
        let store = self.store.clone();
        Box::pin(async move { stats_png(&store, &request).await })
    }
}

/// A stats card as PNG bytes: the summary, or the matchups, of `request`'s events narrowed by its filters, with the
/// one leader played in the header when the filters name one.
///
/// # Errors
/// The database can't be read or the card can't be drawn.
pub async fn stats_png(store: &SharedStore, request: &StatsCardRequest) -> Result<Vec<u8>, String> {
    let catalog = store
        .leaders()
        .map_err(|e| format!("could not read the leaders: {e}"))?;
    let summary = summarize(&request.events, &request.filters);
    let ms = matchups(&request.events, &request.filters);
    let own_ref = request.filters.own_leader.as_ref().map(|code| LeaderRef {
        code: code.clone(),
        name: catalog
            .iter()
            .find(|l| &l.code == code)
            .map_or_else(|| code.clone(), |l| l.name.clone()),
    });
    let refs: BTreeSet<&LeaderRef> = own_ref
        .iter()
        .chain(ms.iter().filter_map(|m| m.opponent.as_ref()))
        .collect();
    let leaders = card_leaders(&catalog, &refs).await;
    let lang = request.lang;
    let tr = move |s: &str| lang.translate(s);
    let ctx = Context {
        leaders: &leaders,
        tr: &tr,
    };
    let card = StatsCard {
        scope: &request.scope,
        summary: &summary,
        own: own_ref.as_ref().and_then(|r| leaders.get(&r.code)),
    };
    let drawn = match request.kind {
        StatsCardKind::Summary => timtapper_share::summary_card(&card, &ctx),
        StatsCardKind::Matchups => timtapper_share::matchups_card(&card, &ms, &ctx),
    };
    drawn.map_err(|e| e.to_string())
}

/// `event`'s share card as PNG bytes, worded in `lang`.
///
/// # Errors
/// The database can't be read or the card can't be drawn.
pub async fn event_png(store: &SharedStore, event: &Event, lang: Lang) -> Result<Vec<u8>, String> {
    let catalog = store
        .leaders()
        .map_err(|e| format!("could not read the leaders: {e}"))?;
    let leaders = card_leaders(&catalog, &shown(event)).await;
    let tr = move |s: &str| lang.translate(s);
    let ctx = Context {
        leaders: &leaders,
        tr: &tr,
    };
    timtapper_share::event_card(event, &event_type_label(&tr, event.event_type.key()), &ctx).map_err(|e| e.to_string())
}

/// Every leader `event`'s card shows: yours and each opponent's.
fn shown(event: &Event) -> BTreeSet<&LeaderRef> {
    event
        .leader
        .iter()
        .chain(event.rounds.iter().filter_map(|r| r.opponent.as_ref()))
        .collect()
}

/// The card's leaders: names as the event stored them, colours from the catalogue, and faces.
async fn card_leaders(catalog: &[Leader], refs: &BTreeSet<&LeaderRef>) -> Leaders {
    let mut leaders = Leaders::new();
    for reference in refs {
        let colors = catalog
            .iter()
            .find(|l| l.code == reference.code)
            .map(|l| l.colors.clone())
            .unwrap_or_default();
        let leader = CardLeader {
            code: reference.code.clone(),
            name: reference.name.clone(),
            colors,
            portrait: face(&reference.code).await,
        };
        leaders.insert(reference.code.clone(), leader);
    }
    leaders
}

/// `code`'s portrait; `None` when there is none or it can't be read (drawn as an empty framed tile).
async fn face(code: &str) -> Option<RgbImage> {
    let bytes = crate::portraits::bytes(code).await?;
    match image::load_from_memory(&bytes) {
        Ok(picture) => Some(picture.to_rgb8()),
        Err(e) => {
            tracing::warn!(code, error = %e, "portrait unreadable, drawn empty");
            None
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use timtapper_events::{Event, EventType, Kind, LeaderRef, Round};

    fn leader(code: &str) -> LeaderRef {
        LeaderRef {
            code: code.into(),
            name: code.into(),
        }
    }

    fn round(round_no: u32, opponent: Option<LeaderRef>) -> Round {
        Round {
            round_no,
            kind: if opponent.is_some() { Kind::Swiss } else { Kind::Bye },
            opponent,
            best_of: 1,
            notes: String::new(),
            games: vec![],
        }
    }

    #[test]
    fn a_card_shows_your_leader_and_each_opponent_once() {
        let event = Event {
            id: 1,
            name: "Locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-12-02".into(),
            leader: Some(leader("OP01-001")),
            notes: String::new(),
            rounds: vec![
                round(1, Some(leader("OP02-001"))),
                round(2, None),
                round(3, Some(leader("OP02-001"))),
            ],
            placement: None,
            players: None,
            dropped: false,
            set_code: None,
        };
        let codes: Vec<&str> = super::shown(&event).iter().map(|l| l.code.as_str()).collect();
        assert_eq!(codes, ["OP01-001", "OP02-001"]);
    }
}
