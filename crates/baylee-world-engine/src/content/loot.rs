//! Private victory rewards. The realm freezes one row at launch so a content
//! update during a duel cannot change the party's payout or respawn delay.
use super::{ContentError, Loot, NpcRole, World, Zone, ZoneSpec};
use baylee_world_protocol::{EnemySetup, Item, Point, Rarity, rpg::MAX_LEVEL};
use std::collections::BTreeSet;

impl Loot {
    /// Primary enemy followed by the other reserved combatants.
    pub fn enemies(&self) -> impl Iterator<Item = u16> + '_ {
        std::iter::once(self.id).chain(
            self.reinforcements
                .iter()
                .copied()
                .take_while(|id| *id != 0),
        )
    }

    /// Older content can omit the loot table.
    #[must_use]
    pub fn standard(id: u16) -> Self {
        Self {
            id,
            gold: 6,
            gear: None,
            card: false,
            respawn_secs: 30,
            site: None,
            tier: None,
            level: None,
            xp: None,
            risk: None,
            enemy_life: None,
            enemy_opening: None,
            reinforcements: [0; 3],
        }
    }

    /// Shared validation for authored rows and durable reservations.
    #[must_use]
    pub fn valid(self) -> bool {
        self.id != 0
            && self.reinforcements.iter().enumerate().all(|(i, &id)| {
                id == 0
                    || (id != self.id
                        && !self.reinforcements[..i].contains(&id)
                        && !self.reinforcements[..i].contains(&0))
            })
            && self.gold > 0
            && (1..=3600).contains(&self.respawn_secs)
            && self.gear.is_none_or(Item::equippable)
            && self.site.is_none_or(Point::in_bounds)
            && self.tier.is_none_or(|tier| tier < 3)
            && self
                .level
                .is_none_or(|level| (1..=MAX_LEVEL).contains(&level))
            && self.risk.is_none_or(|risk| (1..=99).contains(&risk))
            && self.enemy_setup().valid()
    }

    /// Settings for each enemy seat in the duel.
    #[must_use]
    pub fn enemy_setup(self) -> EnemySetup {
        EnemySetup {
            life: self.enemy_life,
            opening: self.enemy_opening,
        }
    }

    /// Resolve a uniformly sampled 32-bit word from the realm into one
    /// optional bonus drop. This never replaces the guaranteed reward.
    /// Reservations which predate the roll have no frozen enemy tier.
    #[must_use]
    pub fn roll(&self, roll: u32) -> Option<Item> {
        // Cumulative odds per thousand in rarity order. Ordinary gear is
        // already available as guaranteed loot, so white rolls pay treasure.
        let limits = match self.tier? {
            0 => [400, 640, 730, 748, 750],
            1 => [240, 570, 800, 875, 890],
            2 => [100, 390, 740, 955, 1000],
            _ => return None,
        };
        let rarity = Rarity::ALL
            .into_iter()
            .zip(limits)
            .find_map(|(grade, end)| (roll % 1000 < end).then_some(grade))?;
        let mut choices = Item::ALL.into_iter().filter(|item| {
            item.rarity() == rarity
                && item.card().is_none()
                && Some(*item) != self.gear
                && (rarity != Rarity::Normal || item.stackable())
        });
        // Re-use the upper part of the word for the item draw. Distinct
        // enemies in the same tier rotate through the pool independently.
        let size = choices.clone().count();
        let pick = (roll / 1000) as usize + usize::from(self.id);
        choices.nth(pick.checked_rem(size)?)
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
            if row
                .level
                .is_some_and(|level| !(1..=MAX_LEVEL).contains(&level))
            {
                return Err(ContentError::Invalid {
                    zone,
                    id: row.id,
                    reason: "enemy level must be 1..50",
                });
            }
            if !row.enemy_setup().valid() {
                return Err(ContentError::Invalid {
                    zone,
                    id: row.id,
                    reason: "enemy starting life must be 1..30",
                });
            }
            if row.risk.is_some_and(|risk| !(1..=99).contains(&risk)) {
                return Err(ContentError::Invalid {
                    zone,
                    id: row.id,
                    reason: "defeat risk must be 1..99 life",
                });
            }
            if !row.valid()
                || row.enemies().skip(1).any(|id| {
                    !self
                        .npcs
                        .iter()
                        .any(|npc| npc.id == id && npc.role == NpcRole::Enemy)
                })
                || row.site.is_some()
                || row.tier.is_some()
                || !enemies.insert(row.id)
                || !self
                    .npcs
                    .iter()
                    .any(|n| n.id == row.id && n.role == NpcRole::Enemy)
            {
                return Err(ContentError::Invalid {
                    zone,
                    id: row.id,
                    reason: "expected one reward per local enemy, wearable gear, positive gold, 1..3600 seconds to respawn and no reserved site or tier",
                });
            }
        }
        Ok(())
    }
}
