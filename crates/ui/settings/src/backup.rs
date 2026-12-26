/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.359408
+ Revised: 	2026/12/26 02:25:15.382693
*/

//! Settings' Backup section (the Python app's (1.5.0) `ui/settings_view.py`): export every event as a JSON backup
//! through the share sheet (or a save dialog), and restore one picked with the platform's file picker after a yes/no
//! question.

mod import;
mod pick;

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_events::EventStore;
use timtapper_i18n::fill;
use timtapper_storage::ImportError;
use timtapper_ui_shared::{
    Action, Appearance, IconView, InFlight, Notifier, Question, Reporter, Section, Services, forget_all_rounds,
    hand_over, icons, read_error_sentence, store_error_sentence, use_appearance, use_confirmer, use_notifier,
    use_services,
};

use import::ImportButton;

/// The export and import buttons.
#[component]
pub fn Backup() -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let notifier = use_notifier();
    let confirmer = use_confirmer();
    let reporter = Reporter::here();
    let busy = InFlight::new(use_signal(|| false));
    let tr = |s: &str| appearance.tr(s);
    let export = {
        let services = services.clone();
        move |_| {
            let Some(claim) = busy.claim() else {
                return;
            };
            let services = services.clone();
            // spawn_forever, not spawn: the share sheet or save dialog is still to come when Settings is left
            spawn_forever(async move {
                let _claim = claim;
                export_backup(&services, reporter).await;
            });
        }
    };
    // an Action, not a callback: a pick can come after Settings is left, and a callback of this screen would be gone
    let ask = Action::new(move |bytes: Vec<u8>| {
        confirmer.ask(restore_question(&services, bytes, appearance, notifier));
    });
    rsx! {
        Section { title: tr("Backup") }
        p { class: "text", {tr("Your data only lives on this device. Export a backup now and then so you never lose it.")} }
        div { class: "buttons",
            button { class: "tonal-button", "data-testid": "export", onclick: export,
                IconView { icon: icons::UPLOAD_FILE, size: 18.0 }
                {tr("Export backup")}
            }
            ImportButton { on_bytes: ask }
        }
    }
}

/// The yes/no question before a restore replaces every event with the backup's.
fn restore_question(services: &Services, bytes: Vec<u8>, appearance: Appearance, notifier: Notifier) -> Question {
    let tr = |s: &str| appearance.tr(s);
    let services = services.clone();
    Question {
        title: tr("Restore this backup?"),
        body: tr("All your current events will be replaced by the ones in the backup."),
        confirm: tr("Restore"),
        cancel: tr("Cancel"),
        on_yes: Action::new(move |()| restore(&services, &bytes, appearance, notifier)),
    }
}

/// Exports every event as a backup file. Why one couldn't be made is told in the app's language.
async fn export_backup(services: &Services, reporter: Reporter) {
    let made = create_backup(services, reporter);
    let name = format!("timtapper-backup-{}.json", timtapper_clock::today_local());
    hand_over(reporter, &name, "application/json", made).await;
}

/// The backup file's bytes, or the translated sentence that says why they couldn't be made.
fn create_backup(services: &Services, reporter: Reporter) -> Result<Vec<u8>, String> {
    let events = services.store.events().map_err(|e| {
        tracing::error!(error = %e, "backup not created: the events are unreadable");
        reporter.with_tr(|tr| read_error_sentence(&e, tr))
    })?;
    let standings = services.store.all_standings().map_err(|e| {
        tracing::error!(error = %e, "backup not created: the standings are unreadable");
        reporter.with_tr(|tr| read_error_sentence(&e, tr))
    })?;
    timtapper_backup::export_backup(&events, &standings, &timtapper_clock::now_iso_utc()).map_err(|e| {
        tracing::error!(error = %e, "backup not created: the file could not be written");
        reporter.filled(
            "Could not create the file ({error})",
            &[("error", &reporter.translate("the backup couldn't be written"))],
        )
    })
}

fn restore(services: &Services, bytes: &[u8], appearance: Appearance, notifier: Notifier) {
    let outcome = services.store.import_backup(bytes);
    if outcome.is_ok() {
        forget_all_rounds(services.settings.as_ref());
        services.changed();
    }
    match outcome {
        Ok(n) => notifier.info(fill(&appearance.tr("Events restored: {n}"), &[("n", &n.to_string())])),
        Err(ImportError::Invalid(why)) => {
            tracing::warn!(%why, "backup refused");
            let reason = appearance.with_tr(|tr| why.translated(tr));
            notifier.error(fill(
                &appearance.tr("Not a valid backup: {error}"),
                &[("error", &reason)],
            ));
        }
        Err(ImportError::Store(err)) => {
            tracing::error!(error = %err, "backup not restored");
            notifier.error(appearance.with_tr(|tr| store_error_sentence(&err, tr)));
        }
    }
}
