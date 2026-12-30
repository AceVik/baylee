//! Incremental Growth as rules revision 8 holds it: The first creature can be
//! targeted again as the third. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::Reference)]);

card!(
    index = index::INCREMENTAL_GROWTH,
    oracle_id = "802ff367-e52e-4f79-aa0f-96c45fe477a0",
    scryfall_id = "e90aaa61-3281-4e8f-9eb3-548896d0c14d",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Incremental Growth",
        mana_cost = mana!("{3}{G}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            },
            Effect::WithSecondTarget(&[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2)
            }]),
            Effect::WithThirdTarget(&[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3)
            }])
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))),
        third_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
