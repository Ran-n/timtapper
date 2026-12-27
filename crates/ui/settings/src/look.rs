/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.554586
+ Revised: 	2026/12/27 14:04:02.560283
*/

//! Settings' Appearance section (the Python app's (1.5.0) `ui/settings_view.py`): the language, the theme (a preview of
//! each, drawn in its own colours) and the mode. A choice applies at once and is remembered.

use dioxus::prelude::*;
use timtapper_i18n::{Lang, to_translate};
use timtapper_ui_shared::{
    AppTheme, Caption, Dropdown, Flag, IconView, Mode, RadioSegment, Scheme, Section, icons, move_choice, next_group,
    segment_id, themes, use_appearance, use_appearance_actions,
};

/// The language, theme and mode pickers.
#[component]
pub fn Look() -> Element {
    let appearance = use_appearance();
    let actions = use_appearance_actions();
    let lang = (appearance.lang)();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        Section { title: tr("Appearance") }
        Dropdown { label: tr("Language"), value: lang.code().to_owned(), testid: "language",
            options: Lang::ALL.iter().map(|option| (option.code().to_owned(), option.native_name().to_owned())).collect(),
            on_change: move |v: String| {
                if let Some(picked) = Lang::from_code(&v) {
                    actions.set_lang(picked);
                }
            },
            lead: |code: String| rsx! {
                if let Some(lang) = Lang::from_code(&code) {
                    Flag { lang }
                }
            },
            name: format!("{}: {}", tr("Language"), lang.native_name()),
            Flag { lang }
        }
        Caption { text: tr("Theme") }
        div { class: "swatches",
            for theme in themes() {
                Swatch { key: "{theme.key}", theme }
            }
        }
        ModeGroup {}
    }
}

/// The mode's radio group: named, one Tab stop on the checked mode, and the arrow keys choose (`radio.rs`).
#[component]
fn ModeGroup() -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let group = use_hook(next_group);
    rsx! {
        div { class: "segmented", role: "radiogroup", "aria-label": tr("Mode"), "data-testid": "mode",
            for (index, mode) in Mode::ALL.into_iter().enumerate() {
                ModeSegment { key: "{mode.key()}", mode, index, group }
            }
        }
    }
}

#[component]
fn ModeSegment(mode: Mode, index: usize, group: u32) -> Element {
    let appearance = use_appearance();
    let actions = use_appearance_actions();
    let selected = (appearance.mode)() == mode;
    let (label, icon) = match mode {
        Mode::System => (to_translate("System"), icons::BRIGHTNESS_AUTO),
        Mode::Light => (to_translate("Light"), icons::LIGHT_MODE),
        Mode::Dark => (to_translate("Dark"), icons::DARK_MODE),
    };
    rsx! {
        button {
            id: segment_id(group, index),
            class: if selected { "segment selected" } else { "segment" },
            role: "radio",
            "aria-checked": "{selected}",
            tabindex: if selected { "0" } else { "-1" },
            "data-testid": "mode-{mode.key()}",
            onclick: move |_| actions.set_mode(mode),
            onkeydown: move |e| {
                // the focus moves with the choice: the segment that is checked is the one the keys reach
                let at = RadioSegment {
                    group,
                    index,
                    len: Mode::ALL.len(),
                };
                move_choice(&e, at, |target| actions.set_mode(Mode::ALL[target]));
            },
            IconView { icon: if selected { icons::CHECK } else { icon }, size: 18.0 }
            {appearance.tr(label)}
        }
    }
}

/// A theme's preview in its own colours, in the brightness on screen (the stylesheet picks the light or dark set of
/// variables this sets, following the mode and, for System, the platform).
#[component]
fn Swatch(theme: &'static AppTheme) -> Element {
    let appearance = use_appearance();
    let actions = use_appearance_actions();
    let selected = (appearance.theme)().key == theme.key;
    let vars = format!("{} {}", swatch_vars(&theme.light, "l"), swatch_vars(&theme.dark, "d"));
    let name = appearance.with_tr(|tr| theme.label(tr));
    rsx! {
        button {
            class: if selected { "swatch selected" } else { "swatch" },
            style: "{vars}",
            "aria-pressed": "{selected}",
            "data-testid": "theme-{theme.key}",
            onclick: move |_| actions.set_theme(theme),
            span { class: "swatch-head",
                span { class: "swatch-name", "{name}" }
                if selected {
                    IconView { icon: icons::CHECK_CIRCLE, size: 18.0, color: "var(--s-primary)" }
                }
            }
            span { class: "swatch-dots",
                for accent in ["primary", "secondary", "tertiary", "success", "error"] {
                    span { class: "swatch-dot", background: "var(--s-{accent})" }
                }
            }
        }
    }
}

/// `scheme`'s preview colours as CSS variables named `--<prefix>-<colour>`.
fn swatch_vars(scheme: &Scheme, prefix: &str) -> String {
    [
        ("bg", scheme.bg),
        ("fg", scheme.fg),
        ("outline", scheme.outline),
        ("primary", scheme.primary),
        ("secondary", scheme.secondary),
        ("tertiary", scheme.tertiary),
        ("success", scheme.success),
        ("error", scheme.error),
    ]
    .iter()
    .map(|(name, value)| format!("--{prefix}-{name}: {value};"))
    .collect::<Vec<_>>()
    .join(" ")
}
