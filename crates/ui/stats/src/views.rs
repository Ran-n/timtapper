/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:14:58.575940
+ Revised: 	2026/12/25 18:00:03.208871
*/

//! The Stats tab's three views and the switch between them, which is remembered.

use dioxus::prelude::*;
use timtapper_i18n::to_translate;
use timtapper_prefs::STATS_VIEW;
use timtapper_ui_shared::{SettingsStore, remember_setting, use_appearance, use_services};

/// A view of the Stats tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// The record, the splits and the recent form.
    Overview,
    /// Your record against each leader.
    Matchups,
    /// Your record against each person.
    Opponents,
}

impl View {
    const ALL: [Self; 3] = [Self::Overview, Self::Matchups, Self::Opponents];

    /// The key it is kept under, and its test id's end.
    const fn key(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Matchups => "matchups",
            Self::Opponents => "opponents",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Overview => to_translate("Overview"),
            Self::Matchups => to_translate("Matchups"),
            Self::Opponents => to_translate("Opponents"),
        }
    }
}

/// The view the tab was left on; the overview for a first run or a value that no longer reads.
pub fn kept_view(settings: &dyn SettingsStore) -> View {
    let kept = settings.get(STATS_VIEW);
    let named = |view: &View| kept.as_deref() == Some(view.key());
    View::ALL.into_iter().find(named).unwrap_or(View::Overview)
}

/// The switch: one segment per view, the shown one marked.
#[component]
pub fn ViewSwitch(view: Signal<View>) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let mut view = view;
    let show = use_callback(move |next: View| {
        remember_setting(services.settings.as_ref(), STATS_VIEW, next.key());
        view.set(next);
    });
    rsx! {
        div { class: "segmented stats-views", role: "group", "aria-label": appearance.tr("Stats"), "data-testid": "stats-views",
            for each in View::ALL {
                button {
                    key: "{each.key()}",
                    class: if view() == each { "segment selected" } else { "segment" },
                    "aria-pressed": "{view() == each}",
                    "data-testid": "stats-view-{each.key()}",
                    onclick: move |_| show.call(each),
                    {
                        let label = each.label();
                        appearance.tr(label)
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use timtapper_ui_shared::test_support::Setup;

    use super::{STATS_VIEW, SettingsStore as _, View, kept_view};

    #[test]
    fn the_view_left_is_the_one_shown_again() {
        let settings = Setup::new().settings;
        assert_eq!(kept_view(settings.as_ref()), View::Overview, "a first run");
        for view in View::ALL {
            settings.set(STATS_VIEW, view.key()).expect("kept");
            assert_eq!(kept_view(settings.as_ref()), view);
        }
        settings.set(STATS_VIEW, "junk").expect("kept");
        assert_eq!(kept_view(settings.as_ref()), View::Overview);
    }
}
