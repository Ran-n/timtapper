/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.974327
+ Revised: 	2026/12/19 23:22:43.482053
*/

//! The frame around the tabs (the Python app's (1.5.0) `ui/app.py`'s `build_view` and `navbar`): the top bar with the
//! screen's title (the Events tab carries the logo), the screen, and the navigation bar. Showing a tab remembers it for
//! the next start.

use dioxus::prelude::*;
use timtapper_i18n::to_translate;
use timtapper_prefs::TAB;
use timtapper_ui_shared::{
    IconView, Logo, StaleBanner, UpdateBanner, icons, remember_setting, use_appearance, use_draft, use_notifier,
    use_services,
};

use crate::back::{BackFrom, BackHandler};
use crate::driver::DriverState;
use crate::routes::{Route, Tab};
use crate::scroll::ScrollPlace;
use timtapper_ui_tcg_plus::TcgPlusEntry;

/// The top bar, the tab's screen and the navigation bar.
#[component]
pub fn TabShell() -> Element {
    let route = use_route::<Route>();
    let appearance = use_appearance();
    let services = use_services();
    let draft = use_draft();
    let notifier = use_notifier();
    let tab = Tab::of(&route).unwrap_or(Tab::Events);
    use_effect(use_reactive!(|tab| {
        remember_setting(services.settings.as_ref(), TAB, tab.key());
        // a tab is never the draft's screen: a new event left untouched was never wanted
        draft.drop_if_untouched(&services, notifier, &appearance);
    }));
    let title = appearance.tr(match tab {
        Tab::Events => to_translate("Events"),
        Tab::Stats => to_translate("Stats"),
        Tab::Simulator => to_translate("Simulator"),
        Tab::Settings => to_translate("Settings"),
    });
    let open_tcg_plus = Callback::new(|()| {
        navigator().push(Route::TcgPlus {});
    });
    rsx! {
        // the update banner and the title stay on top as the screen scrolls
        div { class: "top-area",
            UpdateBanner {}
            StaleBanner {}
            header { class: "top-bar",
                if tab == Tab::Events {
                    Logo { size: 32.0 }
                }
                h1 { "{title}" }
                if tab == Tab::Events {
                    TcgPlusEntry { on_open: open_tcg_plus }
                }
            }
        }
        main { class: "screen", Outlet::<Route> {} }
        NavBar { current: tab }
        BackHandler { from: BackFrom::Tab }
        ScrollPlace {}
        DriverState {}
    }
}

#[component]
fn NavBar(current: Tab) -> Element {
    let appearance = use_appearance();
    rsx! {
        nav { class: "nav-bar", "data-testid": "nav",
            for tab in Tab::ALL {
                {
                    let (label, icon, selected_icon) = match tab {
                        Tab::Events => (to_translate("Events"), icons::STYLE_OUTLINED, icons::STYLE),
                        Tab::Stats => (to_translate("Stats"), icons::INSIGHTS_OUTLINED, icons::INSIGHTS),
                        Tab::Simulator => {
                            (to_translate("Simulator"), icons::LEADERBOARD_OUTLINED, icons::LEADERBOARD)
                        }
                        Tab::Settings => (to_translate("Settings"), icons::SETTINGS_OUTLINED, icons::SETTINGS),
                    };
                    let selected = tab == current;
                    rsx! {
                        button {
                            key: "{tab.key()}",
                            class: if selected { "nav-item selected" } else { "nav-item" },
                            "aria-current": if selected { "page" } else { "false" },
                            "data-testid": "nav-{tab.key()}",
                            onclick: move |_| {
                                if !selected {
                                    navigator().replace(tab.route());
                                }
                            },
                            span { class: "nav-indicator",
                                IconView { icon: if selected { selected_icon } else { icon }, size: 24.0 }
                            }
                            {appearance.tr(label)}
                        }
                    }
                }
            }
        }
    }
}
