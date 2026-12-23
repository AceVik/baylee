//! Stalwart Valkyrie — {3}{W} — Creature — Angel Warrior
//! Oracle: You may pay {1}{W} and exile a creature card from your graveyard rather than pay this spell's mana cost.
//! Oracle: Flying
//! Set: J25 #258 — Foundations Jumpstart | Scryfall ID: 0af326f4-2eaa-44d1-b8d6-2e835f3850b7 | Oracle ID: b6b4c459-9c8b-4b95-8706-05d972b8daea
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STALWART_VALKYRIE,
    oracle_id = "b6b4c459-9c8b-4b95-8706-05d972b8daea",
    scryfall_id = "0af326f4-2eaa-44d1-b8d6-2e835f3850b7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Stalwart Valkyrie",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ANGEL, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(2),
        alternative_costs = &[AlternativeCost {
            cost: cost!("{1}{W}", ExileFromGraveyard(&Filter::CREATURE)),
            condition: AltCondition::Always
        }],
    ),],
    abilities = &[],
);
