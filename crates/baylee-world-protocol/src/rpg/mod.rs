//! Adventure keeps earned progress, not the derived level, bonuses or caps.
//! Character changes can be previewed locally. The realm repeats the same
//! checks on the reserved owner's current record before saving anything.

pub mod economy;
mod rewards;
mod stats;
mod talents;

pub use rewards::{BattleLife, ELIMINATION_DIVISOR, XP_CUTOFF, enemy_level};
pub use stats::*;
pub use talents::*;

use crate::{Character, Point, REACH};
use serde::{Deserialize, Serialize};

/// Private, bounded hero data. No mutable values are shared by deck slots
/// except the hero's own learned abilities, attributes and experience.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rpg {
    /// Cumulative experience.
    pub xp: u32,
    /// None denotes full health, including for pre-progression records.
    pub life: Option<u8>,
    /// Unspent tenths carried between victories.
    pub recovery: u8,
    /// Points spent by the owner in attribute order.
    pub allocated: Attributes,
    /// Learned abilities and the three private focus loadouts.
    pub talents: Talents,
    /// Regions visited by this specific hero, independent of active builds.
    /// Omit the zero mask to preserve legacy pending encounter receipts.
    #[serde(default, skip_serializing_if = "crate::actors::is_default")]
    pub waypoints: crate::Waypoints,
}

impl Rpg {
    /// Validate budgets before deriving effects from a saved loadout.
    pub(crate) fn valid_for(&self, c: &Character) -> bool {
        let level = c.level();
        self.xp <= MAX_XP
            && self.waypoints.valid()
            && self.allocated.iter().copied().map(u16::from).sum::<u16>()
                <= u16::from(free_budget(level))
            && self.talents.valid(level, c.appearance.people)
            && self.talents.valid_decks(c)
            && self.recovery < 10
            && match self.life {
                None => self.recovery == 0,
                Some(n) => n > 0 && n <= c.max_life() && (n < c.max_life() || self.recovery == 0),
            }
    }
}

/// The client can request only one bounded progression operation at a time.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Progress {
    /// Invest a single earned point.
    Allocate(Attribute),
    /// Reclaim invested attribute points in town.
    ResetAttributes,
    /// Change one talent, tradition or active focus selection.
    Talent(TalentEdit),
    /// Ask the realm to recover in town.
    Rest,
}

impl Progress {
    /// Apply an eligible build change atomically. Healing is a separate
    /// server action. Raising the cap by changing a build never heals.
    /// Check [`crate::decks::usable`] before committing the edited copy
    /// so the realm can distinguish a lost duplicate allowance from other errors.
    #[must_use]
    pub fn apply(self, c: &mut Character) -> bool {
        let town = c.zone.is_town();
        let old = c.rpg;
        let life = c.current_life();
        let level = c.level();
        match self {
            Self::Allocate(attr) => {
                let slot = &mut c.rpg.allocated[attr.index()];
                *slot = slot.saturating_add(1);
            }
            Self::ResetAttributes if town => c.rpg.allocated = [0; 8],
            Self::Talent(TalentEdit::Reset | TalentEdit::Refund(_) | TalentEdit::Tradition(_))
                if !town =>
            {
                return false;
            }
            Self::Talent(change) => {
                if !c
                    .rpg
                    .talents
                    .edit(change, level, c.appearance.people, c.starter)
                {
                    c.rpg = old;
                    return false;
                }
            }
            Self::ResetAttributes | Self::Rest => return false,
        }
        if c.rpg == old {
            return false;
        }
        c.set_life(life, old.recovery);
        if !c.rpg.valid_for(c) {
            c.rpg = old;
            return false;
        }
        true
    }
}

impl Character {
    /// Both waypoint and personal return use portal reach. The caller must
    /// still check the path for obstacles.
    #[must_use]
    pub fn near_portal(&self, town: Point) -> bool {
        let radius = i64::from(REACH) * (100 + i64::from(self.effects().portal_percent)) / 100;
        self.at.distance_squared(town) <= radius.pow(2)
    }
}
