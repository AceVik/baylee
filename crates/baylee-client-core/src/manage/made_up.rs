//! Made-up answers to everything the page asks, as the servers write them: for
//! tests, and for the harness's pictures of a page that asks nobody
//! (`/seed {"manage":…}`).
//!
//! Every name, id, address and number in them is invented. The gateway's tests
//! hold its real answers against them, so they stay as the gateway writes them.
//! A build that names none of them holds none of them.

pub mod stand;

/// `GET /manage/statistics?days=30`.
pub const STATISTICS: &str = include_str!("made_up/statistics.json");
/// `GET /manage/statistics/cards?days=30`.
pub const CARD_USE: &str = include_str!("made_up/card_use.json");
/// `GET /manage/cards/wanted`.
pub const WANTED_CARDS: &str = include_str!("made_up/wanted_cards.json");
/// `GET /manage/statistics/balance?days=30`.
pub const BALANCE: &str = include_str!("made_up/balance.json");
/// `GET /manage/statistics/people?days=30`.
pub const PEOPLE: &str = include_str!("made_up/people.json");
/// `GET /manage/statistics/connections?days=30`.
pub const CONNECTIONS: &str = include_str!("made_up/connections.json");
/// `GET /manage/statistics/ai?days=30`.
pub const AI_RESULTS: &str = include_str!("made_up/ai_results.json");
/// `GET /manage/statistics/modes?days=30`.
pub const MODES: &str = include_str!("made_up/modes.json");
/// `GET /manage/games`.
pub const GAMES: &str = include_str!("made_up/games.json");
/// `GET /manage/games/{id}/decks`.
pub const GAME_DECKS: &str = include_str!("made_up/game_decks.json");
/// `GET /manage/players`.
pub const PLAYERS: &str = include_str!("made_up/players.json");
/// `GET /manage/players/{id}`.
pub const PLAYER: &str = include_str!("made_up/player.json");
/// `GET /manage/players/{id}/decks`.
pub const PLAYER_DECKS: &str = include_str!("made_up/player_decks.json");
/// `GET /manage/cards?q=shah`.
pub const CARDS: &str = include_str!("made_up/cards.json");
/// `GET /manage/cards/blocks`.
pub const BLOCKS: &str = include_str!("made_up/blocks.json");
/// `GET /manage/sets`.
pub const SETS: &str = include_str!("made_up/sets.json");
/// `GET /manage/sets/arn`.
pub const SET: &str = include_str!("made_up/set.json");
/// `GET /manage/announcements`.
pub const ANNOUNCEMENTS: &str = include_str!("made_up/announcements.json");
/// `GET /manage/tables`; its games are those `/seed` stands.
pub const TABLES: &str = include_str!("made_up/tables.json");
/// `GET /manage/server?hours=24`.
pub const SERVER: &str = include_str!("made_up/server.json");
/// `GET /manage/machine`; its games are those `/seed` stands.
pub const MACHINE: &str = include_str!("made_up/machine.json");
/// `GET /manage/database`.
pub const DATABASE: &str = include_str!("made_up/database.json");
/// `GET /manage/today`.
pub const TODAY: &str = include_str!("made_up/today.json");
/// `GET /manage/log?level=info`.
pub const LOG: &str = include_str!("made_up/log.json");
/// `GET /manage/errors?days=7`.
pub const ERRORS: &str = include_str!("made_up/errors.json");
/// `GET /manage/settings`.
pub const SETTINGS: &str = include_str!("made_up/settings.json");
/// `GET /manage/orders`.
pub const ORDERS: &str = include_str!("made_up/orders.json");

/// What Baylee Central answers ([`super::central`]).
pub mod central {
    /// `Ask::Overview`.
    pub const OVERVIEW: &str = include_str!("made_up/central/overview.json");
    /// `Ask::Statistics`.
    pub const STATISTICS: &str = include_str!("made_up/central/statistics.json");
    /// `Ask::Countries`.
    pub const COUNTRIES: &str = include_str!("made_up/central/countries.json");
    /// `Ask::Ladder`.
    pub const LADDER: &str = include_str!("made_up/central/ladder.json");
    /// `Ask::AiResults`.
    pub const AI_RESULTS: &str = include_str!("made_up/central/ai_results.json");
    /// `Ask::Challenges`.
    pub const CHALLENGES: &str = include_str!("made_up/central/challenges.json");
    /// `Ask::ChatHealth`.
    pub const CHAT_HEALTH: &str = include_str!("made_up/central/chat_health.json");
    /// `Ask::Games` and `Ask::AccountGames`.
    pub const GAMES: &str = include_str!("made_up/central/games.json");
    /// `Ask::Seated`.
    pub const SEATED: &str = include_str!("made_up/central/seated.json");
    /// `Ask::Accounts`.
    pub const ACCOUNTS: &str = include_str!("made_up/central/accounts.json");
    /// `Ask::Account`.
    pub const ACCOUNT: &str = include_str!("made_up/central/account.json");
    /// `Ask::AiPlayers`.
    pub const AI_PLAYERS: &str = include_str!("made_up/central/ai_players.json");
    /// `Ask::AiSettings`.
    pub const AI_SETTINGS: &str = include_str!("made_up/central/ai_settings.json");
    /// `Ask::Seasons`.
    pub const SEASONS: &str = include_str!("made_up/central/seasons.json");
    /// `Ask::Reports`.
    pub const REPORTS: &str = include_str!("made_up/central/reports.json");
    /// `Ask::Report`.
    pub const REPORT: &str = include_str!("made_up/central/report.json");
    /// `Ask::Gateways`.
    pub const GATEWAYS: &str = include_str!("made_up/central/gateways.json");
    /// `Ask::Audit`.
    pub const AUDIT: &str = include_str!("made_up/central/audit.json");
}
