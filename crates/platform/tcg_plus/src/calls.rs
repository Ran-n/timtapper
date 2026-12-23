/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:40.447179
+ Revised: 	2026/12/23 03:08:16.484743
*/

//! The calls: each TCG+ endpoint the app reads, its answer read into typed values. Every call goes through the pacer
//! (see `transport`).

use crate::{
    answers::{
        EventDetail, EventListPage, EventPage, EventSearch, EventTab, History, HistoryRound, Page, Pairing, Placing,
        Profile, RegisteredDeck, Standings, leader_card, token_of,
    },
    client::{GAME_TITLE_ID, TcgPlus},
    error::TcgPlusError,
};

/// The answer's `success` read with `read`; a read that fails is an unexpected answer.
fn parse<T>(
    success: serde_json::Value,
    parse: fn(serde_json::Value) -> Result<T, serde_json::Error>,
) -> Result<T, TcgPlusError> {
    parse(success).map_err(|e| TcgPlusError::Unexpected(e.to_string()))
}

impl TcgPlus {
    /// One page of the player's events in `tab`, newest first.
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn my_events(&self, tab: EventTab, page: Page) -> Result<EventPage, TcgPlusError> {
        let mut query = vec![
            ("selected_tab", tab.number().to_string()),
            ("game_title_id", GAME_TITLE_ID.to_string()),
        ];
        if tab.needs_past_flag() {
            query.push(("past_event_display_flg", "1".to_owned()));
        }
        query.push(("limit", page.limit.to_string()));
        query.push(("offset", page.offset.to_string()));
        let success = self.get("/api/user/my/event", &query).await?;
        parse(success, EventPage::from_answer)
    }

    /// One page of TCG+'s public event search around `search` (no sign-in is sent).
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn search_events(&self, search: &EventSearch, page: Page) -> Result<EventListPage, TcgPlusError> {
        let query = search.query(page.limit, page.offset);
        let success = self.get_public("/api/user/event/list", &query).await?;
        parse(success, EventListPage::from_answer)
    }

    /// The details of `event`: its kind, format, entry and organiser.
    ///
    /// # Errors
    /// Any [`TcgPlusError`]; [`TcgPlusError::NotPlayed`] for an event the player didn't play.
    pub async fn event(&self, event: i64) -> Result<EventDetail, TcgPlusError> {
        let success = self.get(&format!("/api/user/event/{event}"), &[]).await?;
        parse(success, EventDetail::from_answer)
    }

    /// The round the player is in at `event` (live, while the event runs).
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn pairing(&self, event: i64) -> Result<Pairing, TcgPlusError> {
        let success = self.get(&format!("/api/user/pairing/{event}"), &[]).await?;
        parse(success, Pairing::from_answer)
    }

    /// The player's rounds at `event`.
    ///
    /// # Errors
    /// Any [`TcgPlusError`]; [`TcgPlusError::NotPlayed`] for an event the player didn't play;
    /// [`TcgPlusError::Unsupported`] for a battle royale.
    pub async fn history(&self, event: i64) -> Result<Vec<HistoryRound>, TcgPlusError> {
        let success = self.get(&format!("/api/user/event/{event}/history"), &[]).await?;
        let history = parse(success, History::from_answer)?;
        if history.battle_royale {
            return Err(TcgPlusError::Unsupported(
                "a battle royale has no rounds read yet".into(),
            ));
        }
        Ok(history.rounds)
    }

    /// The standings of `event`: the latest table TCG+ gives.
    ///
    /// # Errors
    /// Any [`TcgPlusError`]; [`TcgPlusError::NotPlayed`] for an event the player didn't play;
    /// [`TcgPlusError::Unsupported`] for a battle royale.
    pub async fn standings(&self, event: i64) -> Result<Standings, TcgPlusError> {
        let success = self.get(&format!("/api/user/event/{event}/standing"), &[]).await?;
        let standings = parse(success, Standings::from_answer)?;
        if standings.rules.is_battle_royale {
            return Err(TcgPlusError::Unsupported(
                "a battle royale has no standings read yet".into(),
            ));
        }
        Ok(standings)
    }

    /// The final placings of `event`.
    ///
    /// # Errors
    /// Any [`TcgPlusError`]; [`TcgPlusError::NotPlayed`] for an event the player didn't play.
    pub async fn event_result(&self, event: i64) -> Result<Vec<Placing>, TcgPlusError> {
        let success = self
            .get(&format!("/api/user/ranking/event_result/{event}"), &[])
            .await?;
        parse(success, Placing::from_answer)
    }

    /// The deck the player registered for `event`, `None` when there is none (events without deck registration).
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn registered_deck(&self, event: i64) -> Result<Option<RegisteredDeck>, TcgPlusError> {
        let success = self.get(&format!("/api/user/event/deck/{event}"), &[]).await?;
        parse(success, RegisteredDeck::from_answer)
    }

    /// The leader's card number (for example `ST10-002`) in the deck recipe `url_code`, `None` when it has none.
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn deck_leader(&self, url_code: &str) -> Result<Option<String>, TcgPlusError> {
        let query = [
            ("url_code", url_code.to_owned()),
            ("game_title_id", GAME_TITLE_ID.to_string()),
        ];
        let success = self.get("/api/user/deck/recipe", &query).await?;
        parse(success, leader_card)
    }

    /// The signed-in player's profile.
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn profile(&self) -> Result<Profile, TcgPlusError> {
        let success = self.get("/api/user/profile", &[]).await?;
        parse(success, Profile::from_answer)
    }

    /// Exchanges the session token for a new one, which this client then uses; read it with [`TcgPlus::token`] and
    /// store it.
    ///
    /// # Errors
    /// Any [`TcgPlusError`]; [`TcgPlusError::Unexpected`] when the answer holds no token (the old one stays in use).
    pub async fn refresh_token(&self) -> Result<(), TcgPlusError> {
        let success = self.get("/api/user/register/refresh_token", &[]).await?;
        let token = token_of(&success)?;
        self.store_token(token);
        Ok(())
    }
}
