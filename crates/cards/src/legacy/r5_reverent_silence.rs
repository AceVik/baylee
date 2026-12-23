//! Reverent Silence as rules revision 5 holds it: played in part, with a
//! printed sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REVERENT_SILENCE,
    oracle_id = "e670d1c9-5e28-4df8-aad9-d08d19dc74e9",
    scryfall_id = "b82d3432-2167-4a65-8221-cb7b338e60d0",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "alternative cost of having each other player gain 6 life when you control a Forest is not supported",
    ),
    faces = &[face!(
        name = "Reverent Silence",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::DestroyAll {
        filter: &Filter::ENCHANTMENT,
        no_regen: false,
    }]),],
);
