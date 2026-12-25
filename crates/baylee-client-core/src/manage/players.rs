//! The gateway's accounts: `GET /manage/players`, `GET /manage/players/{id}`.
//!
//! No sign-in name, address, e-mail or deck is in any of it, and a search finds
//! nobody by their sign-in name.

use serde::Deserialize;

use super::games::Game;

/// `GET /manage/players`: a page of accounts, those who were here last first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PlayerPage {
    /// The accounts.
    pub players: Vec<Player>,
    /// How many the search finds.
    pub total: u64,
}

/// One account.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Player {
    /// Its id at the gateway.
    pub id: String,
    /// `Name#Tag`.
    pub handle: String,
    /// Whether it is a guest.
    pub guest: bool,
    /// Since when it is here.
    pub since: String,
    /// The last UTC day it was here, `2026-12-24`; none when nothing says it.
    pub last_here: Option<String>,
    /// Whether it is here now.
    pub online: bool,
    /// The games it sat in. Ranked games are not among them: this gateway does
    /// not know whose their chairs are.
    pub games: u64,
    /// The ban in force on it.
    pub ban: Option<Ban>,
}

/// A ban.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Ban {
    /// Why, which its player reads.
    pub reason: String,
    /// Since when.
    pub at: String,
    /// Until when; none for good.
    pub until: Option<String>,
    /// Who ordered it, where the gateway can name them.
    pub by: Option<String>,
    /// When it was lifted, if it was.
    pub lifted_at: Option<String>,
    /// Who lifted it, where the gateway can name them.
    pub lifted_by: Option<String>,
}

/// `GET /manage/players/{id}`: one account's page.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Person {
    /// The account, as the list shows it.
    pub player: Player,
    /// How many decks it keeps.
    pub decks: u64,
    /// Its latest games, the newest first, at most ten. The rest are at
    /// `GET /manage/games?player=`.
    pub games: Vec<Game>,
    /// Its bans, the newest first: also those that ended or were lifted.
    pub bans: Vec<Ban>,
    /// Whether it is the reader's own, which they cannot ban.
    pub yourself: bool,
}
