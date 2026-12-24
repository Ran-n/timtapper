/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:00:00.000000
+ Revised: 	2026/12/24 19:27:47.650000
*/

//! The simulator's answer for a record: the best and worst finish still possible, the likely finish, the target's
//! status with the record it takes, and the top cut's path. Text wraps; nothing is cut with an ellipsis.

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_standings::{Estimate, Race, Status, Target};
use timtapper_ui_shared::use_appearance;

use crate::outcome::Assessment;

/// The answer to show for `race`.
#[component]
pub fn Answer(assessment: Assessment, race: Race) -> Element {
    let appearance = use_appearance();
    let outlook = &assessment.outlook;
    let (best, worst) = (outlook.best(), outlook.worst());
    rsx! {
        div { class: "card sim-answer", "data-testid": "sim-answer",
            p { class: "sim-best", "data-testid": "sim-best",
                {appearance.with_tr(|t| fill(&t("Best still possible: #{n}"), &[("n", &best.to_string())]))}
            }
            p { class: "sim-worst", "data-testid": "sim-worst",
                {appearance.with_tr(|t| fill(&t("Worst still possible: #{n}"), &[("n", &worst.to_string())]))}
            }
            if let Some(likely) = &assessment.likely {
                p { class: "sim-likely", "data-testid": "sim-likely", {appearance.with_tr(|t| likely_line(t, likely))} }
            }
            if let Some(target) = assessment.target {
                TargetLine { target, race }
            }
            if let Some(path) = assessment.path {
                p { class: "sim-path", "data-testid": "sim-path",
                    {appearance.with_tr(|t| fill(
                        &t("Top cut: win {n} in a row from #{seed}"),
                        &[("n", &path.rounds.to_string()), ("seed", &path.seed.to_string())],
                    ))}
                }
            }
        }
    }
}

/// "Most likely: #33–#58, median #41 (300 simulated)".
fn likely_line(tr: timtapper_i18n::Translate<'_>, likely: &Estimate) -> String {
    let (from, to, median, trials) = (likely.band.from, likely.band.to, likely.median, likely.trials);
    fill(
        &tr("Most likely: #{from}–#{to}, median #{median} ({trials} simulated)"),
        &[
            ("from", &from.to_string()),
            ("to", &to.to_string()),
            ("median", &median.to_string()),
            ("trials", &trials.to_string()),
        ],
    )
}

/// The target's status, and the record it takes from here.
#[component]
fn TargetLine(target: Target, race: Race) -> Element {
    let appearance = use_appearance();
    let text = appearance.with_tr(|t| {
        let line = match target.status {
            Status::Guaranteed => t("Top {n} is guaranteed"),
            Status::Possible => t("Top {n} is still possible"),
            Status::OutOfReach => t("Top {n} is out of reach"),
        };
        fill(&line, &[("n", &target.rank.to_string())])
    });
    let left = race.rounds - race.played;
    let need = appearance.with_tr(|t| need_text(t, target, left));
    rsx! {
        p { class: "sim-target", "data-testid": "sim-target", {text} }
        if let Some(need) = need {
            p { class: "sim-need", "data-testid": "sim-need", {need} }
        }
    }
}

/// The record needed from here: "You need 3-1 from here", or the tiebreaker note when that record is only enough on
/// tiebreakers. `None` when the target is out of reach or sure whatever the rest of the event.
fn need_text(tr: timtapper_i18n::Translate<'_>, target: Target, left: usize) -> Option<String> {
    let fewest = target
        .fewest_wins_needed
        .filter(|_| target.status == Status::Possible)?;
    let record = format!("{}-{}", fewest, left - fewest);
    let on_tiebreakers = target.surely_wins_needed.is_none_or(|sure| sure > fewest);
    let text = if on_tiebreakers {
        fill(
            &tr("{record} from here makes it only on tiebreakers"),
            &[("record", &record)],
        )
    } else {
        fill(&tr("You need {record} from here"), &[("record", &record)])
    };
    Some(text)
}
