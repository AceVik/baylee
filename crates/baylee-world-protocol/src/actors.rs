//! Data shared by simulation, content validation and presentation.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A partition with one simulation owner at a time.
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug, Serialize, Deserialize,
)]
pub enum Zone {
    /// Sonnenhain.
    #[default]
    Town,
    /// The forest beyond the bridge.
    Forest,
}

/// Horizontal ground coordinates in decimetres.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    /// East.
    pub x: i16,
    /// South.
    pub z: i16,
}

impl Point {
    /// Squared ground distance, widened before subtracting even untrusted coordinates.
    pub fn distance_squared(self, other: Self) -> i64 {
        let x = i64::from(self.x) - i64::from(other.x);
        let z = i64::from(self.z) - i64::from(other.z);
        x * x + z * z
    }
    /// The bounds of the starting regions.
    pub fn in_bounds(self) -> bool {
        (-240..=240).contains(&self.x) && (-240..=240).contains(&self.z)
    }
}

/// A visual ancestry. It confers no combat advantage.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum People {
    /// Human.
    #[default]
    Human,
    /// Catfolk.
    Catfolk,
    /// Elf.
    Elf,
    /// Dwarf.
    Dwarf,
}

/// Cosmetic palette and model selections.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    /// Base model.
    pub people: People,
    /// Skin or fur swatch.
    pub skin: u8,
    /// Hair swatch.
    pub hair: u8,
    /// Eye swatch.
    pub eyes: u8,
    /// Cloak swatch.
    pub cloak: u8,
    /// Haircut.
    pub style: u8,
}

impl Appearance {
    /// Every swatch must be available for every playable ancestry.
    pub fn valid(self) -> bool {
        self.style < 4
            && [self.skin, self.hair, self.eyes, self.cloak]
                .iter()
                .all(|&v| v < 6)
    }
}

/// Localized authored content. Never interpreted as markup or a path.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    /// German text.
    pub de: String,
    /// English fallback.
    pub en: String,
}

/// Each item occupies a different slot in this first catalogue.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub enum Item {
    /// Ring slot.
    Band,
    /// Neck slot.
    Charm,
    /// Feet slot.
    Boots,
}

/// A server-priced merchant item.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// One copy of this item.
    pub item: Item,
    /// Cost in gold.
    pub price: u16,
}

/// The possible jobs in the initial content pack.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum NpcRole {
    /// Introduces the village.
    Guide,
    /// Patrol or guard.
    Warden,
    /// Has a shop.
    Merchant,
    /// Can be challenged.
    Enemy,
    /// Townsfolk.
    Villager,
}

/// Visible inhabitant in the player's zone.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Npc {
    /// Stable content key.
    pub id: u16,
    /// Display name.
    pub name: Words,
    /// Interaction category.
    pub role: NpcRole,
    /// Model parameters.
    pub appearance: Appearance,
    /// Current position (home in authored data).
    pub at: Point,
    /// Conversation.
    pub dialogue: Words,
    /// Optional key into the installed recordings.
    pub voice: Option<String>,
    /// Merchant inventory.
    pub offers: Vec<Offer>,
}

/// A step in a server-defined quest chain.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quest {
    /// Stable content key.
    pub id: u16,
    /// Journal headline.
    pub title: Words,
    /// Journal entry.
    pub description: Words,
    /// Quest giver.
    pub from: u16,
    /// Return to this NPC.
    pub to: u16,
    /// Defeat a forest opponent before returning.
    pub win: bool,
    /// Gold on completion.
    pub gold: u16,
    /// Grants the starter's extra card.
    pub card: bool,
}

/// Private, versioned character state. Only the owner receives this projection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Character {
    /// Public avatar ID independent of account identity.
    pub id: Uuid,
    /// Increments with each durable write.
    pub revision: u64,
    /// Selected appearance.
    pub appearance: Appearance,
    /// Starter deck (0..3 exclusive).
    pub starter: u8,
    /// Current region.
    pub zone: Zone,
    /// Position or last safe checkpoint.
    pub at: Point,
    /// Current funds.
    pub gold: u32,
    /// One copy per owned item.
    pub inventory: Vec<Item>,
    /// Subset of inventory.
    pub equipped: Vec<Item>,
    /// Completed quest IDs, in order.
    pub completed: Vec<u16>,
    /// Accepted quest, if any.
    pub active: Option<u16>,
    /// Victory credited towards the active quest.
    pub won: bool,
    /// Additional card unlocked for this deck.
    pub earned: bool,
    /// Confirmed encounter victories.
    pub victories: u32,
}

impl Character {
    /// Structural checks independent of a particular content pack.
    pub fn valid(&self) -> bool {
        self.id.get_version_num() == 7
            && self.revision > 0
            && self.appearance.valid()
            && self.starter < 3
            && self.at.in_bounds()
            && self.inventory.len() <= 3
            && self.equipped.len() <= 3
            && self.completed.len() <= 128
            && self.equipped.iter().all(|i| self.inventory.contains(i))
            && unique(&self.inventory)
            && unique(&self.equipped)
            && unique(&self.completed)
            && self.active.is_none_or(|id| !self.completed.contains(&id))
            && (!self.won || self.active.is_some())
    }
}
fn unique<T: Eq>(values: &[T]) -> bool {
    values
        .iter()
        .enumerate()
        .all(|(i, v)| !values[..i].contains(v))
}
