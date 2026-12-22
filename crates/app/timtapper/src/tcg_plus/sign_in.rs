/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:45:55.878381
+ Revised: 	2026/12/22 19:45:55.878381
*/

//! The sign-in window as the port starts it: the window's title and help line in the reader's language, the person's
//! remembered e-mail to fill in, and the session it answers with. A driven build has no window: its sign-in is the fake
//! one, so no TCG+ page is ever opened, and the fake sign-in has no e-mail.

use timtapper_i18n::Lang;
use timtapper_tcg_plus_session::Session;

/// The sign-in's window (its session), or the reason it failed in the reader's language.
#[cfg(not(feature = "test-driver"))]
pub async fn sign_in_window(lang: Lang, remembered: Option<String>) -> Result<Session, String> {
    let tr = |english: &str| lang.translate(english);
    timtapper_tcg_plus_session::sign_in(
        timtapper_tcg_plus_session::window_title(&tr),
        timtapper_tcg_plus_session::window_help(&tr),
        remembered,
    )
    .await
    .map_err(|error| error.text(&tr))
}

/// The driven build's fake sign-in: the fake token, and no e-mail.
#[cfg(feature = "test-driver")]
pub fn sign_in_window(_lang: Lang, _remembered: Option<String>) -> std::future::Ready<Result<Session, String>> {
    std::future::ready(Ok(Session {
        token: timtapper_tcg_plus_session::Token::new(super::setup::FAKE_TOKEN.to_owned()),
        email: None,
    }))
}
