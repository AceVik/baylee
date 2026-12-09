//! Undergrowth as rules revision 0 plays it.
//! The Partial definition from before its completion in revision 1, a
//! verbatim copy, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::UNDERGROWTH,
    oracle_id = "f125b6b0-c5ff-44d1-bf99-ebc537d37fc3",
    scryfall_id = "9ade0829-8b90-4ed2-99f3-dd748e7706b8",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    faces = &[face!(
        name = "Undergrowth",
        mana_cost = mana!("{G}"),
        types = TypeSet::INSTANT,
    ),],
    coverage = Coverage::Partial(
        "Only the plain cast is played: all combat damage that would be dealt this turn is prevented. The optional {2}{R} additional cost, which exempts the combat damage of red creatures, is not offered because no effect prevents all combat damage except by sources matching a filter."
    ),
    abilities = &[spell!(&[Effect::PreventAllCombatDamageThisTurn])],
);
