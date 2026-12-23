//! Slobad, Iron Goblin as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SLOBAD_IRON_GOBLIN,
    oracle_id = "72062fb6-0329-424d-936a-882b638d6d57",
    scryfall_id = "2b7dadf0-7323-403e-b353-33c121bdb0db",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Slobad, Iron Goblin",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::PHYREXIAN,
            subtypes::creature::GOBLIN,
            subtypes::creature::ARTIFICER
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[mana_ability!(
        cost!(TapSelf, Sacrifice(&Filter::YOUR_ARTIFACT)),
        &[
            Effect::mana_dynamic(ManaColor::Red, Amount::SacrificedManaValue).restricted_for(
                &Filter::ARTIFACT,
                SpendRider::None,
                ManaUse::SpellsOrAbilities
            )
        ]
    ),],
);
