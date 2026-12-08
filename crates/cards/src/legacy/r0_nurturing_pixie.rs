//! Nurturing Pixie as rules revision 0 plays it: the +1/+1 counter follows
//! the ability's target (report 06.12.2026, #22; fixed in revision 1).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::Not(&Filter::HasSubtype(subtypes::creature::FAERIE)),
    Filter::NONLAND,
    Filter::ControlledByYou,
]);

card!(
    index = index::NURTURING_PIXIE,
    oracle_id = "8ecd3743-7c32-41ce-9ac1-c8c855a47302",
    scryfall_id = "0fe155f6-888b-41a0-a9a0-be7bea998718",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Nurturing Pixie",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::FAERIE, subtypes::creature::ROGUE],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::CaptureAffected {
            first: &[Effect::bounce(TargetSpec::Object(&TARGET1))],
            then: &[Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::RememberedCount,
                    op: AmountCmp::AtLeast,
                    right: &Amount::Fixed(1)
                },
                then: &[Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }],
                otherwise: &[]
            }]
        }],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(&TARGET1)))
    ),],
);
