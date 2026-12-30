//! Rebellious Captives as rules revision 8 holds it: The land also receives the
//! creature's own two counters. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::REBELLIOUS_CAPTIVES,
    oracle_id = "70401db7-edbc-402f-98ef-be74bd316273",
    scryfall_id = "e64a4a8b-323c-4c8b-92af-1a3295799e65",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Rebellious Captives",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::PEASANT,
            subtypes::creature::ALLY
        ],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        cost!("{6}"),
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2)
            },
            Effect::Earthbend(2)
        ],
        target = Some(TargetSpec::Object(&Filter::YOUR_LAND)),
        limit = ActivationLimit::Exhaust
    ),],
);
