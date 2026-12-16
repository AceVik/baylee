//! Adventure stock, equipment and treasure. Only a stable template name
//! crosses the wire. Slot, value, effects and card identity are local facts.

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// Equipment slots, shared by the paper doll and authoritative inventory.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Slot {
    /// Head covering.
    Head,
    /// Mantle or pauldrons.
    Shoulders,
    /// Necklace.
    Neck,
    /// Boots.
    Feet,
    /// Ring.
    Ring,
    /// Goods outside the paper doll, including shop cards.
    Cargo,
}

/// Increasing order of rarity in shops, inventory and the world.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Rarity {
    /// White.
    Normal,
    /// Blue.
    Magic,
    /// Gold.
    Rare,
    /// Orange.
    Legendary,
    /// Violet.
    Mythic,
}

impl Rarity {
    /// Complete ordering used by inventory filters and loot tables.
    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Magic,
        Self::Rare,
        Self::Legendary,
        Self::Mythic,
    ];

    /// Opaque sRGB swatch, shared by item captions and ground markers.
    #[must_use]
    pub const fn rgb(self) -> [u8; 3] {
        match self {
            Self::Normal => [255, 255, 255],
            Self::Magic => [102, 184, 255],
            Self::Rare => [255, 208, 88],
            Self::Legendary => [255, 143, 64],
            Self::Mythic => [205, 140, 255],
        }
    }

    /// HTML notation for the same swatch.
    #[must_use]
    pub const fn hex(self) -> &'static str {
        match self {
            Self::Normal => "#FFFFFF",
            Self::Magic => "#66B8FF",
            Self::Rare => "#FFD058",
            Self::Legendary => "#FF8F40",
            Self::Mythic => "#CD8CFF",
        }
    }
}

enum Kind {
    Gear(Slot, Item),
    Treasure,
    Card(u8),
}

struct Stats {
    kind: Kind,
    rarity: Rarity,
    value: u16,
    life: u8,
    gold: u16,
}

// Keep one exhaustive stock list. The original seven keys still occupy the
// same positions and give exactly their previous starting life bonuses.
macro_rules! stock {
    ($($name:ident => $kind:expr, $rarity:ident, $value:literal, $life:literal, $gold:literal;)*) => {
        /// A known item template. A shop card is delivered to the collection.
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
        pub enum Item {
            $(#[doc = stringify!($name)]
            $name,)*
        }

        impl Item {
            /// Template identifier used in pack data, independent of language.
            #[must_use]
            pub const fn key(self) -> &'static str {
                match self { $(Self::$name => stringify!($name),)* }
            }

            /// Stable catalogue order, including merchant-only cards.
            pub const ALL: [Self; [$(Self::$name,)*].len()] = [$(Self::$name,)*];

            const fn stats(self) -> Stats {
                match self {
                    $(Self::$name => Stats {
                        kind: $kind, rarity: Rarity::$rarity, value: $value, life: $life, gold: $gold,
                    },)*
                }
            }
        }
    }
}

use Kind::{Card, Gear, Treasure};
use Slot::{Feet, Head, Neck, Ring, Shoulders};

stock! {
    // Template · class and visible model · rarity · sale · starting life · gold per victory.
    Band         => Gear(Ring, Item::Band),           Normal,     2, 1, 0;
    Charm        => Gear(Neck, Item::Charm),          Normal,     3, 1, 0;
    Boots        => Gear(Feet, Item::Boots),          Normal,     3, 1, 0;
    Mantle       => Gear(Shoulders, Item::Mantle),    Normal,     2, 1, 0;
    Pauldrons    => Gear(Shoulders, Item::Pauldrons), Rare,      10, 2, 0;
    Crown        => Gear(Head, Item::Crown),          Rare,      12, 2, 0;
    Hood         => Gear(Head, Item::Hood),           Normal,     2, 1, 0;

    FrostSignet  => Gear(Ring, Item::Band),           Magic,      5, 0, 2;
    BriarBand    => Gear(Ring, Item::Band),           Rare,       9, 1, 1;
    SunSeal      => Gear(Ring, Item::Band),           Legendary, 18, 0, 4;
    Eclipse      => Gear(Ring, Item::Band),           Mythic,    34, 1, 3;
    BoneTorc     => Gear(Neck, Item::Charm),          Magic,      6, 0, 2;
    Tideglass    => Gear(Neck, Item::Charm),          Rare,      11, 1, 1;
    EmberHeart   => Gear(Neck, Item::Charm),          Legendary, 20, 1, 2;
    OracleEye    => Gear(Neck, Item::Charm),          Mythic,    36, 1, 3;
    Swiftsteps   => Gear(Feet, Item::Boots),          Magic,      6, 0, 2;
    Irontreads   => Gear(Feet, Item::Boots),          Rare,      10, 1, 1;
    Firewalkers  => Gear(Feet, Item::Boots),          Legendary, 18, 1, 2;
    Voidsteps    => Gear(Feet, Item::Boots),          Mythic,    35, 1, 3;
    BoarCap      => Gear(Head, Item::Hood),           Magic,      6, 1, 1;
    StarCirclet  => Gear(Head, Item::Crown),          Rare,      10, 1, 2;
    SunMask      => Gear(Head, Item::Crown),          Legendary, 21, 2, 1;
    ThornDiadem  => Gear(Head, Item::Crown),          Mythic,    40, 2, 2;
    MossCape     => Gear(Shoulders, Item::Mantle),    Magic,      6, 1, 1;
    StormGuard   => Gear(Shoulders, Item::Pauldrons), Rare,      10, 1, 2;
    GriffinGuard => Gear(Shoulders, Item::Pauldrons), Legendary, 20, 2, 1;
    PhoenixCloak => Gear(Shoulders, Item::Mantle),    Legendary, 19, 1, 3;
    Nightveil    => Gear(Shoulders, Item::Mantle),    Mythic,    40, 2, 2;

    Beeswax      => Treasure, Normal,     1, 0, 0;
    MoonPetal    => Treasure, Normal,     2, 0, 0;
    Shard        => Treasure, Magic,      3, 0, 0;
    Amber        => Treasure, Magic,      4, 0, 0;
    FirePlume    => Treasure, Rare,       7, 0, 0;
    Emberstone   => Treasure, Legendary, 14, 0, 0;
    Pearl        => Treasure, Mythic,    28, 0, 0;

    // Keys in decks::CARDS. The shop only sells cards which have room for
    // extra copies even after the quest and victory rewards are unlocked.
    TreetopVillage     => Card(1),  Magic,     0, 0, 0;
    HeroicIntervention => Card(10), Legendary, 0, 0, 0;
    Hexdrinker         => Card(12), Rare,      0, 0, 0;
    FaerieConclave     => Card(25), Magic,     0, 0, 0;
}

impl Item {
    /// Installing a piece displaces the prior occupant of this slot.
    #[must_use]
    pub const fn slot(self) -> Slot {
        match self.stats().kind {
            Gear(slot, _) => slot,
            _ => Slot::Cargo,
        }
    }

    /// Which of the fitted models the character wears.
    #[must_use]
    pub const fn model(self) -> Option<Item> {
        match self.stats().kind {
            Gear(_, model) => Some(model),
            _ => None,
        }
    }

    /// Only equipment may appear on public actors or a paper doll.
    #[must_use]
    pub const fn equippable(self) -> bool {
        self.model().is_some()
    }

    /// Only treasure can share a bag cell.
    #[must_use]
    pub const fn stackable(self) -> bool {
        matches!(self.stats().kind, Treasure)
    }

    /// Persistent world life restored by using one supply from a bag.
    #[must_use]
    pub const fn healing(self) -> Option<u8> {
        match self {
            Self::Beeswax => Some(1),
            Self::MoonPetal => Some(2),
            Self::FirePlume => Some(4),
            _ => None,
        }
    }

    /// Maximum copies in a bag cell. Shop cards bypass the bag.
    #[must_use]
    pub const fn stack_limit(self) -> u8 {
        match self.stats().kind {
            Gear(..) => 1,
            Treasure => 99,
            Card(_) => 0,
        }
    }

    /// Key in the Adventure card collection, for purchases only.
    #[must_use]
    pub const fn card(self) -> Option<u8> {
        match self.stats().kind {
            Card(index) => Some(index),
            _ => None,
        }
    }

    /// Starting life added by this item at the encounter table.
    #[must_use]
    pub const fn bonus(self) -> u8 {
        self.stats().life
    }

    /// Additional gold awarded on a win while wearing this piece.
    #[must_use]
    pub const fn gold_bonus(self) -> u16 {
        self.stats().gold
    }

    /// Maximum merchant resale price in gold for one copy.
    #[must_use]
    pub const fn value(self) -> u16 {
        self.stats().value
    }

    /// Rarity is independent of a particular merchant's asking price.
    #[must_use]
    pub const fn rarity(self) -> Rarity {
        self.stats().rarity
    }
}

/// At most one installed template per visible equipment slot.
pub fn valid_equipment(items: &[Item]) -> bool {
    items.len() <= 5
        && items.iter().enumerate().all(|(i, item)| {
            item.equippable() && items[..i].iter().all(|prev| prev.slot() != item.slot())
        })
}
