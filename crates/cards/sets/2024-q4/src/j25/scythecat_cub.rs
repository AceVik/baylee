//! Scythecat Cub — {1}{G} — Creature — Cat
//! Oracle: Trample
//! Oracle: Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control. If this is the second time this ability has resolved this turn, double the number of +1/+1 counters on that creature instead.
//! Set: J25 #24 — Foundations Jumpstart | Scryfall ID: b3dd3c7d-4685-4579-b483-14ddaaaddf5b | Oracle ID: 929117cd-caa6-402b-9d7b-1f684d75695c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SCYTHECAT_CUB,
    oracle_id = "929117cd-caa6-402b-9d7b-1f684d75695c",
    scryfall_id = "b3dd3c7d-4685-4579-b483-14ddaaaddf5b",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Scythecat Cub",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&Filter::YOUR_LAND),
        &[Effect::IfCondition {
            condition: Condition::AmountCompare {
                left: &Amount::ResolutionsThisTurn,
                op: AmountCmp::Equal,
                right: &Amount::Fixed(2)
            },
            then: &[Effect::DoubleCountersFilter {
                filter: &Filter::Reference,
                kind: CounterKind::P1P1
            }],
            otherwise: &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
