//! Wonderscape Sage — {1}{U} — Creature — Moonfolk Wizard
//! Oracle: Flying
//! Oracle: {T}, Return a land you control to its owner's hand: Draw a card. Then discard a card unless that land had a nonbasic land type.
//! Set: M3C #49 — Modern Horizons 3 Commander | Scryfall ID: c949c600-cfb5-43e1-a410-e718cf36164a | Oracle ID: 99994c36-21ec-4a28-b850-d3f2ba8b7f19
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WONDERSCAPE_SAGE,
    oracle_id = "99994c36-21ec-4a28-b850-d3f2ba8b7f19",
    scryfall_id = "c949c600-cfb5-43e1-a410-e718cf36164a",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wonderscape Sage",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MOONFOLK, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!(TapSelf, ReturnToHand(&Filter::YOUR_LAND)),
        &[
            Effect::draw(1),
            Effect::IfCondition {
                condition: Condition::ReturnedForCost(&Filter::HasNonbasicLandType),
                then: &[],
                otherwise: &[Effect::DiscardForPlayers {
                    who: PlayerRel::You,
                    count: 1
                }]
            }
        ]
    ),],
);
