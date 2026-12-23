/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.058549
+ Revised: 	2026/12/23 00:09:30.461302
*/

//! The screens' sentences, built from the port's answers. Each is a pure function of its values and the translation,
//! so the wording is tested without a screen.

use timtapper_i18n::{Translate, fill};

use crate::port::{LiveUpdate, PairedWith, RunPhase, RunView};

/// The progress line of an import run, in the reader's language (empty before any run).
#[must_use]
pub fn progress_line(view: &RunView, tr: Translate<'_>) -> String {
    let (done, total, skipped) = (view.done.to_string(), view.total.to_string(), view.skipped.to_string());
    match view.phase {
        RunPhase::Idle => String::new(),
        RunPhase::Reading(page) => fill(
            &tr("Reading your event list… (page {page})"),
            &[("page", &page.to_string())],
        ),
        RunPhase::Running => match &view.current {
            Some(title) => fill(
                &tr("{done} of {total} · importing {title}"),
                &[("done", &done), ("total", &total), ("title", title)],
            ),
            None => fill(&tr("{done} of {total}"), &[("done", &done), ("total", &total)]),
        },
        RunPhase::Finished => fill(
            &tr("{done} of {total} imported · {skipped} skipped"),
            &[("done", &done), ("total", &total), ("skipped", &skipped)],
        ),
        RunPhase::Cancelled => fill(
            &tr("Import cancelled at {done} of {total}. Resume to continue."),
            &[("done", &done), ("total", &total)],
        ),
        RunPhase::Stopped(reason) => reason.label(tr),
    }
}

/// The sentence for one live update, in the reader's language.
#[must_use]
pub fn live_text(update: &LiveUpdate, tr: Translate<'_>) -> String {
    match update {
        LiveUpdate::Paired { round, table, opponent } => paired_text(*round, table.as_deref(), opponent, tr),
        LiveUpdate::Ended { place, players } => {
            let place = place.to_string();
            match players {
                Some(players) => {
                    let players = players.to_string();
                    fill(
                        &tr("The event has ended: you finished #{place} of {players}"),
                        &[("place", &place), ("players", &players)],
                    )
                }
                None => fill(&tr("The event has ended: you finished #{place}"), &[("place", &place)]),
            }
        }
    }
}

/// "Round N is paired: table T vs. `<name>`", or the table-less and bye/loss forms.
fn paired_text(round: u32, table: Option<&str>, opponent: &PairedWith, tr: Translate<'_>) -> String {
    let round = round.to_string();
    match (opponent, table) {
        (PairedWith::Player(name), Some(table)) => fill(
            &tr("Round {round} is paired: table {table} vs. {name}"),
            &[("round", &round), ("table", table), ("name", name)],
        ),
        (PairedWith::Player(name), None) => fill(
            &tr("Round {round} is paired: vs. {name}"),
            &[("round", &round), ("name", name)],
        ),
        (PairedWith::Bye, _) => fill(&tr("Round {round} is paired: a bye"), &[("round", &round)]),
        (PairedWith::Loss, _) => fill(&tr("Round {round} is paired: an automatic loss"), &[("round", &round)]),
        (PairedWith::Unknown, Some(table)) => fill(
            &tr("Round {round} is paired: table {table}"),
            &[("round", &round), ("table", table)],
        ),
        (PairedWith::Unknown, None) => fill(&tr("Round {round} is paired"), &[("round", &round)]),
    }
}
