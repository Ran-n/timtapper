/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:51.572336
+ Revised: 	2026/12/15 11:25:20.037692
*/

//! A result badge reads its letter in the language: W and L are V and D in Spanish and Galician.

use dioxus::prelude::*;
use timtapper_events::GameResult;
use timtapper_i18n::Lang;
use timtapper_ui_shared::{
    ResultBadge,
    test_support::{Harness, Setup, render_with},
};

fn badge_page(lang: Lang) -> Element {
    rsx! {
        Harness { setup: Setup::new().speaking(lang),
            ResultBadge { result: Some(GameResult::Win) }
            ResultBadge { result: Some(GameResult::Loss) }
        }
    }
}

#[test]
fn a_win_and_a_loss_read_in_english() {
    let html = render_with(badge_page, Lang::En);
    assert!(html.contains(">W</span>"), "{html}");
    assert!(html.contains(">L</span>"), "{html}");
}

#[test]
fn a_win_and_a_loss_read_in_spanish_and_galician() {
    for lang in [Lang::Es, Lang::Gl] {
        let html = render_with(badge_page, lang);
        assert!(html.contains(">V</span>"), "{lang:?}: {html}");
        assert!(html.contains(">D</span>"), "{lang:?}: {html}");
    }
}
