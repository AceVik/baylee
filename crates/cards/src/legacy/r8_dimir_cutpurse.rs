//! Dimir Cutpurse before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DIMIR_CUTPURSE,
    oracle_id = "56c1a548-c80c-432b-bf92-d4ef6117b298",
    scryfall_id = "b50f7d5f-8b4d-46d4-86ce-92fbc475c039",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dimir Cutpurse",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[
            Effect::draw(1),
            Effect::DiscardForPlayers {
                who: PlayerRel::DamagedPlayer,
                count: 1
            }
        ]
    ),],
);
