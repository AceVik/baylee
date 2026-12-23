//! Thwart as rules revision 5 holds it: played in part, with a printed sentence
//! missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of
//! the definition from before the fix, so a record from before it replays with
//! the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::THWART,
    oracle_id = "615a149a-2869-4b18-bbbe-9ec1825049d7",
    scryfall_id = "c12a0717-e9ea-4be3-a29f-179671ed4489",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Partial("alternate return-three-Islands cost not supported"),
    faces = &[face!(
        name = "Thwart",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::CounterTargetSpell],
        targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
    ),],
);
