/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:58:06.132116
+ Revised: 	2026/12/22 19:45:41.489725
*/

//! The sign-in window, run as the test host's child process against the local site.

use std::time::Duration;

use timtapper_tcg_plus_session::{SignInError, SignInRequest, Site, sign_in_with};

use crate::site::{refusing_page, serve, signed_in_page, signed_out_page};

const HOST_EXE: &str = env!("CARGO_BIN_EXE_timtapper-tcg-plus-session-host");
const TOKEN: &str = "test-token-7f3a";

/// Whether the window stays hidden: always, unless the person asks to see test windows.
fn hidden() -> bool {
    std::env::var("TIMTAPPER_SHOW_TEST_WINDOW").as_deref() != Ok("1")
}

/// A request for a window on the local `page` server, with its profile in `folder`.
fn request(page: String, folder: &std::path::Path, timeout: Duration) -> SignInRequest {
    let port = serve(page);
    SignInRequest {
        title: "TCG+ sign-in (test)".to_owned(),
        help: "Sign in with your Bandai Namco ID. This window closes by itself.".to_owned(),
        site: Site {
            url: format!("http://127.0.0.1:{port}/"),
            host: format!("127.0.0.1:{port}"),
        },
        profile: folder.join("profile"),
        program: HOST_EXE.into(),
        hidden: hidden(),
        timeout,
        remembered_email: None,
    }
}

#[test]
fn the_token_the_site_stores_comes_back() {
    let folder = tempfile::tempdir().expect("a folder");
    let request = request(signed_in_page(TOKEN), folder.path(), Duration::from_mins(2));
    let token = sign_in_with(&request).expect("the sign-in gives the token");
    assert_eq!(token.token.as_str(), TOKEN);
    assert_eq!(token.email, None, "no e-mail field on the test site");
    assert!(!format!("{token:?}").contains(TOKEN), "Debug must hide the token");
    assert!(
        !request.profile.exists(),
        "the profile, which holds the site's storage, goes after the answer"
    );
}

#[test]
fn a_navigation_to_google_ends_the_sign_in_with_the_refusal() {
    let folder = tempfile::tempdir().expect("a folder");
    let request = request(refusing_page(), folder.path(), Duration::from_mins(2));
    assert_eq!(
        sign_in_with(&request).map(|s| s.token.as_str().to_owned()),
        Err(SignInError::EmbeddedRefused)
    );
}

#[test]
fn a_window_that_never_signs_in_times_out_and_the_profile_is_cleared() {
    let folder = tempfile::tempdir().expect("a folder");
    let profile = folder.path().join("profile");
    std::fs::create_dir_all(&profile).expect("an old profile");
    std::fs::write(profile.join("old-account.marker"), b"left by an earlier sign-in").expect("a marker");
    let request = request(signed_out_page(), folder.path(), Duration::from_secs(8));
    let result = sign_in_with(&request);
    assert_eq!(result, Err(SignInError::TimedOut));
    assert!(
        !profile.join("old-account.marker").exists(),
        "the earlier profile must be cleared"
    );
}
