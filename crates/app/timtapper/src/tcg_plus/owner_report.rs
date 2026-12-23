/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 16:42:26.210398
+ Revised: 	2026/12/23 07:25:12.553730
*/

//! What the owner tells the rest of the app: the account cached for offline use, the leader check the importer makes,
//! and the importer's progress as the run view the screens read.

use timtapper_catalog::LeaderStore;
use timtapper_storage::SharedStore;
use timtapper_tcg_importer::{Progress, RunState};
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_tcg_plus::{Account, RunPhase, RunView};

use super::link::Link;

/// Keeps the account for showing offline (a failure is logged, the account shows as it was).
pub(super) fn cache_account(settings: &dyn SettingsStore, account: &Account) {
    let name = account.name.clone().unwrap_or_default();
    let member = account.member.clone().unwrap_or_default();
    for (key, value) in [
        (timtapper_prefs::TCG_PLUS_NAME, name),
        (timtapper_prefs::TCG_PLUS_MEMBER, member),
    ] {
        if let Err(why) = settings.set(key, &value) {
            tracing::error!(%why, key, "TCG+ account not cached");
        }
    }
}

/// Whether a card code is a leader in the catalogue (a store that can't be read says no, and logs it).
pub(super) fn known_leader(store: SharedStore) -> impl Fn(&str) -> bool + 'static {
    move |code: &str| {
        store
            .leaders()
            .inspect_err(|error| tracing::error!(%error, "the leader catalogue couldn't be read"))
            .is_ok_and(|leaders| leaders.iter().any(|leader| leader.code == code))
    }
}

/// The importer's progress, as the run view the screens read (titles from the listing when it is known).
pub(super) fn report(link: Link) -> impl Fn(&Progress) + 'static {
    move |progress: &Progress| {
        let titles = link.titles.borrow();
        let view = RunView {
            phase: phase_of(progress.state),
            total: progress.total,
            done: progress.done,
            skipped: progress.skipped,
            current: progress.current.and_then(|id| titles.get(&id).cloned()),
            checking: progress.checking,
        };
        link.reporter.progress(view);
    }
}

fn phase_of(state: RunState) -> RunPhase {
    match state {
        RunState::Idle => RunPhase::Idle,
        RunState::Running => RunPhase::Running,
        RunState::Stopped(reason) => RunPhase::Stopped(reason),
        RunState::Cancelled => RunPhase::Cancelled,
        RunState::Finished => RunPhase::Finished,
    }
}
