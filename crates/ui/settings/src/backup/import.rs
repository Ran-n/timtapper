/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:50.866195
+ Revised: 	2026/12/15 11:25:20.112870
*/

//! The Import backup button: Android's own document picker there (Dioxus' mobile build answers a file input with
//! no file), a file input everywhere else. Either hands the picked file's bytes on, or says why it couldn't.

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_ui_shared::{Appearance, IconView, Notifier, icons, use_appearance, use_notifier};

use super::pick;

/// The id of the file input, so a pick can clear it: picking the same file again after a cancel must fire a change.
const FILE_INPUT: &str = "backup-file";

/// Picks a backup file and hands its bytes on.
#[component]
pub fn ImportButton(on_bytes: Callback<Vec<u8>>) -> Element {
    if cfg!(target_os = "android") {
        rsx! { AndroidImport { on_bytes } }
    } else {
        rsx! { FileImport { on_bytes } }
    }
}

/// The import button on Android, opening the platform's document picker.
#[component]
fn AndroidImport(on_bytes: Callback<Vec<u8>>) -> Element {
    let appearance = use_appearance();
    let notifier = use_notifier();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        button { class: "outlined-button", "data-testid": "import",
            onclick: move |_| async move {
                match pick::pick_backup().await {
                    Ok(Some(bytes)) if !bytes.is_empty() => on_bytes.call(bytes),
                    Ok(Some(_)) => unreadable(notifier, appearance, "empty"),
                    Ok(None) => {} // the picker was closed
                    Err(why) => picker_failed(notifier, appearance, &why),
                }
            },
            IconView { icon: icons::DOWNLOAD, size: 18.0 }
            {tr("Import backup")}
        }
    }
}

/// The import button elsewhere: a file input, labelled as a button. The input is visually hidden rather than hidden,
/// so the keyboard reaches it; the label takes its focus ring (`.outlined-button:focus-within`).
#[component]
fn FileImport(on_bytes: Callback<Vec<u8>>) -> Element {
    let appearance = use_appearance();
    let notifier = use_notifier();
    let tr = |s: &str| appearance.tr(s);
    let import = move |e: FormEvent| async move {
        let Some(file) = e.files().into_iter().next() else {
            return; // the picker was closed
        };
        let read = file.read_bytes().await;
        clear_file_input();
        match read {
            Ok(bytes) if !bytes.is_empty() => on_bytes.call(bytes.to_vec()),
            Ok(_) => unreadable(notifier, appearance, "empty"),
            Err(err) => unreadable(notifier, appearance, &err.to_string()),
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
    document::eval(&format!("document.getElementById('{FILE_INPUT}').value = '';"));
}

/// Says a picked file couldn't be read (`why` is the reason, logged).
fn unreadable(notifier: Notifier, appearance: Appearance, why: &str) {
    tracing::warn!(error = %why, "picked file unreadable");
    notifier.error(appearance.tr("Could not read that file"));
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
    use timtapper_ui_shared::test_support::{Harness, Setup, render};

    use super::{ImportButton, picker_message};
    use timtapper_i18n::Lang;

    #[component]
    fn Page() -> Element {
        rsx! { Harness { setup: Setup::new(), ImportButton { on_bytes: |_| {} } } }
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
