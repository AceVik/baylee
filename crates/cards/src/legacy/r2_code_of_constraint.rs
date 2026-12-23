//! Code of Constraint as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CODE_OF_CONSTRAINT,
    oracle_id = "b2f83483-24a4-45db-a04e-42ff732ca98a",
    scryfall_id = "14648a6c-49ee-48d3-a83e-a68225d843bf",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Code of Constraint",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::NegXFixed(4),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::draw(1),
            Effect::IfCondition {
                condition: Condition::All(&[
                    Condition::SourceWasCastByYou,
                    Condition::YourTurn,
                    Condition::Not(&Condition::BeforeStep(StepKind::FirstMain)),
                    Condition::BeforeStep(StepKind::End),
                    Condition::Not(&Condition::DuringCombat)
                ]),
                then: &[Effect::TapTarget],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::All(&[
                    Condition::SourceWasCastByYou,
                    Condition::YourTurn,
                    Condition::Not(&Condition::BeforeStep(StepKind::FirstMain)),
                    Condition::BeforeStep(StepKind::End),
                    Condition::Not(&Condition::DuringCombat)
                ]),
                then: &[Effect::SuppressUntap {
                    target: TargetSpec::Object(&Filter::CREATURE),
                    steps: 1
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
