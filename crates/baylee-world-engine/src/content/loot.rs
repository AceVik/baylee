//! Private victory rewards. The realm freezes one row at launch so a content
//! update during a duel cannot change the party's payout or respawn delay.
use super::{ContentError, NpcRole, World, Zone, ZoneSpec};
use baylee_world_protocol::Item;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// One guaranteed reward for every member of a victorious party.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Loot {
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
}

impl Loot {
    /// Older content can omit the loot table.
    #[must_use]
    pub fn standard(id: u16) -> Self {
        Self {
            id,
            gold: 6,
            gear: None,
            card: false,
            respawn_secs: 30,
        }
    }

    /// Shared validation for authored rows and durable reservations.
    #[must_use]
    pub fn valid(self) -> bool {
        self.id != 0 && self.gold > 0 && (1..=3600).contains(&self.respawn_secs)
    }
}

impl World {
    /// Resolve only enemies. Speakers without combat cannot grant loot.
    #[must_use]
    pub fn loot(&self, id: u16) -> Option<Loot> {
        let (zone, npc) = self.npc(id)?;
        (npc.role == NpcRole::Enemy).then(|| {
            self.zone(zone)
                .loot
                .iter()
                .copied()
                .find(|row| row.id == id)
                .unwrap_or_else(|| Loot::standard(id))
        })
    }
}

impl ZoneSpec {
    pub(super) fn validate_loot(&self, zone: Zone) -> Result<(), ContentError> {
        let mut enemies = BTreeSet::new();
        for row in &self.loot {
            if !row.valid()
                || !enemies.insert(row.id)
                || !self
                    .npcs
                    .iter()
                    .any(|n| n.id == row.id && n.role == NpcRole::Enemy)
            {
                return Err(ContentError::Invalid {
                    zone,
                    id: row.id,
                    reason: "expected one reward per local enemy, positive gold and 1..3600 seconds to respawn",
                });
            }
        }
        Ok(())
    }
}
