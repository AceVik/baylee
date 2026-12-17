//! Tail Swipe as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::TAIL_SWIPE,
    oracle_id = "525d98d6-b117-44f4-b19c-3dd26e7c9fd4",
    scryfall_id = "003a01aa-ed73-4da9-86c2-e4ecf7633c5f",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tail Swipe",
        mana_cost = mana!("{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::IfCondition {
                condition: Condition::All(&[
                    Condition::SourceWasCastByYou,
                    Condition::YourTurn,
                    Condition::Not(&Condition::BeforeStep(StepKind::FirstMain)),
                    Condition::BeforeStep(StepKind::End),
                    Condition::Not(&Condition::DuringCombat)
                ]),
                then: &[Effect::PumpTarget {
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::Fight {
                fighter: TargetSlot::First,
                foe: TargetSlot::Second
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
        second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
