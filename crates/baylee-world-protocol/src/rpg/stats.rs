//! Adventure progression. Statistics are derived from ancestry, earned XP,
//! allocated points and gear. We never accept a level or a life cap from a
//! player. All quantities are integer, including fractional regeneration.

use serde::{Deserialize, Serialize};

mod ancestry;
mod character;
mod gear;
#[cfg(test)]
mod tests;

pub use ancestry::{attributes, first_quest_gold, starting_gold};

/// The highest attainable Adventure level.
pub const MAX_LEVEL: u8 = 50;

/// Highest cumulative XP value retained by the realm.
pub const MAX_XP: u32 = xp_for(MAX_LEVEL);

/// Upper bound for an adventurer's life outside combat.
pub const MAX_LIFE: u8 = 20;

/// The merchant buy-price floor must cover the strongest possible sale buff.
pub const MAX_SALE_PERCENT: u8 = 20;

/// Upper bound for the movement increase on a worker assignment.
pub const MAX_SPEED_PERCENT: u8 = 20;

/// Upper bound for the reduction of an enemy's detection radius.
pub const MAX_AGGRO_PERCENT: u8 = 25;

/// Combat attributes first, followed by exploration and social attributes.
/// The order is part of the save format.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum Attribute {
    /// Maximum life.
    Vitality,
    /// Recovery on victory.
    Constitution,
    /// Knowledge and card selection.
    Intelligence,
    /// Resistance to encounter penalties.
    Willpower,
    /// Discovery and vision.
    Perception,
    /// Personal drops.
    Luck,
    /// Initial wealth and trading.
    Charisma,
    /// Travel and interaction.
    Dexterity,
}

impl Attribute {
    /// Stable order for point allocation and display.
    pub const ALL: [Self; 8] = [
        Self::Vitality,
        Self::Constitution,
        Self::Intelligence,
        Self::Willpower,
        Self::Perception,
        Self::Luck,
        Self::Charisma,
        Self::Dexterity,
    ];

    /// Slot in an attribute array.
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// One value per attribute in [`Attribute::ALL`] order.
pub type Attributes = [u8; 8];

// Keep the level curve, budgets and first three enemy tiers independent of
// the presentation. Tier zero covers encounters with no authored override.
const FIRST_LEVEL_COST: u32 = 100;
const LEVEL_COST_STEP: u32 = 10;
const FREE_POINT_INTERVAL: u8 = 5;
const QUEST_XP: u32 = 50;

struct Tier {
    xp: u32,
    penalty: u8,
}

const TIERS: [Tier; 3] = [
    Tier { xp: 45, penalty: 1 },
    Tier { xp: 80, penalty: 2 },
    Tier {
        xp: 150,
        penalty: 3,
    },
];

/// Cumulative XP to reach a level. Requests past the cap return the cap
/// threshold, so a capped character cannot acquire an invisible XP debt.
#[must_use]
pub const fn xp_for(level: u8) -> u32 {
    let bounded = if level > MAX_LEVEL { MAX_LEVEL } else { level };
    let advances = bounded.saturating_sub(1) as u32;
    advances * FIRST_LEVEL_COST + advances * advances.saturating_sub(1) / 2 * LEVEL_COST_STEP
}

/// Highest level the character has reached, including multi-level gains.
#[must_use]
pub fn level(xp: u32) -> u8 {
    let (mut low, mut high) = (1, MAX_LEVEL);
    while low < high {
        let next = low + (high - low).div_ceil(2);
        if xp_for(next) <= xp {
            low = next;
        } else {
            high = next - 1;
        }
    }
    low
}

/// Total points earned for manual allocation, including already spent ones.
#[must_use]
pub fn free_budget(level: u8) -> u8 {
    level.min(MAX_LEVEL) / FREE_POINT_INTERVAL
}

/// XP for one completed quest, before bonuses.
#[must_use]
pub const fn quest_xp() -> u32 {
    QUEST_XP
}

/// Base XP for a victory. Malformed tiers cannot grant rewards.
#[must_use]
pub fn victory_xp(tier: u8) -> u32 {
    TIERS.get(usize::from(tier)).map_or(0, |row| row.xp)
}

/// World life at stake, before the character's own defenses.
#[must_use]
pub fn risk(tier: u8) -> u8 {
    TIERS.get(usize::from(tier)).map_or(1, |row| row.penalty)
}

/// Limit the old seven-point equipment bonus while heroes have small life pools.
#[must_use]
pub fn gear_cap(level: u8) -> u8 {
    (1 + level / 10).min(5)
}

/// World life cap. No limit is placed on gains during a table encounter.
#[must_use]
pub fn max_life(vitality: u8, level: u8, equipment: u8, bonus: u8) -> u8 {
    (3 + vitality / 2)
        .saturating_add(equipment.min(gear_cap(level)))
        .saturating_add(bonus)
        .min(MAX_LIFE)
}

/// Baseline recovery on victory in tenths of a life point.
#[must_use]
pub fn regen_tenths(constitution: u8) -> u8 {
    10_u8.saturating_add(constitution)
}
