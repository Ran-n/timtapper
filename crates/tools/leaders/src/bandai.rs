/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:53:38.845900
+ Revised: 	2026/12/22 19:53:38.845900
*/

//! Bandai's English card list, read for its leaders: the set menu (on any set's page) and each newest set's page.
//! Only the builder reads it, once a day (`timtapper-leaders official`): the app never does, since a redesign of the
//! page would break every install. A page that isn't a card list is an error, never an empty result.

use timtapper_catalog::{LeaderRecord, set_code_of};

/// The English card list. It redirects to the newest set's page, whose menu lists every set.
pub const LIST_URL: &str = "https://en.onepiece-cardgame.com/cardlist/";
const SET_URL: &str = "https://en.onepiece-cardgame.com/cardlist/?series=";

mod menu;

pub use menu::{SetOption, newest, set_options};

const CARD_START: &str = "<dl class=\"modalCol\" id=\"";

/// The leaders of one set's page: every `modalCol` card whose line says LEADER, without the parallel pictures
/// (`_p1`, `_p2`…). A page with no card in it, or a card cut off or missing its name or colour, is an error.
///
/// # Errors
/// The page is not a card list of `set`, or a leader's block is broken.
pub fn leaders(page: &str, set: &SetOption) -> Result<Vec<LeaderRecord>, String> {
    let cards = card_blocks(page)?;
    if cards.is_empty() {
        return Err(format!("{}: no card in the page", set.code));
    }
    let mut leaders = Vec::new();
    for (id, block) in cards {
        if id.contains("_p") {
            continue;
        }
        if let Some(leader) = leader_of(id, block, set)? {
            leaders.push(leader);
        }
    }
    Ok(leaders)
}

/// Each card's `(id, block)`, the block running from its `<dl>` to its `</dl>`.
fn card_blocks(page: &str) -> Result<Vec<(&str, &str)>, String> {
    let mut cards = Vec::new();
    let mut rest = page;
    while let Some(start) = rest.find(CARD_START) {
        let after = &rest[start + CARD_START.len()..];
        let (id, tail) = after.split_once('"').ok_or("a card's id is cut off")?;
        let (block, next) = tail
            .split_once("</dl>")
            .ok_or_else(|| format!("card {id}: its block isn't closed"))?;
        cards.push((id, block));
        rest = next;
    }
    Ok(cards)
}

/// The record of `block` when it is a leader, `None` for any other card.
fn leader_of(id: &str, block: &str, set: &SetOption) -> Result<Option<LeaderRecord>, String> {
    let info = plain(field(block, "infoCol").ok_or_else(|| format!("card {id}: no info line"))?);
    let parts: Vec<&str> = info.split('|').map(str::trim).collect();
    if parts.get(2) != Some(&"LEADER") {
        return Ok(None);
    }
    let code = parts[0];
    let set_code = set_code_of(code).ok_or_else(|| format!("card {id}: {code:?} is no card code"))?;
    let name = plain(field(block, "cardName").unwrap_or_default());
    if name.is_empty() {
        return Err(format!("card {code}: no name"));
    }
    let colour = plain(
        field(block, "color")
            .and_then(|c| c.split_once("</h3>").map(|(_, value)| value))
            .unwrap_or_default(),
    );
    let colors: Vec<String> = colour
        .split('/')
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .map(str::to_owned)
        .collect();
    if colors.is_empty() {
        return Err(format!("card {code}: no colour"));
    }
    Ok(Some(LeaderRecord {
        code: code.to_owned(),
        name,
        set_code: set_code.to_owned(),
        set_name: Some(set.set_name()),
        colors,
    }))
}

/// The inner HTML of the first `<div class="class">` in `block`.
fn field<'a>(block: &'a str, class: &str) -> Option<&'a str> {
    let open = format!("<div class=\"{class}\">");
    let (_, after) = block.split_once(open.as_str())?;
    after.split_once("</div>").map(|(inner, _)| inner)
}

/// `html` as the text a reader sees: the common entities decoded, then the tags out (the menu escapes its own
/// `<br>` tags, so they are decoded first), then the spaces collapsed. `&amp;` is decoded last, so `&amp;lt;` stays.
fn plain(html: &str) -> String {
    let decoded = html
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&");
    let mut text = String::with_capacity(decoded.len());
    let mut in_tag = false;
    for c in decoded.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
