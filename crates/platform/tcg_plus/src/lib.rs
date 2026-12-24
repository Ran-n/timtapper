/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 21:25:55.751938
+ Revised: 	2026/12/25 00:04:28.440177
*/

//! Bandai TCG+ for a signed-in player: their events, their rounds, the standings, the final results, the registered
//! deck's leader and the profile, read; and, when the player asks, the questions before an entry, the entry and its
//! withdrawal (the only writes, each sent once). These are the calls TCG+'s own website makes (`https://www.bandai-tcg-plus.com`,
//! whose script names them; TODO 46). Every call sends the player's session token in `X-Authentication` and the API
//! version the site asks for (`X-Accept-Version: v1`), and TCG+ answers `{"success": …}` or `{"error": …}`.
//!
//! The token comes from the player signing in on TCG+'s site and is never logged. It only ever goes to an `https://`
//! address, and a client can go only through a `socks5h://` proxy (`socks5h://127.0.0.1:9050` for Tor: the proxy
//! resolves the names, so none leaves from this machine). Every call waits its turn at a pacer: one at a time, a
//! pause between ([`DEFAULT_PAUSE`]), and once TCG+ blocks a call every later one fails at once with
//! [`TcgPlusError::Blocked`] for two minutes, or until [`TcgPlus::clear_block`]. Writing results is a later step.

mod answers;
mod calls;
mod client;
mod entry;
mod error;
mod net;
mod pacer;
mod time;
mod transport;

pub use answers::{
    Answer, Entry, Question, QuestionKind, Questionnaire, WAITING_LIST, answer_items, kind_of, withdraw_targets,
};
pub use answers::{
    EventDetail, EventListPage, EventPage, EventRules, EventSearch, EventSummary, EventTab, Fee, HistoryRound,
    ListedEvent, Opponent, Page, Pairing, Place, Placing, Player, Profile, RegisteredDeck, ResultPlayer, Standing,
    Standings,
};
pub use client::{API_BASE, DEFAULT_PAUSE, TcgPlus};
pub use error::{Declined, TcgPlusError};
pub use net::{BasePolicy, Build, USER_AGENT, build_policy, policy_for};
