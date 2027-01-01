//! A search result carries the key for the corresponding administration page.
use serde::Deserialize;

/// One combined search.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Results {
    /// Up to eight per kind.
    pub hits: Vec<Hit>,
}

/// An item the administrator can open.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Hit {
    /// The page to open.
    pub kind: Kind,
    /// Account, order or game id, card index, variable or log part.
    pub id: String,
    /// Text to display.
    pub label: String,
}

/// Where a search hit leads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// An account.
    Player,
    /// A game in play.
    Running,
    /// A finished game.
    Finished,
    /// A waiting table.
    Table,
    /// A card.
    Card,
    /// An effective setting.
    Setting,
    /// A switch.
    Switch,
    /// A log part.
    Log,
    /// An audit entry.
    Order,
    /// A newer gateway knows more.
    #[default]
    #[serde(other)]
    Other,
}
