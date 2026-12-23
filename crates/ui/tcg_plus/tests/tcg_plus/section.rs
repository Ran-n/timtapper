/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:21.686971
+ Revised: 	2026/12/23 04:25:03.820998
*/

//! The Settings section, in each state the port can give it (signed out, expired, signed in as a compact account card,
//! offline with the cached account). Sign-in's and sign-out's click paths need a real window and a click, so they are
//! checked by the rendered suite.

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
    assert!(html.contains("Import your events from Bandai TCG+"), "{html}");
    assert!(html.contains("Reads your events from TCG+"), "{html}");
    assert!(html.contains("only when you tap Enter or Withdraw"), "{html}");
    assert!(html.contains("stays on this device"), "{html}");
    assert!(!html.contains("Sign out"), "{html}");
    assert!(!html.contains("tcg-plus-account"), "{html}");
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
fn signed_in_shows_one_account_card_with_the_name_the_member_line_and_the_badge() {
    let html = section(Scene::default());
    assert!(html.contains("data-testid=\"tcg-plus-account\""), "{html}");
    assert!(html.contains("Ana Ejemplo"), "{html}");
    assert!(html.contains("Member 000123"), "{html}");
    assert!(html.contains("initial-badge card"), "{html}");
    assert!(!html.contains("Sign in to Bandai TCG+"), "{html}");
}

#[test]
fn the_card_offers_the_two_switches_and_a_quiet_sign_out() {
    let html = section(Scene::default());
    assert!(html.contains("data-testid=\"tcg-plus-live-notices\""), "{html}");
    assert!(
        html.contains("Round pairings and your finish, while an event runs"),
        "{html}"
    );
    assert!(html.contains("data-testid=\"tcg-plus-remember-email\""), "{html}");
    assert!(html.contains("data-testid=\"tcg-plus-sign-out\""), "{html}");
    assert!(html.contains("role=\"switch\""), "{html}");
    // the sign-out asks inline: its confirmation is not shown until the person presses Sign out
    assert!(!html.contains("tcg-plus-sign-out-confirm"), "{html}");
    assert!(!html.contains("Events you imported stay"), "{html}");
}

#[test]
fn the_long_explanations_are_gone_from_the_card() {
    let html = section(Scene::default());
    assert!(!html.contains("signs in to it in a window"), "{html}");
    assert!(!html.contains("Timtapper only reads your events"), "{html}");
    assert!(!html.contains("While an event is open"), "{html}");
}

#[test]
fn offline_the_cached_account_is_shown_without_a_member_line() {
    let html = section(Scene {
        account: Some(Account {
            name: Some("Ana Ejemplo".to_owned()),
            member: None,
        }),
        ..Scene::default()
    });
    assert!(html.contains("Ana Ejemplo"), "{html}");
    assert!(!html.contains("data-testid=\"tcg-plus-member\""), "{html}");
}

#[test]
fn signed_in_without_a_cached_name_says_so_plainly_and_has_no_badge() {
    let html = section(Scene {
        account: None,
        ..Scene::default()
    });
    assert!(html.contains("Bandai TCG+ account"), "{html}");
    assert!(!html.contains("initial-badge"), "{html}");
    assert!(!html.contains("data-testid=\"tcg-plus-member\""), "{html}");
}

#[test]
fn a_blocked_system_notification_shows_one_line_under_the_switch_only_when_notices_are_on() {
    let blocked = section(Scene {
        blocked: true,
        ..Scene::default()
    });
    assert!(
        blocked.contains("data-testid=\"tcg-plus-notices-blocked\""),
        "{blocked}"
    );
    let unblocked = section(Scene::default());
    assert!(!unblocked.contains("tcg-plus-notices-blocked"), "{unblocked}");
}

#[test]
fn the_section_speaks_the_chosen_language() {
    let html = page(
        Scene::default(),
        Show::Section,
        Setup::new().speaking(timtapper_i18n::Lang::Es),
    );
    assert!(html.contains("Cerrar sesión"), "{html}");
    assert!(html.contains("Ana Ejemplo"), "{html}");
    assert!(html.contains("Socio 000123"), "{html}");
    assert!(html.contains("Lee tus eventos de TCG+"), "{html}");
}
