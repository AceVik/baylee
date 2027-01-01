//! `GET /manage/orders`: what was ordered at the gateway, by whom, and how it
//! ended.

use crate::i18n::Phrase;
use central_api::wire::{GatewayOrder, SignInMode};
use serde::Deserialize;

pub(crate) const MODES: [(SignInMode, Phrase); 3] = [
    (SignInMode::Central, Phrase::ManageAccessAccounts),
    (SignInMode::Guests, Phrase::ManageGuests),
    (SignInMode::Mixed, Phrase::ManageAccessBoth),
];

pub(crate) fn mode(word: &str) -> Option<usize> {
    match word {
        "central" => Some(0),
        "guests" => Some(1),
        "mixed" => Some(2),
        _ => None,
    }
}

pub(crate) fn id(text: &str) -> Option<[u8; 16]> {
    uuid::Uuid::parse_str(text)
        .ok()
        .filter(|id| !id.is_nil())
        .map(uuid::Uuid::into_bytes)
}

pub(crate) fn line(text: &str) -> Option<String> {
    (!text.trim().is_empty() && text.len() <= 240).then(|| text.to_owned())
}

/// The day another moment begins with, `2030-01-02`, and what follows it.
fn dated(text: &str) -> Option<(&str, &str)> {
    let day = |c: char| c.is_ascii_digit() || c == '-';
    let (date, rest) = text.split_once(' ').unwrap_or((text, ""));
    (date.len() == 10 && date.chars().all(day)).then_some((date, rest))
}

/// The announcement in the field of a dated maintenance, without the moment
/// that may stand before it.
#[must_use]
pub fn announced(text: &str) -> &str {
    let after = dated(text).and_then(|(_, rest)| rest.split_once(' '));
    after.map_or(text, |(_, words)| words)
}

/// A maintenance at the chosen moment, or at the UTC minute written before
/// the announcement. That one makes a round trip through the calendar before
/// Central is asked to sign the exact second.
pub(crate) fn plan(
    text: &str,
    chosen: i64,
    minutes: u16,
    ends_games: bool,
) -> Option<GatewayOrder> {
    use super::desk::moments::{seconds, written};
    let (begins_at, words) = match dated(text) {
        None => (chosen, text),
        Some((date, rest)) => {
            let (hour, words) = rest.split_once(' ')?;
            let stamp = format!("{date}T{hour}:00Z");
            let at = seconds(&stamp)?;
            if written(at)? != stamp {
                return None;
            }
            (at, words)
        }
    };
    Some(GatewayOrder::PlanMaintenance {
        begins_at,
        minutes,
        ends_games,
        text: line(words.trim())?,
    })
}

/// A page of them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Orders {
    /// At most fifty, the newest first.
    pub orders: Vec<Ordered>,
    /// What the next page begins after; none on the last one.
    pub next: Option<String>,
    /// How many days one is kept.
    pub kept_days: u32,
}

/// One order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Ordered {
    /// Observed state before the change, where recorded.
    pub was: Option<String>,
    /// Observed state when the order returned.
    pub became: Option<String>,
    /// Its id.
    pub id: String,
    /// When it was given.
    pub at: String,
    /// Who gave it, where the gateway can name them.
    pub by: Option<String>,
    /// Through which door: `client` or `console`.
    pub door: String,
    /// What: the gateway's own word, `limit.set`.
    pub action: String,
    /// To what: an id or a name.
    pub object: Option<String>,
    /// The value it gave it.
    pub value: Option<String>,
    /// The two snapshots, where supplied with the order.
    pub before: Option<serde_json::Value>,
    /// The result as recorded, independent of the requested value.
    pub after: Option<serde_json::Value>,
    /// The account it is about, unless that is deleted.
    pub player: Option<Player>,
    /// The card it is about.
    pub card: Option<String>,
    /// Whether it was carried out; none where nobody knows.
    pub done: Option<bool>,
}

/// The account an order is about.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Player {
    /// Its id at the gateway.
    pub id: String,
    /// `Name#Tag`.
    pub handle: String,
}
