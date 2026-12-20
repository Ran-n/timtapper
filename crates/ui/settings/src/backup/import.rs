/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:50.866195
+ Revised: 	2026/12/20 12:27:08.149898
*/

//! The Import backup button: Android's own document picker there (Dioxus' mobile build answers a file input with
//! no file), a file input everywhere else. Either hands the picked file's bytes on, or says why it couldn't.

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_backup::MAX_BYTES;
use timtapper_i18n::fill;
use timtapper_ui_shared::{
    Action, Appearance, IconView, InFlight, Notifier, icons, js_string, use_appearance, use_notifier,
};

use super::pick::{self, Picked};

/// The id of the file input, so a pick can clear it: picking the same file again after a cancel must fire a change.
const FILE_INPUT: &str = "backup-file";

/// Picks a backup file and hands its bytes on.
#[component]
pub fn ImportButton(on_bytes: Action<Vec<u8>>) -> Element {
    if cfg!(target_os = "android") {
        rsx! { AndroidImport { on_bytes } }
    } else {
        rsx! { FileImport { on_bytes } }
    }
}

/// Whether Android's document picker is open or its file being read. It is app-wide, not the screen's: a pick outlives
/// Settings, and a second one started after coming back would take the first one's answer.
static PICKING: GlobalSignal<bool> = GlobalSignal::new(|| false);

/// The import button on Android, opening the platform's document picker.
#[component]
fn AndroidImport(on_bytes: Action<Vec<u8>>) -> Element {
    let appearance = use_appearance();
    let notifier = use_notifier();
    let busy = InFlight::new(PICKING.signal());
    let tr = |s: &str| appearance.tr(s);
    let import = move |_| {
        let on_bytes = on_bytes.clone();
        // one picker at a time: a tap while it is open does nothing
        let Some(claim) = busy.claim() else {
            return;
        };
        // spawn_forever, not spawn: the document picker is still open when Settings is left, and the pick is kept for the
        // restore question the shell shows (an Action, which outlives the screen; a Callback would not)
        spawn_forever(async move {
            let _claim = claim;
            handle_pick(on_bytes, notifier, appearance).await;
        });
    };
    rsx! {
        button { class: "outlined-button", "data-testid": "import", onclick: import,
            IconView { icon: icons::DOWNLOAD, size: 18.0 }
            {tr("Import backup")}
        }
    }
}

/// Opens Android's document picker and hands the picked file's bytes on, or tells why there are none.
async fn handle_pick(on_bytes: Action<Vec<u8>>, notifier: Notifier, appearance: Appearance) {
    match pick::pick_backup().await {
        Ok(Some(Picked::Bytes(bytes))) if !bytes.is_empty() => on_bytes.run(bytes),
        Ok(Some(Picked::Bytes(_))) => unreadable(notifier, appearance, "empty"),
        Ok(Some(Picked::TooLarge)) => too_large(notifier, appearance),
        Ok(None) => {} // the picker was closed
        Err(why) => picker_failed(notifier, appearance, &why),
    }
}

/// The import button elsewhere: a file input, labelled as a button. The input is visually hidden rather than hidden,
/// so the keyboard reaches it; the label takes its focus ring (`.outlined-button.import-file:focus-within`).
#[component]
fn FileImport(on_bytes: Action<Vec<u8>>) -> Element {
    let appearance = use_appearance();
    let notifier = use_notifier();
    let tr = |s: &str| appearance.tr(s);
    let import = move |e: FormEvent| {
        let on_bytes = on_bytes.clone();
        async move {
            let Some(file) = e.files().into_iter().next() else {
                return; // the picker was closed
            };
            // the size is known before the file is read: a file too large for a backup is refused without being read
            if file.size() > u64::try_from(MAX_BYTES).unwrap_or(u64::MAX) {
                clear_file_input();
                return too_large(notifier, appearance);
            }
            let read = file.read_bytes().await;
            clear_file_input();
            match read {
                Ok(bytes) if !bytes.is_empty() => on_bytes.run(bytes.to_vec()),
                Ok(_) => unreadable(notifier, appearance, "empty"),
                Err(err) => unreadable(notifier, appearance, &err.to_string()),
            }
        }
    };
    rsx! {
        label { class: "outlined-button import-file", "data-testid": "import",
            IconView { icon: icons::DOWNLOAD, size: 18.0 }
            {tr("Import backup")}
            input {
                id: FILE_INPUT,
                class: "visually-hidden",
                r#type: "file",
                accept: ".json,application/json",
                onchange: import,
            }
        }
    }
}

/// Empties the file input once its file is read, so the same file can be picked again.
fn clear_file_input() {
    // the script runs on its own: a missing input is the only way it can fail, and then there is nothing to clear
    document::eval(&clear_file_input_script());
}

/// The script [`clear_file_input`] runs; the input's id is a JavaScript literal.
#[must_use]
fn clear_file_input_script() -> String {
    format!("document.getElementById({}).value = '';", js_string(FILE_INPUT))
}

/// Says a picked file couldn't be read (`why` is the reason, logged).
fn unreadable(notifier: Notifier, appearance: Appearance, why: &str) {
    tracing::warn!(error = %why, "picked file unreadable");
    notifier.error(appearance.tr("Could not read that file"));
}

/// Says a picked file is larger than a backup can be, so it was not read.
fn too_large(notifier: Notifier, appearance: Appearance) {
    tracing::warn!(limit = MAX_BYTES, "picked backup over the size limit");
    notifier.error(too_large_text(|s| appearance.tr(s)));
}

/// The notice for a file over the backup size limit, in the language `tr` gives.
fn too_large_text(tr: impl Fn(&str) -> String) -> String {
    let megabytes = (MAX_BYTES >> 20).to_string();
    fill(
        &tr("That file is larger than {megabytes} MB, so it is not read"),
        &[("megabytes", &megabytes)],
    )
}

/// Says Android's document picker didn't open or hand the file back (`why` is the reason, logged).
fn picker_failed(notifier: Notifier, appearance: Appearance, why: &str) {
    tracing::warn!(error = %why, "backup picker failed");
    notifier.error(picker_message(|s| appearance.tr(s), why));
}

/// The notice for a failed Android pick: the picker's own wording, with the reason filled in.
fn picker_message(tr: impl Fn(&str) -> String, why: &str) -> String {
    fill(&tr("Could not open the file picker ({error})"), &[("error", why)])
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use timtapper_ui_shared::{
        Action,
        test_support::{Harness, Setup, render},
    };

    use super::{ImportButton, clear_file_input_script, picker_message, too_large_text};
    use timtapper_backup::MAX_BYTES;
    use timtapper_i18n::Lang;

    #[test]
    fn the_file_input_is_cleared_by_its_quoted_id() {
        assert_eq!(
            clear_file_input_script(),
            "document.getElementById(\"backup\\u002dfile\").value = '';"
        );
    }

    #[test]
    fn a_file_over_the_backup_limit_names_the_limit_in_each_language() {
        let english = too_large_text(|s| Lang::En.translate(s));
        assert_eq!(english, "That file is larger than 50 MB, so it is not read");
        assert_eq!(MAX_BYTES, 50 << 20);
        let spanish = too_large_text(|s| Lang::Es.translate(s));
        assert!(spanish.contains("50 MB") && !spanish.contains('{'), "{spanish}");
        assert_ne!(spanish, english);
    }

    #[component]
    fn Page() -> Element {
        rsx! { Harness { setup: Setup::new(), ImportButton { on_bytes: Action::new(|_| {}) } } }
    }

    #[test]
    fn the_file_input_is_reachable_by_keyboard_and_named() {
        let page = render(|| rsx! { Page {} });
        assert!(page.contains("id=\"backup-file\""), "{page}");
        assert!(page.contains("class=\"visually-hidden\""), "{page}");
        assert!(!page.contains(" hidden=\""), "the input must stay focusable: {page}");
    }

    #[test]
    fn a_failed_pick_names_the_picker_and_the_reason_in_each_language() {
        assert_eq!(
            picker_message(|s| Lang::En.translate(s), "no access"),
            "Could not open the file picker (no access)"
        );
        assert_eq!(
            picker_message(|s| Lang::Es.translate(s), "sin acceso"),
            "No se pudo abrir el selector de archivos (sin acceso)"
        );
    }
}
