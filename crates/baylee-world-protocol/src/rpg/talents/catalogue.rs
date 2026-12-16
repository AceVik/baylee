//! One catalogue supplies the skill tree, prerequisites and budget checks.
//! Each numeric key is a permanent slot in both the save and the focus mask.
//! Use a fresh key for a new node, even when inserting it into an older tree.

use serde::{Deserialize, Serialize};

struct Node {
    tree: Tree,
    level: u8,
    ranks: u8,
    cost: u8,
    parent: Option<Talent>,
}

macro_rules! catalogue {
    ($($tree:ident {
        $($id:literal $name:ident => $level:literal, $ranks:literal, $cost:literal, $parent:expr;)+
    })+) => {
        /// A specialization, ordered as shown in the hero sheet.
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
        pub enum Tree {
            $(#[doc = stringify!($tree)] $tree,)+
        }

        impl Tree {
            /// All available specializations.
            pub const ALL: [Self; [$(Self::$tree,)+].len()] = [$(Self::$tree,)+];

            /// Display order. A prerequisite always precedes its children.
            pub const fn talents(self) -> &'static [Talent] {
                match self { $(Self::$tree => &[$(Talent::$name,)+],)+ }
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
                },)+)+ }
            }
        }
    };
}

catalogue! {
    // Key and name              Level, ranks, focus per rank, prerequisite.
    Mysticism {
        0  Foresight      =>  5, 3, 1, None;
        1  SecondChance   => 10, 1, 2, Some(Self::Foresight);
        2  Preparation    => 10, 1, 1, Some(Self::Foresight);
        25 Echo           => 10, 1, 0, Some(Self::Foresight);
        3  ExpandedMind   => 30, 1, 4, Some(Self::Preparation);
        4  Signature      => 40, 1, 5, Some(Self::SecondChance);
    }
    Survival {
        5  Hardy          =>  2, 2, 0, None;
        6  Recovery       =>  3, 5, 0, Some(Self::Hardy);
        7  InnerStrength  =>  8, 3, 0, Some(Self::Recovery);
        8  Unyielding     => 15, 1, 0, Some(Self::Hardy);
    }
    Summoning {
        9  Provisions     =>  5, 1, 1, None;
        10 Companion      => 10, 1, 2, Some(Self::Provisions);
        11 Treasure       => 20, 1, 3, Some(Self::Provisions);
        12 Bond           => 50, 1, 6, Some(Self::Companion);
    }
    Fate {
        13 Lucky          =>  2, 4, 0, None;
        14 GoldFinder     =>  3, 4, 0, Some(Self::Lucky);
        15 CardHunter     =>  5, 4, 0, Some(Self::Lucky);
        16 Scholar        => 10, 4, 0, Some(Self::CardHunter);
    }
    Trade {
        17 Haggling       =>  2, 3, 0, None;
        18 Barter         =>  3, 3, 0, Some(Self::Haggling);
        19 Diplomacy      =>  5, 4, 0, Some(Self::Haggling);
        20 Contacts       => 10, 4, 0, Some(Self::Diplomacy);
    }
    Exploration {
        21 Tracking       =>  2, 4, 0, None;
        22 LightStep      =>  3, 4, 0, Some(Self::Tracking);
        23 Stealth        =>  5, 4, 0, Some(Self::Tracking);
        24 Portal         => 10, 4, 0, Some(Self::LightStep);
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

    /// Focus per equipped rank. Zero denotes an always-on passive.
    pub const fn focus_cost(self) -> u8 {
        self.node().cost
    }

    pub(super) const fn bit(self) -> u32 {
        1 << (self as u8)
    }
}
