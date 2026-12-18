//! The single package schema shared by the build script and runtime.
use baylee_world_protocol::{
    BossOpening, Exit, Footprint, Item, Npc, Point, Prop, Quest, Words, wire,
};
use serde::{Deserialize, Serialize};

/// Includes the container signature and version on disk.
pub const MAX_PACK_BYTES: usize = 512 * 1024;
pub(super) const MAGIC: &[u8] = b"BAYWORLD";
pub(super) const FORMAT: u8 = 1;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Package {
    pub(super) version: u16,
    pub(super) town: ZoneSpec,
    pub(super) forest: ZoneSpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) dungeon: Option<ZoneSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) meadow: Option<ZoneSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) fen: Option<ZoneSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) ridge: Option<ZoneSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) capital: Option<ZoneSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) harbor: Option<ZoneSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) frost: Option<ZoneSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) gorge: Option<ZoneSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) bloom: Option<ZoneSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) summit: Option<ZoneSpec>,
    pub(super) quests: Vec<Quest>,
}

impl Package {
    pub(super) fn binary(&self) -> Option<Vec<u8>> {
        let payload = wire::encode(self).ok()?;
        let size = MAGIC.len() + 1 + payload.len();
        if size > MAX_PACK_BYTES {
            return None;
        }
        let mut bytes = Vec::with_capacity(size);
        bytes.extend_from_slice(MAGIC);
        bytes.push(FORMAT);
        bytes.extend_from_slice(&payload);
        Some(bytes)
    }
}

/// The immutable geometry and inhabitants of a single region.
#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneSpec {
    // Derived only from the package version and the region's identity. Never
    // let the input claim a wider boundary than the map and server agree on.
    #[serde(skip)]
    pub(crate) radius: Option<i16>,
    /// First arrival or fallback if a saved checkpoint is obsolete.
    pub spawn: Point,
    /// Primary interaction point.
    pub exit: Point,
    /// All gates and the walkable paths beyond them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exits: Vec<Exit>,
    /// Visual props. Only explicit obstacle footprints block movement.
    #[serde(default)]
    pub scenery: Vec<Prop>,
    /// Optional dialogue context retained by the server.
    #[serde(default)]
    pub profiles: Vec<Profile>,
    /// Physical footprints in decimetres, before clearance for pedestrians.
    pub obstacles: Vec<Footprint>,
    /// Home positions, dialogue, model and shop inventory.
    pub npcs: Vec<Npc>,
    #[serde(default)]
    pub(crate) patrols: Vec<Patrol>,
    #[serde(default)]
    pub(super) tiers: Vec<EnemyTier>,
    #[serde(default)]
    pub(super) loot: Vec<Loot>,
}

impl ZoneSpec {
    /// Coordinate limit on both axes in decimetres, including the boundary.
    /// Legacy worlds and unassigned regions use the original 48 m square.
    #[must_use]
    pub fn radius(&self) -> i16 {
        self.radius.unwrap_or(Point::COMPACT)
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct EnemyTier {
    pub(super) id: u16,
    pub(super) tier: u8,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Patrol {
    pub(crate) id: u16,
    pub(crate) route: Vec<Point>,
}

/// Author notes belong to world content, separate from player memories.
#[derive(Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// Speaker.
    pub id: u16,
    /// Disposition in conversation.
    pub personality: Words,
    /// A remembered event in this speaker's own life.
    pub history: Words,
}

/// Encounter rewards and optional progression overrides for each party member.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Loot {
    /// Fixed escorts in authored content, exact additional seats in a reservation.
    #[serde(default, skip_serializing_if = "no_escorts")]
    pub reinforcements: [u16; 3],
    /// Globally unique enemy in this zone.
    pub id: u16,
    /// Gold per player.
    pub gold: u16,
    /// An additional item if the player does not already own it.
    pub gear: Option<Item>,
    /// Unlock the starter's signature card.
    pub card: bool,
    /// Time after settlement before the next party can challenge this enemy.
    pub respawn_secs: u16,
    /// Position frozen by the realm at launch, absent in older reservations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<Point>,
    /// Opponent difficulty frozen by the realm for the victory roll.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<u8>,
    /// Enemy level for scaling victory XP. Omitted entries use the tier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    /// Base victory XP. Omitted entries use the opponent tier's value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xp: Option<u16>,
    /// World life at stake on defeat before hero bonuses apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<u8>,
    /// Enemy's starting life in the duel. Omitted entries use the tier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enemy_life: Option<u8>,
    /// An advantage granted to the enemy at the beginning of the duel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enemy_opening: Option<BossOpening>,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde borrows the field for skip_serializing_if"
)]
fn no_escorts(ids: &[u16; 3]) -> bool {
    *ids == [0; 3]
}
