//! Personal stat modifiers from the equipment slots. Life bonuses remain in
//! the item catalogue so a capped life comparison only needs their raw sum.

use super::Attribute;
use crate::{Character, Item, Rarity};

impl Item {
    /// One secondary attribute per enchanted wearable. Common gear,
    /// treasures and merchant cards do not modify attributes.
    #[must_use]
    pub const fn attribute_bonus(self) -> Option<(Attribute, u8)> {
        let attribute = match self {
            Self::BriarBand | Self::EmberHeart | Self::MossCape | Self::Pauldrons => {
                Attribute::Constitution
            }
            Self::FrostSignet | Self::Tideglass | Self::StarCirclet | Self::OracleEye => {
                Attribute::Intelligence
            }
            Self::SunSeal | Self::Irontreads | Self::ThornDiadem | Self::StormGuard => {
                Attribute::Willpower
            }
            Self::BoneTorc | Self::BoarCap | Self::Nightveil => Attribute::Perception,
            Self::Eclipse | Self::PhoenixCloak => Attribute::Luck,
            Self::Crown | Self::SunMask | Self::GriffinGuard => Attribute::Charisma,
            Self::Swiftsteps | Self::Firewalkers | Self::Voidsteps => Attribute::Dexterity,
            _ => return None,
        };
        let amount = match self.rarity() {
            Rarity::Normal => return None,
            Rarity::Magic => 1,
            Rarity::Rare => 2,
            Rarity::Legendary => 3,
            Rarity::Mythic => 4,
        };
        Some((attribute, amount))
    }

    /// Extra percentage points of net healing converted to recovery.
    #[must_use]
    pub const fn heal_bonus_percent(self) -> u8 {
        match self {
            Self::EmberHeart => 10,
            Self::OracleEye => 20,
            _ => 0,
        }
    }

    /// Maximum life that excess healing may contribute in one victory.
    #[must_use]
    pub const fn heal_bonus_cap(self) -> u8 {
        match self {
            Self::OracleEye => 2,
            _ => 1,
        }
    }
}

impl Character {
    /// Strongest active conversion cap. Items in the bag are inactive.
    #[must_use]
    pub fn heal_bonus_cap(&self) -> u8 {
        self.equipped
            .iter()
            .copied()
            .map(Item::heal_bonus_cap)
            .max()
            .unwrap_or(1)
    }
}
