//! Incremental Blight as rules revision 8 holds it: The first creature can be
//! targeted again as the third. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::Reference)]);

card!(
    index = index::INCREMENTAL_BLIGHT,
    oracle_id = "159cd205-6afc-4d8c-a4b9-501911a9c345",
    scryfall_id = "67028351-3023-4433-96fe-f5c32710bdf0",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Incremental Blight",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::AddCounter {
                kind: CounterKind::M1M1,
                amount: Amount::Fixed(1)
            },
            Effect::WithSecondTarget(&[Effect::AddCounter {
                kind: CounterKind::M1M1,
                amount: Amount::Fixed(2)
            }]),
            Effect::WithThirdTarget(&[Effect::AddCounter {
                kind: CounterKind::M1M1,
                amount: Amount::Fixed(3)
            }])
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))),
        third_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
