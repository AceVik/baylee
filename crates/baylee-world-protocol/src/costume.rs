//! An NPC's visible costume is independent of its stock, drops and role.
//! The editor and renderer share this closed catalogue. None of its types
//! are accepted by a player creation or equipment command.

use serde::{Deserialize, Serialize};

// Keep iteration in declaration order. The first variant also describes
// old packs and is omitted when serializing a sparsely dressed character.
macro_rules! choices {
    ($doc:literal, $name:ident { $first:ident $(, $variant:ident)* $(,)? }) => {
        #[doc = $doc]
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
        pub enum $name {
            #[doc = stringify!($first)]
            #[default]
            $first,
            $(#[doc = stringify!($variant)]
            $variant,)*
        }

        impl $name {
            /// Complete list in authoring order, including the default.
            pub const ALL: [Self; [Self::$first, $(Self::$variant,)*].len()] =
                [Self::$first, $(Self::$variant,)*];
        }
    };
}

choices!(
    "An NPC body plan. Base follows the existing appearance.",
    NpcSpecies {
        Base,
        Orc,
        Goblin,
        Troll,
        Ogre,
        Angel,
        Demon,
        Raven,
        Owl,
        Hawk,
        Lizard,
        Drake,
        Wolf,
        Fox,
        Minotaur,
        Stag,
        Hare,
        Boar,
        Satyr,
        Dryad,
    }
);
choices!(
    "Torso construction and lower hem.",
    Coat {
        Auto,
        Linen,
        Pilgrim,
        Oracle,
        Astral,
        Ranger,
        Brigand,
        Falconer,
        Hide,
        Mail,
        Scale,
        Sentinel,
        Cathedral,
    }
);
choices!(
    "Head covering. Bare suppresses hats and equipped headpieces.",
    Headdress {
        Auto,
        Bare,
        Cowl,
        Turban,
        Circlet,
        RangerCap,
        Sallet,
        GreatHelm,
    }
);
choices!(
    "Shoulder covering or protection.",
    Shoulders {
        Auto,
        Bare,
        Scarf,
        Fur,
        Leather,
        Lamellar,
        Spaulders,
        Sunburst,
    }
);
choices!(
    "Forearm and hand covering.",
    Cuffs {
        Auto,
        Wraps,
        Leather,
        Studded,
        Gauntlets,
        Gilded,
    }
);
choices!(
    "Leg covering worn under the hem.",
    Legwear {
        Auto,
        Breeches,
        Chaps,
        Quilted,
        Greaves,
        Tassets,
    }
);
choices!(
    "Foot and ankle covering.",
    Footwear {
        Auto,
        Sandals,
        Turnshoes,
        Highboots,
        Sabatons,
    }
);
choices!(
    "Back drape, independent of anatomical wings.",
    Back {
        Auto,
        Bare,
        Cape,
        Pelt,
        Pennant,
    }
);
choices!(
    "Primary textile colour. Auto uses the existing cloak swatch.",
    Dye {
        Auto,
        Pearl,
        Amber,
        Oxblood,
        Rose,
        Heather,
        Indigo,
        Azure,
        Lagoon,
        Moss,
        Umber,
        Graphite,
    }
);
choices!(
    "Colour of edging and fittings.",
    Trim {
        Auto,
        Brass,
        Silver,
        Copper,
        Obsidian,
        Jade,
    }
);

fn omitted<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// Cosmetic overrides. Missing fields use the legacy appearance, role
/// and equipment. An explicit choice takes precedence in its own slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NpcCostume {
    /// NPC-only anatomy.
    #[serde(skip_serializing_if = "omitted")]
    pub species: NpcSpecies,
    /// Tunic, robe or armour.
    #[serde(skip_serializing_if = "omitted")]
    pub coat: Coat,
    /// Hat, helmet or bare head.
    #[serde(skip_serializing_if = "omitted")]
    pub head: Headdress,
    /// Wrap or shoulder pieces.
    #[serde(skip_serializing_if = "omitted")]
    pub shoulders: Shoulders,
    /// Cuffs and gloves.
    #[serde(skip_serializing_if = "omitted")]
    pub arms: Cuffs,
    /// Leg armour or trousers.
    #[serde(skip_serializing_if = "omitted")]
    pub legs: Legwear,
    /// Boots or shoes.
    #[serde(skip_serializing_if = "omitted")]
    pub feet: Footwear,
    /// Cape or back ornament.
    #[serde(skip_serializing_if = "omitted")]
    pub back: Back,
    /// Primary fabric.
    #[serde(skip_serializing_if = "omitted")]
    pub dye: Dye,
    /// Secondary decoration.
    #[serde(skip_serializing_if = "omitted")]
    pub trim: Trim,
}
