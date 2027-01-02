//! Overgrowth Elemental as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ELEMENTAL),
    Filter::Another,
    Filter::ControlledByYou,
]);

static TRIGGER2: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

static COND3: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ELEMENTAL),
]);

card!(
    index = index::OVERGROWTH_ELEMENTAL,
    oracle_id = "3271e3b9-1710-4dfe-a381-00a3ee1032b2",
    scryfall_id = "7c9a13eb-2daf-43e0-b175-c6ec5b9e191e",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Overgrowth Elemental",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
        ),
        triggered!(
            Trigger::Dies(&TRIGGER2),
            &[
                Effect::gain_life(1),
                Effect::IfCondition {
                    condition: Condition::ObjectMatches {
                        what: &TargetSpec::EventObject,
                        filter: &COND3
                    },
                    then: &[Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(1)
                    }],
                    otherwise: &[]
                }
            ]
        ),
    ],
);
