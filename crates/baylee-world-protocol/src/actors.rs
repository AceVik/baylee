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
    /// The Echo Vault beneath the northern ruins.
    Dungeon,
    /// The Amberfields and their mill road.
    Meadow,
    /// Reedfen, the wetlands east of Whisperwood.
    Fen,
    /// The workings on Embercrest.
    Ridge,
    /// Starhaven's High Town.
    Capital,
    /// Starhaven's docks.
    Harbor,
    /// Snow and glacial lakes north of Embercrest.
    Frost,
    /// Sunrift's oasis and sandstone spires.
    Gorge,
    /// The moonlit grove below Sunrift.
    Bloom,
    /// Stormcrown's shattered battlements.
    Summit,
}

impl Zone {
    /// Stable region order used for worker assignment and content checks.
    pub const ALL: [Self; 12] = [
        Self::Town,
        Self::Forest,
        Self::Dungeon,
        Self::Meadow,
        Self::Fen,
        Self::Ridge,
        Self::Capital,
        Self::Harbor,
        Self::Frost,
        Self::Gorge,
        Self::Bloom,
        Self::Summit,
    ];

    /// Town-only services are shared by both city districts and Sonnenhain.
    #[must_use]
    pub const fn is_town(self) -> bool {
        matches!(self, Self::Town | Self::Capital | Self::Harbor)
    }

    /// Outdoor destinations for a rally from a settlement.
    #[must_use]
    pub const fn is_wilderness(self) -> bool {
        matches!(
            self,
            Self::Forest
                | Self::Meadow
                | Self::Fen
                | Self::Ridge
                | Self::Frost
                | Self::Gorge
                | Self::Bloom
                | Self::Summit
        )
    }

    /// Largest supported distance to a map edge in decimetres. Use the
    /// snapshot's region map for the extent of the currently loaded pack.
    #[must_use]
    pub const fn radius(self) -> i16 {
        if self.is_wilderness() {
            Point::LIMIT
        } else {
            Point::COMPACT
        }
    }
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
    /// Half-width in towns, interiors and pre-v4 areas, in decimetres.
    pub const COMPACT: i16 = 240;
    /// Absolute coordinate limit for protocol input, before local validation.
    pub const LIMIT: i16 = 480;

    /// Squared ground distance, widened before subtracting even untrusted coordinates.
    pub fn distance_squared(self, other: Self) -> i64 {
        let x = i64::from(self.x) - i64::from(other.x);
        let z = i64::from(self.z) - i64::from(other.z);
        x * x + z * z
    }
    /// Wire envelope. The simulation also checks the local map's radius.
    pub fn in_bounds(self) -> bool {
        self.within(Self::LIMIT)
    }

    /// Check both axes of a local square, rejecting an invalid extent.
    #[must_use]
    pub fn within(self, radius: i16) -> bool {
        (0..=Self::LIMIT).contains(&radius)
            && (-radius..=radius).contains(&self.x)
            && (-radius..=radius).contains(&self.z)
    }
}

/// Ancestry determines the hero's natural growth and default tradition.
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
    /// Foxfolk.
    Foxfolk,
    /// Riverfolk.
    Riverfolk,
    /// Stoneborn.
    Stoneborn,
    /// Vampire.
    Vampire,
}

impl People {
    /// Full appearance catalogue, including NPC-only body plans.
    pub const ALL: [Self; 8] = [
        Self::Human,
        Self::Catfolk,
        Self::Elf,
        Self::Dwarf,
        Self::Foxfolk,
        Self::Riverfolk,
        Self::Stoneborn,
        Self::Vampire,
    ];

    /// Explicit allowlist in stable player creation order.
    pub const PLAYABLE: [Self; 7] = [
        Self::Human,
        Self::Catfolk,
        Self::Elf,
        Self::Dwarf,
        Self::Foxfolk,
        Self::Riverfolk,
        Self::Vampire,
    ];
}

/// Cosmetic presentation. Does not affect gameplay or available equipment.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Gender {
    /// COMPAT(world v3): preserve omitted gender in old settlement receipts.
    /// Render as masculine. Never offer this value in an editor.
    #[serde(rename = "Neutral")]
    Legacy,
    /// Masculine presentation.
    #[default]
    Masculine,
    /// Feminine presentation.
    Feminine,
}

impl Gender {
    fn legacy() -> Self {
        Self::Legacy
    }

    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde borrows the field for skip_serializing_if"
    )]
    fn is_legacy(&self) -> bool {
        *self == Self::Legacy
    }
}

pub(crate) fn is_default<T: PartialEq + Default>(value: &T) -> bool {
    value == &T::default()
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
    /// Silhouette and facial proportions.
    #[serde(default = "Gender::legacy", skip_serializing_if = "Gender::is_legacy")]
    pub gender: Gender,
    /// Facial preset.
    #[serde(default, skip_serializing_if = "is_default")]
    pub face: u8,
    /// Signed offsets from the preset, in editor order. Face width, jaw,
    /// chin, cheekbones, eye size, spacing, tilt, brow, nose width and
    /// length, mouth width and lip fullness. Omit an untouched profile
    /// to preserve historical settlement receipts.
    #[serde(default, skip_serializing_if = "is_default")]
    pub sculpt: [i8; 12],
    /// Apparent adult age in years. Zero preserves legacy snapshots.
    #[serde(default, skip_serializing_if = "is_default")]
    pub age: u8,
    /// Zero keeps the historical ancestry default, including dwarf beards.
    #[serde(default, skip_serializing_if = "is_default")]
    pub beard: u8,
    /// Body proportions.
    #[serde(default, skip_serializing_if = "is_default")]
    pub physique: u8,
    /// Percent change relative to the selected ancestry and build.
    #[serde(default, skip_serializing_if = "is_default")]
    pub height: i8,
    /// Continuous slim-to-full adjustment on top of the selected build.
    #[serde(default, skip_serializing_if = "is_default")]
    pub fullness: i8,
}

impl Appearance {
    /// Player records cannot opt into NPC-only bodies.
    #[must_use]
    pub fn valid_player(self) -> bool {
        People::PLAYABLE.contains(&self.people) && self.valid()
    }

    /// Number of cuts in each gender's hair catalogue.
    pub const STYLES: u8 = 10;
    /// Facial profiles, including freckles and the weathered profile.
    pub const FACES: u8 = 8;
    /// Maximum absolute offset for each facial landmark.
    pub const MAX_SCULPT: i8 = 50;
    /// Lower limit for visible age, independent of ancestry.
    pub const MIN_AGE: u8 = 18;
    /// Upper limit for visible age.
    pub const MAX_AGE: u8 = 80;

    /// An unset age uses the original young adult presentation.
    #[must_use]
    pub fn apparent_age(self) -> u8 {
        if self.age == 0 {
            30
        } else {
            self.age.clamp(Self::MIN_AGE, Self::MAX_AGE)
        }
    }
    /// Beard options including the ancestry default.
    pub const BEARDS: u8 = 8;

    /// Catfolk have a muzzle and whiskers of their own.
    #[must_use]
    pub fn supports_beard(self) -> bool {
        self.gender != Gender::Feminine && !matches!(self.people, People::Catfolk | People::Foxfolk)
    }

    /// Symmetric limit for the height slider in percentage points.
    pub const MAX_HEIGHT: i8 = 25;
    /// Symmetric limit for the body fullness slider.
    pub const MAX_FULLNESS: i8 = 50;

    /// Multiplier for visual anatomy, attachments and portraits only.
    #[must_use]
    pub fn stature(self) -> f32 {
        1.0 + f32::from(self.height.clamp(-Self::MAX_HEIGHT, Self::MAX_HEIGHT)) / 100.0
    }

    /// Every swatch must be available for every playable ancestry.
    pub fn valid(self) -> bool {
        self.style < Self::STYLES
            && self.face < Self::FACES
            && (self.age == 0 || (Self::MIN_AGE..=Self::MAX_AGE).contains(&self.age))
            && self
                .sculpt
                .iter()
                .all(|v| (-Self::MAX_SCULPT..=Self::MAX_SCULPT).contains(v))
            && self.beard < Self::BEARDS
            && (self.beard == 0 || self.supports_beard())
            && self.physique < 3
            && (-Self::MAX_HEIGHT..=Self::MAX_HEIGHT).contains(&self.height)
            && (-Self::MAX_FULLNESS..=Self::MAX_FULLNESS).contains(&self.fullness)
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

mod items;
pub use items::*;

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

/// Only enemies can have an aggressive disposition. An older package always
/// waits for a deliberate challenge, even when the enemy has a patrol.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Disposition {
    /// Wait for a traveller to initiate an encounter.
    #[default]
    Neutral,
    /// Pursue a visible traveller and initiate contact in melee range.
    Aggressive,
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
    /// Server-defined encounter behaviour.
    #[serde(default, skip_serializing_if = "is_default")]
    pub disposition: Disposition,
    /// Model parameters.
    pub appearance: Appearance,
    /// NPC-exclusive body and wardrobe, never part of a character record.
    #[serde(default, skip_serializing_if = "is_default")]
    pub costume: crate::NpcCostume,
    /// Visible costume only. Encounter rewards and difficulty are separate.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equipped: Vec<Item>,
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
    /// Defeat an opponent before returning.
    pub win: bool,
    /// A specific opponent, or any forest opponent if omitted.
    #[serde(default)]
    pub enemy: Option<u16>,
    /// Gold on completion.
    pub gold: u16,
    /// Grants the starter's extra card.
    pub card: bool,
}

/// Private, versioned character state. Only the owner receives this projection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Character {
    /// Omit defaults to preserve the hashes of pre-progression receipts.
    #[serde(default, skip_serializing_if = "is_default")]
    pub rpg: crate::rpg::Rpg,
    /// Empty only in historical records, resolved on the next selection.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Local card counts per deck. Empty vectors select the issued lists.
    #[serde(default, skip_serializing_if = "crate::decks::stock")]
    pub decks: [Vec<u8>; 3],
    /// Original constructed lists retained on conversion to Expedition.
    #[serde(default, skip_serializing_if = "crate::decks::stock")]
    pub archived_decks: [Vec<u8>; 3],
    /// Encountered NPCs, in order of first contact. No conversation text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub met: Vec<u16>,
    /// Frozen personal story. The coordinator removes future steps from views.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tale: Vec<Quest>,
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
    /// Unique template index over worn pieces and bag contents.
    pub inventory: Vec<Item>,
    /// Ordered storage, excluding worn gear. Empty for legacy receipts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bag: Vec<Option<crate::Stack>>,
    /// Additional, tradable copies in persistent catalogue order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards: Vec<u8>,
    /// Ground rewards waiting for pickup by their owner.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drops: Vec<crate::GroundDrop>,
    /// One personal return journey after recalling to town.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portal: Option<crate::ReturnPortal>,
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
            && self.met.len() <= crate::NPC_LIMIT * Zone::ALL.len()
            && !self.met.contains(&0)
            && unique(&self.met)
            && (self.name.is_empty() || crate::valid_name(&self.name))
            && crate::decks::valid(self)
            && self.appearance.valid_player()
            && self.starter < 3
            && self.at.within(self.zone.radius())
            && self.inventory.len() <= Item::ALL.len()
            && self.valid_bag()
            && crate::valid_drops(&self.drops)
            && self.portal.is_none_or(|p| {
                self.zone == Zone::Town
                    && p.origin != Zone::Town
                    && p.at.within(p.origin.radius())
                    && p.town.within(Zone::Town.radius())
            })
            && valid_equipment(&self.equipped)
            && self.rpg.valid_for(self)
            && self.completed.len() <= 131
            && (self.tale.is_empty() || self.tale.len() == 3)
            && self
                .tale
                .iter()
                .zip(crate::TALE_IDS)
                .zip(crate::TALE_GOLD)
                .all(|((q, id), gold)| {
                    q.id == id && q.gold == gold && !q.win && !q.card && q.from != q.to && q.valid()
                })
            && self.tale.windows(2).all(|pair| pair[0].to == pair[1].from)
            && self.equipped.iter().all(|i| self.inventory.contains(i))
            && unique(&self.inventory)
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
