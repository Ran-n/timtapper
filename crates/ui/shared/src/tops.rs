/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:12:42.174595
+ Revised: 	2026/12/26 02:25:15.572987
*/

//! The tops a record can still reach, as the event screen and the Simulator tab show them: one row per top (1st, top 2,
//! 4, 8 …) with what is sure (guaranteed, out of reach: exact) or else its chance (an estimate) and the record it takes
//! from here. Under the rows, what the estimate rests on. The estimate is worked out after the rows are drawn, a few
//! trials at a time, so the screen never waits for it.

use dioxus::prelude::*;
use timtapper_events::{EventStore, Record};
use timtapper_i18n::{Translate, fill};
use timtapper_standings::{
    Ask, ENOUGH_MATCHES, Estimate, Outlook, Simulation, Status, Target, format_for, general_chance, tops,
};
use timtapper_stats::{History, percent};

use crate::{use_appearance, use_services};

/// Your matches over every event, read again when the database changes; `None` (and logged) when they can't be read,
/// which the answer then says.
#[must_use]
pub fn use_history() -> Memo<Option<History>> {
    let services = use_services();
    use_memo(move || match services.read(EventStore::events) {
        Ok(events) => Some(History::of(&events)),
        Err(error) => {
            tracing::error!(%error, "events unreadable: the win rate is unknown");
            None
        }
    })
}

/// A record in a field, with all the screen says about it.
#[derive(Debug, Clone, PartialEq)]
pub struct Reach {
    /// What the estimate simulates.
    pub ask: Ask,
    /// The exact best and worst finishes.
    pub outlook: Outlook,
    /// Your record over every match, which the chances were read from; `None` when your matches couldn't be read.
    pub overall: Option<Record>,
    /// Your record against the person of the round being played, when it counts, with their name.
    pub against: Option<(Record, String)>,
    /// The event's standings couldn't be read, so the field is simulated without them.
    pub standings_unread: bool,
}

/// The seed of the simulation: the same record always shows the same chances.
const SEED: u64 = 0x5EED_2026;

/// Gives the screen its turn between two steps.
const TURN: &str = "await new Promise(r => setTimeout(r, 0)); return true;";

/// The estimate of `ask`; `None` for a field too big for one, or a record no draw reaches.
async fn estimate_of(ask: &Ask) -> Option<Estimate> {
    let mut simulation = Simulation::new(ask, SEED)?;
    while simulation.step()? {
        if let Err(error) = document::eval(TURN).await {
            tracing::warn!(%error, "no turn for the screen between two steps of the estimate");
        }
    }
    simulation.finish()
}

/// The tops `reach`'s record can still finish in.
#[component]
pub fn Tops(reach: Reach) -> Element {
    let appearance = use_appearance();
    let ask = reach.ask.clone();
    let worked = use_resource(use_reactive!(|(ask,)| async move {
        let found = estimate_of(&ask).await;
        (ask, found)
    }));
    // an answer for the record before this one is no answer: its rows read "Possible" until the new one is in
    let answer = worked.read().as_ref().filter(|(asked, _)| *asked == reach.ask).cloned();
    let ready = answer.is_some();
    let estimate = answer.and_then(|(_, found)| found);
    let race = reach.ask.race;
    let cut = format_for(race.players).and_then(|format| format.cut);
    let ends = appearance.with_tr(|t| ends_line(t, &reach.outlook, race.players));
    let basis = appearance.with_tr(|t| {
        if ready && estimate.is_none() {
            no_estimate_lines(t)
        } else {
            basis_lines(t, &reach, estimate.as_ref())
        }
    });
    rsx! {
        div { class: "tops", "data-testid": "tops", "data-ready": "{ready}",
            p { class: "text", "data-testid": "tops-ends", "{ends}" }
            for top in tops(race.players) {
                TopRow {
                    key: "{top}",
                    target: timtapper_standings::reach(race, &reach.outlook, top),
                    left: race.rounds - race.played,
                    chance: estimate.as_ref().map(|found| found.chance(top)),
                    is_cut: cut == Some(top),
                }
            }
            for line in basis {
                p { class: "caption", "{line}" }
            }
        }
    }
}

/// One top: its name, how sure it is, and the record it takes.
#[component]
fn TopRow(target: Target, left: usize, chance: Option<f64>, is_cut: bool) -> Element {
    let appearance = use_appearance();
    let (class, status) = match target.status {
        Status::Guaranteed => ("top-row sure", appearance.tr("Guaranteed")),
        Status::Possible => ("top-row", appearance.with_tr(|t| chance_text(t, chance))),
        Status::OutOfReach => ("top-row lost", appearance.tr("Out of reach")),
    };
    let need = appearance.with_tr(|t| need_text(t, target, left));
    rsx! {
        div { class, "data-testid": "top-{target.rank}",
            div { class: "top-line",
                span { class: "heavy", {appearance.with_tr(|t| top_name(t, target.rank))} }
                if is_cut {
                    span { class: "state-tag", {appearance.tr("Top cut")} }
                }
                span { class: "top-status", "data-testid": "top-status", "{status}" }
            }
            if let Some(need) = need {
                span { class: "caption", "data-testid": "top-need", "{need}" }
            }
        }
    }
}

/// "1st place" or "Top 8".
fn top_name(tr: Translate<'_>, top: u32) -> String {
    if top == 1 {
        return tr("1st place");
    }
    fill(&tr("Top {n}"), &[("n", &top.to_string())])
}

/// A chance in whole percent; never 0 or 100, which would read as sure. "Possible" with no estimate (yet).
fn chance_text(tr: Translate<'_>, chance: Option<f64>) -> String {
    let Some(chance) = chance else {
        return tr("Possible");
    };
    if chance < 0.01 {
        return tr("under 1 %");
    }
    if chance > 0.99 {
        return tr("over 99 %");
    }
    fill(&tr("about {n} %"), &[("n", &format!("{:.0}", chance * 100.0))])
}

/// The record a possible top takes from here, `left` rounds from the end: the least that can be enough, and the one
/// that always is.
fn need_text(tr: Translate<'_>, target: Target, left: usize) -> Option<String> {
    if left == 0 || target.status != Status::Possible {
        return None;
    }
    let fewest = target.fewest_wins_needed?;
    let record = |wins: usize| format!("{wins}-{}", left - wins);
    Some(match target.surely_wins_needed {
        None => fill(
            &tr("{record} from here makes it only on tiebreakers"),
            &[("record", &record(fewest))],
        ),
        Some(sure) if sure == fewest => fill(&tr("You need {record} from here"), &[("record", &record(sure))]),
        Some(sure) => fill(
            &tr("{record} from here can be enough, {sure} always is"),
            &[("record", &record(fewest)), ("sure", &record(sure))],
        ),
    })
}

/// "You will finish between #4 and #41 of 128".
fn ends_line(tr: Translate<'_>, outlook: &Outlook, players: u32) -> String {
    let (best, worst) = (outlook.best().to_string(), outlook.worst().to_string());
    let players = players.to_string();
    if best == worst {
        return fill(
            &tr("You will finish #{place} of {players}"),
            &[("place", &best), ("players", &players)],
        );
    }
    fill(
        &tr("You will finish between #{best} and #{worst} of {players}"),
        &[("best", &best), ("worst", &worst), ("players", &players)],
    )
}

/// What is exact, and what it takes for granted: the bounds count every player in every round.
fn exact_line(tr: Translate<'_>) -> String {
    tr("Guaranteed and out of reach are exact as long as nobody drops. A percentage is an estimate.")
}

/// What a screen with no estimate says: nothing it would rest on, as there is none.
fn no_estimate_lines(tr: Translate<'_>) -> Vec<String> {
    vec![
        exact_line(tr),
        tr("The chances can't be worked out for this many players and rounds."),
    ]
}

/// What the answer rests on: what is exact, the likely finish, whose win rate it uses, and which field.
fn basis_lines(tr: Translate<'_>, reach: &Reach, estimate: Option<&Estimate>) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(estimate) = estimate {
        let band = estimate.band();
        lines.push(fill(
            &tr("Most likely: #{from}–#{to}, median #{median} ({trials} simulated)"),
            &[
                ("from", &band.from.to_string()),
                ("to", &band.to.to_string()),
                ("median", &estimate.median().to_string()),
                ("trials", &estimate.trials().to_string()),
            ],
        ));
    }
    lines.push(exact_line(tr));
    if reach.ask.race.played < reach.ask.race.rounds {
        lines.push(rate_line(tr, reach.overall));
        if let Some((record, name)) = &reach.against {
            lines.push(fill(
                &tr("This round also counts your {record} against {name}."),
                &[("record", &record.label()), ("name", name)],
            ));
        }
    }
    lines.push(match &reach.ask.table {
        Some(table) => fill(
            &tr("The rest of the field is as it stood after round {n}."),
            &[("n", &table.round.to_string())],
        ),
        None if reach.standings_unread => {
            tr("The standings couldn't be read, so the rest of the field is simulated from round 1.")
        }
        None => tr("With no standings table, the rest of the field is simulated from round 1."),
    });
    lines
}

/// The chance the estimate gives each of your rounds, and the matches behind it.
fn rate_line(tr: Translate<'_>, overall: Option<Record>) -> String {
    let Some(overall) = overall else {
        return tr("Your matches couldn't be read, so each of your rounds counts as a coin flip.");
    };
    let games = overall.games();
    if games == 0 {
        return tr("You have no matches yet, so each of your rounds counts as a coin flip.");
    }
    let line = if games < ENOUGH_MATCHES {
        tr(
            "Each of your rounds counts as {chance}: your {rate} win rate, moved towards 50 % because you have few matches ({count}).",
        )
    } else {
        tr("Each of your rounds counts as {chance}: your {rate} win rate over {count} matches, moved towards 50 %.")
    };
    fill(
        &line,
        &[
            ("chance", &percent(Some(general_chance(overall.wins, games)))),
            ("rate", &percent(overall.win_rate())),
            ("count", &games.to_string()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use timtapper_events::Record;
    use timtapper_standings::{Ask, Race, Status, Target, outlook};

    use super::{Reach, basis_lines, chance_text, need_text, no_estimate_lines, rate_line, top_name};

    fn english(text: &str) -> String {
        text.to_owned()
    }

    fn possible(fewest: usize, sure: Option<usize>) -> Target {
        Target {
            rank: 8,
            status: Status::Possible,
            fewest_wins_needed: Some(fewest),
            surely_wins_needed: sure,
        }
    }

    #[test]
    fn a_chance_never_reads_as_sure() {
        assert_eq!(chance_text(&english, Some(0.0)), "under 1 %");
        assert_eq!(chance_text(&english, Some(1.0)), "over 99 %");
        assert_eq!(chance_text(&english, Some(0.434)), "about 43 %");
        assert_eq!(chance_text(&english, None), "Possible");
    }

    #[test]
    fn the_record_needed_says_what_can_be_enough_and_what_always_is() {
        let need = |fewest, sure| need_text(&english, possible(fewest, sure), 4);
        assert_eq!(need(3, Some(3)).as_deref(), Some("You need 3-1 from here"));
        assert_eq!(
            need(2, Some(4)).as_deref(),
            Some("2-2 from here can be enough, 4-0 always is")
        );
        assert_eq!(
            need(4, None).as_deref(),
            Some("4-0 from here makes it only on tiebreakers")
        );
        assert_eq!(
            need_text(&english, possible(0, Some(0)), 0),
            None,
            "no round left to win"
        );
    }

    #[test]
    fn a_top_is_named_and_the_basis_says_when_there_is_little() {
        assert_eq!(top_name(&english, 1), "1st place");
        assert_eq!(top_name(&english, 8), "Top 8");
        let record = |wins, losses| Some(Record { wins, losses });
        assert!(rate_line(&english, record(0, 0)).contains("coin flip"));
        assert!(rate_line(&english, record(3, 1)).contains("few matches (4)"));
        let line = rate_line(&english, record(16, 4));
        assert!(
            line.contains("counts as 65%: your 80% win rate over 20 matches"),
            "{line}"
        );
        assert!(rate_line(&english, None).contains("couldn't be read"));
        assert_eq!(no_estimate_lines(&english).len(), 2, "no win rate with no estimate");
    }

    #[test]
    fn standings_that_could_not_be_read_are_said() {
        let race = Race {
            players: 32,
            rounds: 5,
            played: 1,
            wins: 1,
        };
        let lines = |standings_unread| {
            let reach = Reach {
                ask: Ask {
                    race,
                    table: None,
                    chances: vec![0.5],
                },
                outlook: outlook(race).expect("a record"),
                overall: None,
                against: None,
                standings_unread,
            };
            basis_lines(&english, &reach, None).join(" ")
        };
        assert!(lines(true).contains("standings couldn't be read"), "{}", lines(true));
        assert!(!lines(false).contains("standings couldn't be read"));
        assert!(lines(false).contains("Your matches couldn't be read"));
    }
}
