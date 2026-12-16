//! Passive modifiers. Each rank preview uses the same contribution as the
//! actual character, including the unit of each fractional modifier.

use super::{Talent, Talents, Tree};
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

/// One contribution. Nodes can combine several small bonuses. Keep the
/// saturation and units identical for learned ranks and socketed runes.
#[derive(Clone, Copy)]
pub(super) enum Bonus {
    Stat(Attribute, u8),
    Life(u8),
    Duplicate(u8),
    RecoveryTenths(u8),
    Healing(u8),
    Guard(u8),
    Gold(u8),
    Discount(u8),
    Sale(u8),
    Experience(u8),
    Loot(u8),
    Cards(u8),
    Stealth(u8),
    Speed(u8),
    Reach(u8),
}

impl Bonus {
    pub(super) fn add(self, delta: &mut TalentEffects, ranks: u8) {
        let (target, amount) = match self {
            Self::Stat(stat, value) => (&mut delta.attributes[stat.index()], value),
            Self::Life(value) => (&mut delta.max_life, value),
            Self::Duplicate(value) => (&mut delta.extra_duplicates, value),
            Self::RecoveryTenths(value) => (&mut delta.regen_tenths, value),
            Self::Healing(value) => (&mut delta.heal_percent, value),
            Self::Guard(value) => (&mut delta.defeat_guard, value),
            Self::Gold(value) => (&mut delta.fight_gold_percent, value),
            Self::Discount(value) => (&mut delta.discount_percent, value),
            Self::Sale(value) => (&mut delta.sale_percent, value),
            Self::Experience(value) => (&mut delta.xp_percent, value),
            Self::Loot(value) => (&mut delta.luck_percent, value),
            Self::Cards(value) => (&mut delta.card_percent, value),
            Self::Stealth(value) => (&mut delta.aggro_percent, value),
            Self::Speed(value) => (&mut delta.speed_percent, value),
            Self::Reach(value) => (&mut delta.portal_percent, value),
        };
        *target = target.saturating_add(ranks.saturating_mul(amount));
    }
}

impl Talent {
    /// Passive contribution from one rank. Focused talents affect the
    /// encounter opening separately.
    pub fn effects(self) -> TalentEffects {
        let mut delta = TalentEffects::default();
        for bonus in self.bonuses() {
            bonus.add(&mut delta, 1);
        }
        delta
    }

    fn bonuses(self) -> &'static [Bonus] {
        use Attribute::{
            Charisma, Constitution, Dexterity, Intelligence, Luck, Perception, Vitality, Willpower,
        };
        use Bonus::{
            Cards, Discount, Duplicate, Experience, Gold, Guard, Healing, Life, Loot, Reach,
            RecoveryTenths, Sale, Speed, Stat, Stealth,
        };
        match self {
            Self::Echo => &[Duplicate(1)],
            Self::Insight => &[Stat(Intelligence, 2), Experience(2)],
            Self::Clarity => &[Stat(Willpower, 2), Healing(3)],
            Self::Oracle => &[Cards(3), Stat(Luck, 1)],
            Self::Memory => &[Experience(5), Stat(Intelligence, 1)],
            Self::Starlight => &[Experience(3), Stat(Perception, 2)],
            Self::Sanctuary => &[RecoveryTenths(2), Healing(4)],
            Self::Archmage => &[Stat(Intelligence, 4), Stat(Willpower, 1)],

            Self::Hardy => &[Life(1)],
            Self::Recovery => &[RecoveryTenths(3)],
            Self::InnerStrength => &[Healing(5)],
            Self::Unyielding => &[Guard(1)],
            Self::Mending => &[RecoveryTenths(4)],
            Self::Endurance => &[Stat(Vitality, 2)],
            Self::Lifebloom => &[Stat(Constitution, 1), Healing(7)],
            Self::Bulwark => &[Stat(Vitality, 1), Stat(Willpower, 2)],
            Self::Resolve => &[Stat(Willpower, 2), Stat(Constitution, 1)],
            Self::Kinship => &[Stat(Constitution, 2), Gold(3)],
            Self::Immortal => &[Life(1), Healing(2)],

            Self::Pack => &[Stat(Constitution, 2), Stealth(2)],
            Self::Offering => &[Gold(4), Healing(2)],
            Self::Wildcall => &[Stealth(3), Stat(Dexterity, 2)],
            Self::Hoard => &[Gold(5), Loot(2)],
            Self::Pact => &[Stat(Intelligence, 2), RecoveryTenths(2)],
            Self::Fortune => &[Gold(4), Loot(4)],
            Self::Beastlord => &[Stat(Constitution, 3), Speed(1)],

            Self::Lucky => &[Loot(5)],
            Self::GoldFinder => &[Gold(5)],
            Self::CardHunter => &[Cards(5)],
            Self::Scholar => &[Experience(5)],
            Self::Prosperity => &[Gold(4), Stat(Luck, 1)],
            Self::Curiosity => &[Cards(3), Experience(2)],
            Self::Windfall => &[Gold(7)],
            Self::Archivist => &[Stat(Intelligence, 2), Experience(4)],
            Self::Omen => &[Loot(3), Stat(Perception, 1)],
            Self::Patronage => &[Experience(4), Sale(3)],
            Self::Destiny => &[Stat(Luck, 2), Cards(2), Gold(3)],

            Self::Haggling => &[Discount(5)],
            Self::Barter => &[Sale(5)],
            Self::Diplomacy => &[Stat(Charisma, 1)],
            Self::Contacts => &[Stat(Luck, 1)],
            Self::Appraisal => &[Sale(3), Stat(Intelligence, 1)],
            Self::Influence => &[Stat(Charisma, 3), Stat(Willpower, 1)],
            Self::Silks => &[Speed(2), Sale(2)],
            Self::Embassy => &[Discount(2), Experience(4)],
            Self::Caravan => &[Reach(20), Gold(3)],
            Self::Wayfarer => &[Reach(10), Speed(2), Stat(Charisma, 1)],
            Self::Guildmaster => &[Gold(5), Stat(Charisma, 2)],

            Self::Tracking => &[Stat(Perception, 1)],
            Self::LightStep => &[Speed(2)],
            Self::Stealth => &[Stealth(5)],
            Self::Portal => &[Reach(25)],
            Self::Sprint => &[Speed(3)],
            Self::Ambush => &[Stealth(3), Gold(2)],
            Self::Horizon => &[Reach(30), Stat(Perception, 2)],
            Self::Moonwalk => &[Stealth(3), Speed(2)],
            Self::Pathfinder => &[Stat(Dexterity, 2), Stat(Perception, 2)],
            Self::Stargazer => &[Stat(Intelligence, 2), Stat(Perception, 1), Reach(15)],
            Self::Trailblazer => &[Stat(Dexterity, 2), Reach(25), Gold(3)],

            Self::Foresight
            | Self::SecondChance
            | Self::Preparation
            | Self::ExpandedMind
            | Self::Signature
            | Self::Provisions
            | Self::Companion
            | Self::Treasure
            | Self::Bond
            | Self::MysticSocket
            | Self::SurvivalSocket
            | Self::SummoningSocket
            | Self::FateSocket
            | Self::TradeSocket
            | Self::ExplorationSocket => &[],
        }
    }
}

impl Talents {
    /// Tradition and ranks benefit all decks. Only this deck's runes
    /// contribute. Opening effects are resolved by [`Self::opening`].
    pub fn effects(&self, people: People, starter: u8) -> TalentEffects {
        let mut delta = self.tradition(people).tradition_effects();
        for node in Talent::ALL {
            let ranks = self.rank(node);
            if ranks > 0 {
                for bonus in node.bonuses() {
                    bonus.add(&mut delta, ranks);
                }
            }
        }
        for tree in Tree::ALL {
            if let Some(rune) = self.rune(tree, starter) {
                rune.add(tree, &mut delta);
            }
        }
        delta
    }
}
