/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.899313
+ Revised: 	2026/12/22 19:47:44.728674
*/

//! Share cards in the app: the leaders a card shows, with their colours from the catalogue and their faces (a
//! downloaded portrait first, else the one bundled with this build), and the card drawn. A leader without a
//! picture yet is drawn as an empty framed tile, and a damaged picture is logged and drawn the same, so one bad file
//! never stops a card from being shared.

use std::collections::BTreeSet;

use image::RgbImage;
use timtapper_catalog::{Leader, LeaderStore, STAND_IN_NAME};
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
    let leaders = card_leaders(&catalog, &refs, request.lang).await;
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
    let leaders = card_leaders(&catalog, &shown(event), lang).await;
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

/// The card's leaders: names as the event stored them (the stand-in's in `lang`), colours from the catalogue, and faces.
async fn card_leaders(catalog: &[Leader], refs: &BTreeSet<&LeaderRef>, lang: Lang) -> Leaders {
    let mut leaders = Leaders::new();
    for reference in refs {
        let colors = catalog
            .iter()
            .find(|l| l.code == reference.code)
            .map(|l| l.colors.clone())
            .unwrap_or_default();
        let leader = CardLeader {
            code: reference.code.clone(),
            name: shown_name(reference, lang),
            colors,
            portrait: face(&reference.code).await,
        };
        leaders.insert(reference.code.clone(), leader);
    }
    leaders
}

/// `reference`'s name on a card: the stand-in's is translated.
fn shown_name(reference: &LeaderRef, lang: Lang) -> String {
    if reference.is_stand_in() {
        lang.translate(STAND_IN_NAME)
    } else {
        reference.name.clone()
    }
}

/// The largest portrait file read (the bundled ones are a few kilobytes; a downloaded one is no bigger).
const PORTRAIT_MAX_BYTES: usize = 4 << 20;
/// The largest width or height of a portrait picture decoded.
const PORTRAIT_MAX_SIDE: u32 = 4096;

/// `code`'s portrait; `None` when there is none or it can't be read (drawn as an empty framed tile).
async fn face(code: &str) -> Option<RgbImage> {
    let bytes = crate::portraits::bytes(code).await?;
    match decode_portrait(&bytes) {
        Ok(picture) => Some(picture),
        Err(e) => {
            tracing::warn!(code, error = %e, "portrait unreadable, drawn empty");
            None
        }
    }
}

/// Decodes a portrait, refusing a file over [`PORTRAIT_MAX_BYTES`] and a picture over [`PORTRAIT_MAX_SIDE`] a side
/// before any pixel is decoded, so a crafted file can't take the memory.
fn decode_portrait(bytes: &[u8]) -> Result<RgbImage, String> {
    if bytes.len() > PORTRAIT_MAX_BYTES {
        return Err(format!(
            "{} bytes is more than the {PORTRAIT_MAX_BYTES} allowed",
            bytes.len()
        ));
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(PORTRAIT_MAX_SIDE);
    limits.max_image_height = Some(PORTRAIT_MAX_SIDE);
    reader.limits(limits);
    reader
        .decode()
        .map(|picture| picture.to_rgb8())
        .map_err(|e| e.to_string())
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
            source: timtapper_events::Source::Manual,
            table_no: None,
            opponent_name: None,
            opponent_member: None,
            user_set: std::collections::BTreeSet::default(),
            round_no,
            kind: if opponent.is_some() { Kind::Swiss } else { Kind::Bye },
            opponent,
            best_of: 1,
            notes: String::new(),
            games: vec![],
        }
    }

    #[test]
    fn a_card_names_the_stand_in_in_the_readers_language() {
        let stand_in = LeaderRef {
            code: timtapper_events::STAND_IN_CODE.into(),
            name: super::STAND_IN_NAME.into(),
        };
        assert_eq!(super::shown_name(&stand_in, super::Lang::Es), "Otro líder");
        assert_eq!(super::shown_name(&stand_in, super::Lang::En), "Other leader");
        let real = leader("OP01-001");
        assert_eq!(super::shown_name(&real, super::Lang::Es), real.name);
    }

    #[test]
    fn a_portrait_is_decoded_within_its_limits_only() {
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbImage::new(2, 3)
            .write_to(&mut png, image::ImageFormat::Png)
            .expect("encoded");
        assert_eq!(
            super::decode_portrait(png.get_ref()).map(|p| p.dimensions()),
            Ok((2, 3))
        );
        let mut wide = std::io::Cursor::new(Vec::new());
        image::RgbImage::new(super::PORTRAIT_MAX_SIDE + 1, 1)
            .write_to(&mut wide, image::ImageFormat::Png)
            .expect("encoded");
        assert!(super::decode_portrait(wide.get_ref()).is_err(), "too wide is refused");
        assert!(super::decode_portrait(&vec![0u8; super::PORTRAIT_MAX_BYTES + 1]).is_err());
        assert!(super::decode_portrait(b"not a picture").is_err());
    }

    #[test]
    fn a_card_shows_your_leader_and_each_opponent_once() {
        let event = Event {
            source: timtapper_events::Source::Manual,
            tcg_plus_event_id: None,
            refreshed_at: None,
            user_set: std::collections::BTreeSet::default(),
            id: 1,
            name: "Locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-12-02".into(),
            leader: Some(leader("OP01-001")),
            notes: String::new(),
            store: String::new(),
            rounds: vec![
                round(1, Some(leader("OP02-001"))),
                round(2, None),
                round(3, Some(leader("OP02-001"))),
            ],
            placement: None,
            players: None,
            dropped: false,
            finished: false,
            set_code: None,
        };
        let codes: Vec<&str> = super::shown(&event).iter().map(|l| l.code.as_str()).collect();
        assert_eq!(codes, ["OP01-001", "OP02-001"]);
    }
}
