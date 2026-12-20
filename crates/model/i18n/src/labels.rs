/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:31:34.152415
+ Revised: 	2026/12/20 12:27:07.448854
*/

//! Labels built from texts: an event type's name, a new event's name, a standing, a bracket, a card colour.

use timtapper_events::{Event, Projection};

use crate::{Translate, fill};

/// Event types without standings: their placement and player count aren't asked for or shown.
pub const UNRANKED_EVENT_TYPES: [&str; 1] = ["testing"];

/// The top-cut sizes a placement is read as, after 1st and 2nd.
pub const BRACKETS: [u32; 8] = [4, 8, 16, 32, 64, 128, 256, 512];

/// An event type key's name and its new events' name (`{n}` counts that type's events).
fn type_texts(key: &str) -> (&'static str, &'static str) {
    match key {
        "testing" => ("Testing", "Testing #{n}"),
        "pirates_party" => ("Pirates Party", "Pirates Party #{n}"),
        "locals" => ("Locals", "Local #{n}"),
        "release" => ("Release event", "Release #{n}"),
        "sealed" => ("Sealed", "Sealed #{n}"),
        "heroines_battle" => ("Heroines Battle", "Heroines Battle #{n}"),
        "team" => ("Team battle", "Team battle #{n}"),
        "store_championship" => ("Store Championship", "Store Championship #{n}"),
        "store_treasure_cup" => ("Store Treasure Cup", "Store Treasure Cup #{n}"),
        "treasure_cup" => ("Treasure Cup", "Treasure Cup #{n}"),
        "flagship" => ("Flagship Battle", "Flagship #{n}"),
        "extra_battle" => ("Extra Grand Battle", "Extra Battle #{n}"),
        "regional" => ("Regional", "Regional #{n}"),
        "national" => ("National", "National #{n}"),
        "worlds" => ("World Championship", "Worlds #{n}"),
        _ => ("Other", "Event #{n}"),
    }
}

/// The name of an event type key; "Other" for a key no longer offered.
#[must_use]
pub fn event_type_label(tr: Translate<'_>, key: &str) -> String {
    tr(type_texts(key).0)
}

/// What a new event of type `key` is called until it is renamed; `{n}` counts that type's events.
#[must_use]
pub fn event_name_template(tr: Translate<'_>, key: &str) -> String {
    tr(type_texts(key).1)
}

/// `#3 of 32`, `#3` or `32 players`; `None` when neither is known.
#[must_use]
pub fn standing_label(tr: Translate<'_>, placement: Option<u32>, players: Option<u32>) -> Option<String> {
    let (place, field) = (placement.map(|p| p.to_string()), players.map(|p| p.to_string()));
    match (place, field) {
        (Some(place), Some(players)) => Some(fill(
            &tr("#{place} of {players}"),
            &[("place", &place), ("players", &players)],
        )),
        (Some(place), None) => Some(fill(&tr("#{place}"), &[("place", &place)])),
        (None, Some(players)) => Some(fill(&tr("{players} players"), &[("players", &players)])),
        (None, None) => None,
    }
}

/// Where `event`'s placement lands, as standings are talked about: "1st place", "2nd place", "Top 8", … "Outside the
/// top 512"; "Dropped" when you left; `None` when neither is known.
#[must_use]
pub fn bracket_label(tr: Translate<'_>, event: &Event) -> Option<String> {
    if event.dropped {
        return Some(tr("Dropped"));
    }
    let placement = event.placement?;
    Some(match placement {
        0..=1 => tr("1st place"),
        2 => tr("2nd place"),
        _ => match BRACKETS.iter().find(|size| placement <= **size) {
            Some(cut) => fill(&tr("Top {n}"), &[("n", &cut.to_string())]),
            None => fill(
                &tr("Outside the top {n}"),
                &[("n", &BRACKETS[BRACKETS.len() - 1].to_string())],
            ),
        },
    })
}

/// The top a range of ranks reads as: the smallest bracket that holds its middle.
enum Cut {
    /// Inside the top 2.
    Final,
    /// A bracket of [`BRACKETS`].
    Top(u32),
    /// Past the largest bracket.
    Outside(u32),
}

fn cut(projection: Projection) -> Cut {
    let middle = projection.middle();
    if middle <= 2 {
        return Cut::Final;
    }
    BRACKETS
        .iter()
        .find(|size| middle <= **size)
        .map_or(Cut::Outside(BRACKETS[BRACKETS.len() - 1]), |size| Cut::Top(*size))
}

/// Which top a Swiss record in progress is on track for, and the ranks it stands for (`Event::projection`):
/// "On track for Top 64 · about #33–#58 of 300"; the final inside the top 2, "outside the top 512" past it.
#[must_use]
pub fn projection_label(tr: Translate<'_>, projection: Projection) -> String {
    let top = match cut(projection) {
        Cut::Final => tr("On track for the final"),
        Cut::Top(n) => fill(&tr("On track for Top {n}"), &[("n", &n.to_string())]),
        Cut::Outside(n) => fill(&tr("On track to finish outside the top {n}"), &[("n", &n.to_string())]),
    };
    format!("{top} · {}", ranks_label(tr, projection))
}

/// The top a simulated record finishes in (the rank simulator): "Top 8", "The final", "Outside the top 512".
#[must_use]
pub fn simulated_top(tr: Translate<'_>, projection: Projection) -> String {
    match cut(projection) {
        Cut::Final => tr("The final"),
        Cut::Top(n) => fill(&tr("Top {n}"), &[("n", &n.to_string())]),
        Cut::Outside(n) => fill(&tr("Outside the top {n}"), &[("n", &n.to_string())]),
    }
}

/// The ranks a record stands for: "about #3–#10 of 32", or "about #1 of 8" when it is one.
#[must_use]
pub fn ranks_label(tr: Translate<'_>, projection: Projection) -> String {
    let players = projection.players.to_string();
    if projection.from == projection.to {
        fill(
            &tr("about #{place} of {players}"),
            &[("place", &projection.from.to_string()), ("players", &players)],
        )
    } else {
        fill(
            &tr("about #{from}–#{to} of {players}"),
            &[
                ("from", &projection.from.to_string()),
                ("to", &projection.to.to_string()),
                ("players", &players),
            ],
        )
    }
}

/// A card colour's name; colours are stored by their English name, which is also the key.
#[must_use]
pub fn color_label(tr: Translate<'_>, color: &str) -> String {
    tr(color)
}
