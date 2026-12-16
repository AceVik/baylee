//! One catalogue supplies the skill tree, prerequisites and budget checks.
//! Each numeric key is permanent. The first 26 keep their original rank
//! slots. New one-rank talents use the remaining bits in the save.

use serde::{Deserialize, Serialize};

struct Node {
    tree: Tree,
    level: u8,
    ranks: u8,
    cost: u8,
    parent: Option<Talent>,
    second: Option<Talent>,
    discounts: Option<Talent>,
}

macro_rules! catalogue {
    (@optional) => { None };
    (@optional $node:ident) => { Some(Self::$node) };
    ($($index:literal $tree:ident ($socket:ident, $mastery:ident) {
        $($id:literal $name:ident => $level:literal, $ranks:literal, $cost:literal, $parent:expr
            $(, $second:ident $(=> $discount:ident)?)?;)+
    })+) => {
        /// A specialization. Each stable value indexes its rune in the save.
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum Tree {
            $(#[doc = stringify!($tree)] $tree = $index,)+
        }

        impl Tree {
            /// All available specializations.
            pub const ALL: [Self; [$(Self::$tree,)+].len()] = [$(Self::$tree,)+];

            /// Display order. A bridge's second parent belongs to another school.
            pub const fn talents(self) -> &'static [Talent] {
                match self { $(Self::$tree => &[$(Talent::$name,)+],)+ }
            }

            /// This school's deck-specific rune socket.
            pub const fn socket(self) -> Talent {
                match self { $(Self::$tree => Talent::$socket,)+ }
            }

            /// Final node where the two paths of this school meet.
            pub const fn mastery(self) -> Talent {
                match self { $(Self::$tree => Talent::$mastery,)+ }
            }
        }

        /// A learnable talent. Each rank costs one point.
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum Talent {
            $($(#[doc = stringify!($name)] $name = $id,)+)+
        }

        impl Talent {
            /// Stable key order. The tree may display later additions next
            /// to their parents without renumbering an existing node.
            pub const ALL: [Self; [$($(Self::$name,)+)+].len()] = {
                let mut by_key = [$($(Self::$name,)+)+];
                $($(by_key[$id] = Self::$name;)+)+
                by_key
            };

            const fn node(self) -> Node {
                match self { $($(Self::$name => Node {
                    tree: Tree::$tree,
                    level: $level,
                    ranks: $ranks,
                    cost: $cost,
                    parent: $parent,
                    second: catalogue!(@optional $($second)?),
                    discounts: catalogue!(@optional $($($discount)?)?),
                },)+)+ }
            }
        }
    };
}

catalogue! {
    // Key and name              Level, ranks, focus per rank, parent [, second parent => discount].
    0 Mysticism (MysticSocket, Archmage) {
        0  Foresight      =>  5, 3, 1, None;
        1  SecondChance   => 10, 1, 2, Some(Self::Foresight);
        2  Preparation    => 10, 1, 1, Some(Self::Foresight);
        25 Echo           => 10, 1, 0, Some(Self::Foresight);
        3  ExpandedMind   => 30, 1, 4, Some(Self::Preparation);
        4  Signature      => 40, 1, 5, Some(Self::SecondChance);
        26 MysticSocket   =>  8, 1, 0, Some(Self::Foresight);
        27 Insight        => 12, 1, 0, Some(Self::SecondChance);
        28 Clarity        => 15, 1, 0, Some(Self::Preparation);
        29 Oracle         => 18, 1, 0, Some(Self::Insight);
        30 Memory         => 22, 1, 0, Some(Self::Clarity);
        31 Starlight      => 14, 1, 0, Some(Self::MysticSocket);
        32 Sanctuary      => 20, 1, 0, Some(Self::Clarity), Mending;
        33 Archmage       => 25, 1, 0, Some(Self::Oracle), Memory => Signature;
    }
    1 Survival (SurvivalSocket, Immortal) {
        5  Hardy          =>  2, 2, 0, None;
        6  Recovery       =>  3, 5, 0, Some(Self::Hardy);
        7  InnerStrength  =>  8, 3, 0, Some(Self::Recovery);
        8  Unyielding     => 15, 1, 0, Some(Self::Hardy);
        34 SurvivalSocket =>  8, 1, 0, Some(Self::Hardy);
        35 Mending        => 12, 1, 0, Some(Self::Recovery);
        36 Endurance      => 15, 1, 0, Some(Self::Unyielding);
        37 Lifebloom      => 18, 1, 0, Some(Self::Mending);
        38 Bulwark        => 22, 1, 0, Some(Self::Endurance);
        39 Resolve        => 14, 1, 0, Some(Self::SurvivalSocket);
        40 Kinship        => 20, 1, 0, Some(Self::Endurance), Pack;
        41 Immortal       => 25, 1, 0, Some(Self::Lifebloom), Bulwark => SecondChance;
    }
    2 Summoning (SummoningSocket, Beastlord) {
        9  Provisions     =>  5, 1, 1, None;
        10 Companion      => 10, 1, 2, Some(Self::Provisions);
        11 Treasure       => 20, 1, 3, Some(Self::Provisions);
        12 Bond           => 50, 1, 6, Some(Self::Companion);
        42 SummoningSocket => 8, 1, 0, Some(Self::Provisions);
        43 Pack           => 12, 1, 0, Some(Self::Companion);
        44 Offering       => 20, 1, 0, Some(Self::Treasure);
        45 Wildcall       => 18, 1, 0, Some(Self::Pack);
        46 Hoard          => 22, 1, 0, Some(Self::Offering);
        47 Pact           => 14, 1, 0, Some(Self::SummoningSocket);
        48 Fortune        => 20, 1, 0, Some(Self::Offering), Prosperity;
        49 Beastlord      => 25, 1, 0, Some(Self::Wildcall), Hoard => Bond;
    }
    3 Fate (FateSocket, Destiny) {
        13 Lucky          =>  2, 4, 0, None;
        14 GoldFinder     =>  3, 4, 0, Some(Self::Lucky);
        15 CardHunter     =>  5, 4, 0, Some(Self::Lucky);
        16 Scholar        => 10, 4, 0, Some(Self::CardHunter);
        50 FateSocket     =>  8, 1, 0, Some(Self::Lucky);
        51 Prosperity     => 12, 1, 0, Some(Self::GoldFinder);
        52 Curiosity      => 15, 1, 0, Some(Self::CardHunter);
        53 Windfall       => 18, 1, 0, Some(Self::Prosperity);
        54 Archivist      => 22, 1, 0, Some(Self::Curiosity);
        55 Omen           => 14, 1, 0, Some(Self::FateSocket);
        56 Patronage      => 20, 1, 0, Some(Self::Curiosity), Appraisal;
        57 Destiny        => 25, 1, 0, Some(Self::Windfall), Archivist => ExpandedMind;
    }
    4 Trade (TradeSocket, Guildmaster) {
        17 Haggling       =>  2, 3, 0, None;
        18 Barter         =>  3, 3, 0, Some(Self::Haggling);
        19 Diplomacy      =>  5, 4, 0, Some(Self::Haggling);
        20 Contacts       => 10, 4, 0, Some(Self::Diplomacy);
        58 TradeSocket    =>  8, 1, 0, Some(Self::Haggling);
        59 Appraisal      => 12, 1, 0, Some(Self::Barter);
        60 Influence      => 15, 1, 0, Some(Self::Diplomacy);
        61 Silks          => 18, 1, 0, Some(Self::Appraisal);
        62 Embassy        => 22, 1, 0, Some(Self::Influence);
        63 Caravan        => 14, 1, 0, Some(Self::TradeSocket);
        64 Wayfarer       => 20, 1, 0, Some(Self::Influence), Sprint;
        65 Guildmaster    => 25, 1, 0, Some(Self::Silks), Embassy => Treasure;
    }
    5 Exploration (ExplorationSocket, Trailblazer) {
        21 Tracking       =>  2, 4, 0, None;
        22 LightStep      =>  3, 4, 0, Some(Self::Tracking);
        23 Stealth        =>  5, 4, 0, Some(Self::Tracking);
        24 Portal         => 10, 4, 0, Some(Self::LightStep);
        66 ExplorationSocket => 8, 1, 0, Some(Self::Tracking);
        67 Sprint         => 12, 1, 0, Some(Self::LightStep);
        68 Ambush         => 15, 1, 0, Some(Self::Stealth);
        69 Horizon        => 18, 1, 0, Some(Self::Sprint);
        70 Moonwalk       => 22, 1, 0, Some(Self::Ambush);
        71 Pathfinder     => 14, 1, 0, Some(Self::ExplorationSocket);
        72 Stargazer      => 20, 1, 0, Some(Self::Ambush), Insight;
        73 Trailblazer    => 25, 1, 0, Some(Self::Horizon), Moonwalk => Companion;
    }
}

impl Talent {
    /// Specialization containing this talent.
    pub const fn tree(self) -> Tree {
        self.node().tree
    }

    /// Highest attainable rank.
    pub const fn max_rank(self) -> u8 {
        self.node().ranks
    }

    /// First level at which this node can be learned.
    pub const fn level(self) -> u8 {
        self.node().level
    }

    /// A single rank in the parent suffices. It need not be equipped.
    pub const fn prerequisite(self) -> Option<Self> {
        self.node().parent
    }

    /// Bridges and masteries require a rank in both parents.
    pub const fn second_parent(self) -> Option<Self> {
        self.node().second
    }

    /// Opening talent that costs one less focus after learning this mastery.
    pub const fn discounts(self) -> Option<Self> {
        self.node().discounts
    }

    /// A learned socket allows a different rune in each deck.
    pub const fn is_socket(self) -> bool {
        self as u8 == self.tree().socket() as u8
    }

    /// Base focus per equipped rank. Passives and sockets use no focus.
    pub const fn focus_cost(self) -> u8 {
        self.node().cost
    }

    pub(super) const fn bit(self) -> u32 {
        if self as u32 >= super::RUNE_SHIFT || self.focus_cost() == 0 {
            0
        } else {
            1 << (self as u8)
        }
    }
}
