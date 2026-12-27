/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:37:28.420959
+ Revised: 	2026/12/27 14:04:04.310004
*/

//! The app's own dropdown, drawn in its colours and fonts on every target (a native `select`'s list is the system's).
//! The field shows the chosen label; a tap or Enter opens a list under it (a bottom sheet under 600 px, see the CSS).
//! The keyboard and the screen-reader roles follow the WAI select-only combobox: the field keeps the focus, and
//! `aria-activedescendant` names the highlighted option. The keys' rules are in `keys.rs`.

mod keys;

use dioxus::prelude::*;

use keys::{KeyAction, KeyState, action_for, moved, type_ahead};

/// The dropdown's state, shared by its field and its list: the options, the chosen one, the highlight and whether the
/// list is open, and what a pick reports.
#[derive(Clone, PartialEq)]
struct Choices {
    options: Vec<(String, String)>,
    chosen: Option<usize>,
    on_change: EventHandler<String>,
    open: Signal<bool>,
    active: Signal<usize>,
}

impl Choices {
    /// The label of the chosen option, or none when the value is no option.
    fn shown(&self) -> String {
        self.chosen
            .and_then(|at| self.options.get(at))
            .map(|(_, text)| text.clone())
            .unwrap_or_default()
    }

    /// Opens the list with its highlight on the chosen option (a tap on the field).
    fn toggle(&self) {
        let mut open = self.open;
        let mut active = self.active;
        active.set(self.chosen.unwrap_or(0));
        open.toggle();
    }

    /// Picks the option at `at` and closes the list.
    fn pick(&self, at: usize) {
        let mut open = self.open;
        if let Some((value, _)) = self.options.get(at) {
            self.on_change.call(value.clone());
        }
        open.set(false);
    }

    /// Acts on a key: the keyboard rules of `keys.rs`, the default (scrolling, the focus moving) stopped where a key
    /// is used.
    fn on_key(&self, e: &Event<KeyboardData>) {
        let mut open = self.open;
        let mut active = self.active;
        let state = KeyState {
            alt: e.modifiers().alt(),
            shortcut: e.modifiers().ctrl() || e.modifiers().meta(),
            open: (self.open)(),
        };
        let action = action_for(&e.key(), state);
        if !matches!(action, KeyAction::Ignore | KeyAction::Leave) {
            e.prevent_default();
            // used here: an Escape that closes the list must not close the sheet around it too
            e.stop_propagation();
        }
        match action {
            KeyAction::Open => {
                active.set(self.chosen.unwrap_or(0));
                open.set(true);
            }
            KeyAction::Close | KeyAction::Leave => open.set(false),
            KeyAction::Pick => self.pick((self.active)()),
            KeyAction::Move(step) => active.set(moved((self.active)(), self.options.len(), step)),
            KeyAction::Type(typed) => self.type_to(typed),
            KeyAction::Ignore => {}
        }
    }

    /// Jumps to the next option that starts with `typed`; a closed dropdown picks it at once, as a native select does.
    fn type_to(&self, typed: char) {
        let labels: Vec<&str> = self.options.iter().map(|(_, text)| text.as_str()).collect();
        let Some(at) = type_ahead(&labels, (self.active)(), typed) else {
            return;
        };
        let mut active = self.active;
        active.set(at);
        if !(self.open)() {
            self.pick(at);
        }
    }
}

/// The dropdown: its field, and the list while it is open. Its inputs are the field's label, the value chosen now and
/// the options as (value, label) pairs; `on_change` runs with the value picked. `class` adds classes to the field
/// (`grow` and the like), `resting` is the text shown in place of the chosen option's (a filter's name while it
/// filters nothing), `children` is shown after the label (a tag, a flag),
/// `lead` draws what goes before each option's text in the list, given its value (a flag), and `name` is what a screen
/// reader calls the field, where the label alone isn't enough.
#[component]
pub fn Dropdown(
    label: String,
    value: String,
    options: Vec<(String, String)>,
    on_change: EventHandler<String>,
    testid: String,
    #[props(default)] class: String,
    resting: Option<String>,
    lead: Option<Callback<String, Element>>,
    name: Option<String>,
    #[props(default)] children: Element,
) -> Element {
    let open = use_signal(|| false);
    let active = use_signal(|| 0_usize);
    let chosen = options.iter().position(|(v, _)| *v == value);
    let choices = Choices {
        options,
        chosen,
        on_change,
        open,
        active,
    };
    let key_choices = choices.clone();
    let tap_choices = choices.clone();
    let highlight = format!("{testid}-option-{}", active());
    let name = name.unwrap_or_else(|| label.clone());
    let shown = resting.unwrap_or_else(|| choices.shown());
    rsx! {
        div { class: "field dense dropdown {class}", role: "combobox", tabindex: "0",
            "aria-haspopup": "listbox", "aria-expanded": "{open()}", "aria-controls": "{testid}-list",
            "aria-label": "{name}", "data-testid": "{testid}",
            "aria-activedescendant": if open() { Some(highlight) },
            onclick: move |_| tap_choices.toggle(),
            onkeydown: move |e| key_choices.on_key(&e),
            span { class: "field-label", "{label}" }
            {children}
            span { class: "dropdown-value", "{shown}" }
            span { class: "field-chevron", "aria-hidden": "true" }
            OptionList { choices, label: label.clone(), testid: testid.clone(), lead }
        }
    }
}

/// Closes a dropdown's list without a change.
fn close(mut open: Signal<bool>) {
    open.set(false);
}

/// The list: its options are always in the page (hidden while closed, so the list names what it offers), and while it
/// is open a scrim closes it on a tap outside or a scroll. A tap on an option picks it.
#[component]
fn OptionList(choices: Choices, label: String, testid: String, lead: Option<Callback<String, Element>>) -> Element {
    let highlighted = (choices.active)();
    let open = (choices.open)();
    rsx! {
        if open {
            div { class: "dropdown-scrim", onclick: move |e| { e.stop_propagation(); close(choices.open) },
                onwheel: move |_| close(choices.open), ontouchmove: move |_| close(choices.open) }
        }
        ul { class: "dropdown-list", role: "listbox", id: "{testid}-list", "aria-label": "{label}", hidden: !open,
            for (at, (value, text)) in choices.options.iter().enumerate() {
                li { key: "{at}", class: "dropdown-option", role: "option", id: "{testid}-option-{at}",
                    "data-testid": "{testid}-option-{value}",
                    "aria-selected": "{Some(at) == choices.chosen}", "data-highlight": "{at == highlighted}",
                    onclick: {
                        let choices = choices.clone();
                        move |e| {
                            e.stop_propagation();
                            choices.pick(at);
                        }
                    },
                    {lead.map(|lead| lead.call(value.clone()))}
                    "{text}"
                }
            }
        }
    }
}
