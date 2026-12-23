/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.058549
+ Revised: 	2026/12/23 03:42:16.829618
*/

//! The screens' sentences, built from the port's answers. Each is a pure function of its values and the translation,
//! so the wording is tested without a screen.

use timtapper_i18n::{Translate, fill};

use crate::port::{LiveUpdate, PairedWith, RunPhase, RunView};

/// The progress line of an import run, in the reader's language (empty before any run). While the run is going or
/// finished, the events set aside to check are counted at its end (item 58).
#[must_use]
pub fn progress_line(view: &RunView, tr: Translate<'_>) -> String {
    let line = run_line(view, tr);
    match view.phase {
        RunPhase::Running | RunPhase::Finished => with_checking(line, view.checking, tr),
        _ => line,
    }
}

/// The line of the run's phase, without the events set aside.
fn run_line(view: &RunView, tr: Translate<'_>) -> String {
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

/// The line with "· N to check" at its end, when N events are set aside (nothing when N is 0).
fn with_checking(line: String, checking: usize, tr: Translate<'_>) -> String {
    if checking == 0 {
        return line;
    }
    let count = checking.to_string();
    let note = fill(&tr("{count} to check"), &[("count", &count)]);
    format!("{line} · {note}")
}
