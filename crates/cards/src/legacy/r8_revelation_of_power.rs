//! Revelation of Power before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REVELATION_OF_POWER,
    oracle_id = "287f60a6-e83b-487b-add9-2048a06dcca1",
    scryfall_id = "7e010b11-8f3e-4792-afe4-0a376650b6c4",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Revelation of Power",
        mana_cost = mana!("{1}{W}"),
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
                condition: Condition::BattlefieldCount(&Filter::HasAnyCounter, 1),
                then: &[Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::FLYING.union(KeywordSet::LIFELINK),
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
