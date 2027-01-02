//! Mindblade Render as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::WARRIOR),
]);

card!(
    index = index::MINDBLADE_RENDER,
    oracle_id = "028dcef2-3de9-4dde-ba17-f9e077b3190d",
    scryfall_id = "27e43b25-9a9e-4bfc-9589-77d1f53a3c4b",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mindblade Render",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::AZRA, subtypes::creature::WARRIOR],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::DamageAtOnce {
            source: &TRIGGER1,
            to: DealtTo::Player(PlayerRel::EachOpponent),
            combat: Some(true),
            once: OncePer::Time
        },
        &[
            Effect::draw(1),
            Effect::LoseLife {
                amount: Amount::Fixed(1),
                target: PlayerRel::You
            }
        ]
    ),],
);
