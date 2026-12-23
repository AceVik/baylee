//! Mutalith Vortex Beast — {4}{U}{R} — Creature — Mutant Beast
//! Oracle: Trample
//! Oracle: Warp Vortex — When this creature enters, flip a coin for each opponent you have. For each flip you win, draw a card. For each flip you lose, this creature deals 3 damage to that player.
//! Set: 40K #134 — Warhammer 40,000 Commander | Scryfall ID: 4a1b6cfe-8927-4d9d-ba32-82453f7157ca | Oracle ID: 7e6ca948-a66d-46a9-9174-ac7b75d7b348
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MUTALITH_VORTEX_BEAST,
    oracle_id = "7e6ca948-a66d-46a9-9174-ac7b75d7b348",
    scryfall_id = "4a1b6cfe-8927-4d9d-ba32-82453f7157ca",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mutalith Vortex Beast",
        mana_cost = mana!("{4}{U}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MUTANT, subtypes::creature::BEAST],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::RepeatEach {
            domain: RepeatDomain::EachOpponent,
            effects: &[Effect::FlipCoin {
                won: &[Effect::draw(1)],
                lost: &[Effect::DealDamage {
                    amount: Amount::Fixed(3),
                    target: TargetSpec::Player(PlayerRel::EventPlayer)
                }]
            }]
        }]
    ),],
);
