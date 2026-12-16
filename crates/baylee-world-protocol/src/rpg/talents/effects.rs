//! Passive modifiers. Each rank preview uses the same contribution as the
//! actual character, including the unit of each fractional modifier.

use super::{Talent, Talents};
use crate::{
    People,
    rpg::{Attribute, Attributes},
};
use serde::Serialize;

/// Additive bonuses before the character's own attributes, equipment and caps.
/// Percentages are whole percentage points. Values used for preview and
/// settlement are derived locally, never supplied by a player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TalentEffects {
    /// Direct increase to the world life cap.
    pub max_life: u8,
    /// Additional duplicate allowance in eligible Expedition decks.
    pub extra_duplicates: u8,
    /// Recovery after victory in tenths of one life point.
    pub regen_tenths: u8,
    /// Additional fraction of surplus healing converted to recovery.
    pub heal_percent: u8,
    /// Reduction of the advertised world loss on defeat.
    pub defeat_guard: u8,
    /// Additional personal gold on victory.
    pub fight_gold_percent: u8,
    /// NPC purchase discount.
    pub discount_percent: u8,
    /// NPC resale premium.
    pub sale_percent: u8,
    /// Additional character experience.
    pub xp_percent: u8,
    /// Better equipment drop odds.
    pub luck_percent: u8,
    /// Chance of an extra card from the opposing deck.
    pub card_percent: u8,
    /// Reduction of enemy detection range.
    pub aggro_percent: u8,
    /// Additional movement speed.
    pub speed_percent: u8,
    /// Additional distance for portal interaction.
    pub portal_percent: u8,
    /// Attribute bonuses in character-sheet order.
    pub attributes: Attributes,
}

impl People {
    /// Exactly one active tradition. Listed separately from the ancestry's
    /// permanent attributes so adopting a new one never changes growth.
    pub fn tradition_effects(self) -> TalentEffects {
        let mut delta = TalentEffects::default();
        match self {
            Self::Human => delta.xp_percent = 10,
            Self::Catfolk => delta.aggro_percent = 10,
            Self::Elf => delta.attributes[Attribute::Perception.index()] = 2,
            Self::Dwarf => delta.fight_gold_percent = 8,
            Self::Foxfolk => delta.speed_percent = 4,
            Self::Riverfolk => delta.attributes[Attribute::Charisma.index()] = 2,
            Self::Vampire => delta.attributes[Attribute::Luck.index()] = 2,
            Self::Stoneborn => {}
        }
        delta
    }
}

impl Talent {
    /// Passive contribution from one rank. Focused talents affect the
    /// encounter opening separately.
    pub fn effects(self) -> TalentEffects {
        let mut delta = TalentEffects::default();
        self.add(&mut delta, 1);
        delta
    }

    fn add(self, delta: &mut TalentEffects, ranks: u8) {
        let (target, amount) = match self {
            Self::Echo => (&mut delta.extra_duplicates, 1),
            Self::Hardy => (&mut delta.max_life, 1),
            Self::Recovery => (&mut delta.regen_tenths, 3),
            Self::InnerStrength => (&mut delta.heal_percent, 5),
            Self::Unyielding => (&mut delta.defeat_guard, 1),
            Self::Lucky => (&mut delta.luck_percent, 5),
            Self::GoldFinder => (&mut delta.fight_gold_percent, 5),
            Self::CardHunter => (&mut delta.card_percent, 5),
            Self::Scholar => (&mut delta.xp_percent, 5),
            Self::Haggling => (&mut delta.discount_percent, 5),
            Self::Barter => (&mut delta.sale_percent, 5),
            Self::Diplomacy => (&mut delta.attributes[Attribute::Charisma.index()], 1),
            Self::Contacts => (&mut delta.attributes[Attribute::Luck.index()], 1),
            Self::Tracking => (&mut delta.attributes[Attribute::Perception.index()], 1),
            Self::LightStep => (&mut delta.speed_percent, 2),
            Self::Stealth => (&mut delta.aggro_percent, 5),
            Self::Portal => (&mut delta.portal_percent, 25),
            Self::Foresight
            | Self::SecondChance
            | Self::Preparation
            | Self::ExpandedMind
            | Self::Signature
            | Self::Provisions
            | Self::Companion
            | Self::Treasure
            | Self::Bond => return,
        };
        *target = target.saturating_add(ranks.saturating_mul(amount));
    }
}

impl Talents {
    /// Passive benefits currently apply to all slots. Encounter-specific
    /// openers are resolved independently by [`Self::opening`].
    pub fn effects(&self, people: People, _starter: u8) -> TalentEffects {
        let mut delta = self.tradition(people).tradition_effects();
        for node in Talent::ALL {
            let ranks = self.rank(node);
            if ranks > 0 {
                node.add(&mut delta, ranks);
            }
        }
        delta
    }
}
