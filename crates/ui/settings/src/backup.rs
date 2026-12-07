/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.359408
+ Revised: 	2026/12/06 02:32:20.802098
*/

//! Settings' Backup section (`ui/settings_view.py`): export every event as a JSON backup through the share sheet
//! (or a save dialog), and restore one picked with the platform's file picker after a yes/no question.

mod pick;

use dioxus::prelude::*;
use timtapper_events::EventStore;
use timtapper_i18n::fill;
use timtapper_share_sheet::{Delivery, SharedFile, deliver};
use timtapper_storage::ImportError;
use timtapper_ui_shared::{
    Appearance, IconView, Notifier, Question, Section, Services, icons, store_error_sentence, use_appearance,
    use_confirmer, use_notifier, use_services,
};

/// The export and import buttons.
#[component]
pub fn Backup() -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let notifier = use_notifier();
    let confirmer = use_confirmer();
    let tr = |s: &str| appearance.tr(s);
    let export = {
        let services = services.clone();
        move |_| {
            let services = services.clone();
            spawn(async move { export_backup(&services, appearance, notifier).await });
        }
    };
    let ask = use_callback(move |bytes: Vec<u8>| {
        let services = services.clone();
        let tr = |s: &str| appearance.tr(s);
        confirmer.ask(Question {
            title: tr("Restore this backup?"),
            body: tr("All your current events will be replaced by the ones in the backup."),
            confirm: tr("Restore"),
            cancel: tr("Cancel"),
            on_yes: Callback::new(move |()| restore(&services, &bytes, appearance, notifier)),
        });
    });
    let unreadable = move |why: String| {
        tracing::warn!(error = %why, "picked file unreadable");
        notifier.error(appearance.tr("Could not read that file"));
    };
    let import = move |e: FormEvent| async move {
        let Some(file) = e.files().into_iter().next() else {
            return; // the picker was closed
        };
        match file.read_bytes().await {
            Ok(bytes) if !bytes.is_empty() => ask.call(bytes.to_vec()),
            Ok(_) => unreadable("empty".into()),
            Err(err) => unreadable(err.to_string()),
        }
    };
    rsx! {
        Section { title: tr("Backup") }
        p { class: "text", {tr("Your data only lives on this device. Export a backup now and then so you never lose it.")} }
        div { class: "buttons",
            button { class: "tonal-button", "data-testid": "export", onclick: export,
                IconView { icon: icons::UPLOAD_FILE, size: 18.0 }
                {tr("Export backup")}
            }
            if cfg!(target_os = "android") {
                // Dioxus' mobile build answers a file input with no file: Android's own picker instead
                button { class: "outlined-button", "data-testid": "import",
                    onclick: move |_| async move {
                        match pick::pick_backup().await {
                            Ok(Some(bytes)) if !bytes.is_empty() => ask.call(bytes),
                            Ok(Some(_)) => unreadable("empty".into()),
                            Ok(None) => {} // the picker was closed
                            Err(why) => unreadable(why),
                        }
                    },
                    IconView { icon: icons::DOWNLOAD, size: 18.0 }
                    {tr("Import backup")}
                }
            } else {
                label { class: "outlined-button", "data-testid": "import",
                    IconView { icon: icons::DOWNLOAD, size: 18.0 }
                    {tr("Import backup")}
                    input { r#type: "file", accept: ".json,application/json", hidden: true, onchange: import }
                }
            }
        }
    }
}

async fn export_backup(services: &Services, appearance: Appearance, notifier: Notifier) {
    let tr = |s: &str| appearance.tr(s);
    let created = services.store.events().map_err(|e| e.to_string()).and_then(|events| {
        timtapper_backup::export_backup(&events, &timtapper_clock::now_iso_utc()).map_err(|e| e.to_string())
    });
    let bytes = match created {
        Ok(bytes) => bytes,
        Err(err) => {
            tracing::error!(%err, "backup not created");
            notifier.error(fill(&tr("Could not create the file ({error})"), &[("error", &err)]));
            return;
        }
    };
    let name = format!("timtapper-backup-{}.json", timtapper_clock::today_local());
    let file = SharedFile {
        name: &name,
        mime: "application/json",
        bytes: &bytes,
    };
    match deliver(file).await {
        Ok(Delivery::Saved) => notifier.info(tr("Saved")),
        Ok(Delivery::Shared | Delivery::Cancelled) => {}
        Err(err) => notifier.error(fill(
            &tr("Could not share or save the file ({error})"),
            &[("error", &err.reason)],
        )),
    }
}

fn restore(services: &Services, bytes: &[u8], appearance: Appearance, notifier: Notifier) {
    let outcome = services.store.import_backup(bytes);
    if outcome.is_ok() {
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
