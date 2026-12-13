//! Adventure wires and projections. A public actor has no account handle,
//! inventory, seat credential, party invitation or personal progress.
#![forbid(unsafe_code)]
mod actors;
mod chat;
mod messages;
pub mod owner;
mod relay;
mod validation;
pub use actors::*;
pub use chat::*;
pub use messages::*;
pub use relay::*;

/// The three gateway links negotiate this version independently of table rules.
pub const VERSION: u16 = 2;
/// Maximum encoded player intent in bytes.
pub const MAX_CLIENT: usize = 4096;
/// Maximum encoded relay packet in bytes, including routing.
pub const MAX_FRAME: usize = 262_144;
/// Largest group, leaving the other half of a table for the opposing team.
pub const PARTY_LIMIT: usize = 4;
/// Starting life for a traveller before applying equipment.
pub const BASE_LIFE: u8 = 12;
/// Each distinct equipped slot currently adds one life at setup.
pub fn bonus_life(c: &Character) -> u8 {
    c.equipped.len().min(3) as u8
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
