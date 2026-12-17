//! Adventure wires and projections. A public actor has no account handle,
//! inventory, seat credential, party invitation or personal progress.
#![forbid(unsafe_code)]
mod actors;
mod bags;
mod chat;
mod costume;
/// Adventure-owned decks and checked card counts.
pub mod decks;
mod drops;
mod guild;
mod market;
mod messages;
pub mod owner;
mod relay;
mod roster;
mod routes;
/// Adventure progression, balance and private loadouts.
pub mod rpg;
mod scenery;
mod validation;
pub mod wire;
pub use actors::*;
pub use bags::*;
pub use chat::*;
pub use costume::*;
pub use drops::*;
pub use guild::*;
pub use market::*;
pub use messages::*;
pub use relay::*;
pub use roster::*;
pub use routes::*;
pub use scenery::*;

/// The three gateway links negotiate this version independently of table rules.
pub const VERSION: u16 = 16;
/// Private, one-way bookmarks per character.
pub const FRIEND_LIMIT: usize = 100;
/// Same minimal public identity as in a guild directory.
pub type Friend = GuildMember;
/// Maximum encoded player intent in bytes.
pub const MAX_CLIENT: usize = 4096;
/// Maximum encoded relay packet in bytes, including routing.
pub const MAX_FRAME: usize = 262_144;
/// Largest group, leaving the other half of a table for the opposing team.
pub const PARTY_LIMIT: usize = 4;

/// Maximum separation in decimetres when following a player.
pub const FOLLOW_RANGE: i64 = 200;

/// Minimum time between successful rally teleports for one hero.
pub const RALLY_COOLDOWN_SECS: u64 = 60;

/// Time allowed to join a nearby fight before the committed team departs.
pub const JOIN_SECONDS: u8 = 12;
/// Reserved IDs for the three handoffs in a personal storyline.
pub const TALE_IDS: [u16; 3] = [65_001, 65_002, 65_003];
/// Operator-controlled amounts. No inference provider chooses a reward.
pub const TALE_GOLD: [u16; 3] = [2, 3, 5];
/// Two exceptional pieces and three ordinary pieces.
pub const MAX_BONUS: u8 = 7;
/// Only one item per slot may contribute to a deck.
pub fn bonus_life(c: &Character) -> u8 {
    c.equipped
        .iter()
        .map(|i| i.bonus())
        .fold(0, u8::saturating_add)
        .min(MAX_BONUS)
}
/// Upper bound per occupied zone.
pub const ZONE_LIMIT: usize = 64;
/// Maximum number of authored inhabitants per zone.
pub const NPC_LIMIT: usize = 64;
/// Reach of a character in decimetres (NPCs and portals).
pub const REACH: i16 = 30;
/// Use the same hint threshold as the authority.
pub fn near(a: Point, b: Point) -> bool {
    a.distance_squared(b) <= i64::from(REACH).pow(2)
}
