//! Sanctum Seeker as rules revision 9 holds it: a creature type names creatures
//! only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
    Filter::ControlledByYou,
]);

card!(
    index = index::SANCTUM_SEEKER,
    oracle_id = "afb71560-0fc9-4ea5-9d52-d93c17d72519",
    scryfall_id = "893279fb-6f51-4d1e-b2fd-a0cdb603785f",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sanctum Seeker",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::KNIGHT],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&TRIGGER1),
        &[
            Effect::LoseLife {
                amount: Amount::Fixed(1),
                target: PlayerRel::Opponent
            },
            Effect::gain_life(1)
        ]
    ),],
);
