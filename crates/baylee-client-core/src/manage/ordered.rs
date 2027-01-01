//! `GET /manage/orders`: what was ordered at the gateway, by whom, and how it
//! ended.

use serde::Deserialize;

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
