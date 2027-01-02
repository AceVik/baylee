//! Thought Shucker as rules revision 9 holds it: "activate only once" is an
//! exhaust ability, which other cards listen for. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THOUGHT_SHUCKER,
    oracle_id = "33f4fcd5-4eea-4146-a564-da5511a8ee0a",
    scryfall_id = "44b0d83b-cc41-4f82-892c-ef6d3293228a",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Thought Shucker",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::RAT, subtypes::creature::ROGUE],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!("{1}{U}"),
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            },
            Effect::draw(1)
        ],
        limit = ActivationLimit::Exhaust,
        condition = Some(Condition::GraveyardCountAtLeast(7))
    ),],
);
