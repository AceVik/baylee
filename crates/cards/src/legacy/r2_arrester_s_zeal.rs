//! Arrester's Zeal as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ARRESTER_S_ZEAL,
    oracle_id = "6b70af46-ff27-4eec-9692-248b06248de6",
    scryfall_id = "f501024b-79e8-48f8-8102-38d3e439dc64",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Arrester's Zeal",
        mana_cost = mana!("{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::IfCondition {
                condition: Condition::All(&[
                    Condition::SourceWasCastByYou,
                    Condition::YourTurn,
                    Condition::Not(&Condition::BeforeStep(StepKind::FirstMain)),
                    Condition::BeforeStep(StepKind::End),
                    Condition::Not(&Condition::DuringCombat)
                ]),
                then: &[Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::FLYING,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
