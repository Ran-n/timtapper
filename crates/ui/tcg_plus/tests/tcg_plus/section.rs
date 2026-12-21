/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:21.686971
+ Revised: 	2026/12/21 16:10:36.302286
*/

//! The Settings section, in each state the port can give it (signed out, expired, signed in, offline with the cached
//! account). Sign-in's click paths need a real window and a click, so they are checked by the rendered suite.

use timtapper_ui_shared::test_support::Setup;
use timtapper_ui_tcg_plus::Account;

use crate::fake::{Scene, Show, page};

fn section(scene: Scene) -> String {
    page(scene, Show::Section, Setup::new())
}

#[test]
fn signed_out_offers_the_sign_in_and_says_it_is_read_only() {
    let html = section(Scene {
        signed_in: false,
        account: None,
        ..Scene::default()
    });
    assert!(html.contains("Sign in to Bandai TCG+"), "{html}");
    assert!(html.contains("only reads from it"), "{html}");
    assert!(html.contains("stays on this device"), "{html}");
    assert!(!html.contains("Sign out"), "{html}");
}

#[test]
fn an_expired_sign_in_says_so_and_offers_the_sign_in_again() {
    let html = section(Scene {
        signed_in: false,
        expired: true,
        account: None,
        ..Scene::default()
    });
    assert!(html.contains("has expired"), "{html}");
    assert!(html.contains("Sign in to Bandai TCG+"), "{html}");
}

#[test]
fn signed_in_shows_the_name_and_member_number_and_offers_sign_out() {
    let html = section(Scene::default());
    assert!(html.contains("Signed in as Ana Ejemplo"), "{html}");
    assert!(html.contains("Member number 000123"), "{html}");
    assert!(html.contains("Sign out"), "{html}");
    assert!(!html.contains("Sign in to Bandai TCG+"), "{html}");
}

#[test]
fn offline_the_cached_account_is_shown() {
    let html = section(Scene {
        account: Some(Account {
            name: Some("Ana Ejemplo".to_owned()),
            member: None,
        }),
        ..Scene::default()
    });
    assert!(html.contains("Signed in as Ana Ejemplo"), "{html}");
    assert!(!html.contains("Member number"), "{html}");
}

#[test]
fn signed_in_without_a_cached_name_says_so_plainly() {
    let html = section(Scene {
        account: None,
        ..Scene::default()
    });
    assert!(html.contains("Signed in to Bandai TCG+"), "{html}");
}

#[test]
fn the_section_speaks_the_chosen_language() {
    let html = page(
        Scene::default(),
        Show::Section,
        Setup::new().speaking(timtapper_i18n::Lang::Es),
    );
    assert!(html.contains("Cerrar sesión"), "{html}");
    assert!(html.contains("Sesión iniciada como Ana Ejemplo"), "{html}");
}
